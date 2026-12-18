// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80127F50 {
        if v_pc >= 0x80127434 && v_pc <= 0x80127590 { f_80127434(p); return; }
        if v_pc >= 0x80127594 && v_pc <= 0x801276B0 { f_80127594(p); return; }
        if v_pc >= 0x801276B8 && v_pc <= 0x8012784C { f_801276b8(p); return; }
        if v_pc >= 0x80127878 && v_pc <= 0x80127960 { f_80127878(p); return; }
        if v_pc >= 0x8012796C && v_pc <= 0x80127AB0 { f_8012796c(p); return; }
        if v_pc >= 0x80127AB8 && v_pc <= 0x80127C58 { f_80127ab8(p); return; }
        if v_pc >= 0x80127C70 && v_pc <= 0x80127DE4 { f_80127c70(p); return; }
        if v_pc >= 0x80127DEC && v_pc <= 0x80127F40 { f_80127dec(p); return; }
    } else {
        if v_pc >= 0x80127F50 && v_pc <= 0x80128080 { f_80127f50(p); return; }
        if v_pc >= 0x80128088 && v_pc <= 0x80128214 { f_80128088(p); return; }
        if v_pc >= 0x80128220 && v_pc <= 0x801282B8 { f_80128220(p); return; }
        if v_pc >= 0x801282C0 && v_pc <= 0x8012836C { f_801282c0(p); return; }
        if v_pc >= 0x80128370 && v_pc <= 0x801284CC { f_80128370(p); return; }
        if v_pc >= 0x801284D8 && v_pc <= 0x8012863C { f_801284d8(p); return; }
        if v_pc >= 0x80128644 && v_pc <= 0x801286F4 { f_80128644(p); return; }
        if v_pc >= 0x80128714 && v_pc <= 0x801287E8 { f_80128714(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80127434(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80127434 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x80127438;
            }
            0x80127438 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DD4), p.r[2] as u16);
                p.r[31] = 0x8012744C;
                p.pc = 0x80138888;
                return;
            }
            0x8012744C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80127468 } else { 0x80127458 };
            }
            0x80127458 => {
                p.cycles += 2;
                p.r[31] = 0x80127460;
                p.pc = 0x80138888;
                return;
            }
            0x80127460 => {
                p.cycles += 2;
                p.pc = 0x80127474;
            }
            0x80127468 => {
                p.cycles += 2;
                p.r[31] = 0x80127470;
                p.pc = 0x80138888;
                return;
            }
            0x80127470 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80127474;
            }
            0x80127474 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80127480 } else { 0x8012747C };
            }
            0x8012747C => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                p.pc = 0x80127480;
            }
            0x80127480 => {
                p.cycles += 16;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DD6), p.r[2] as u16);
                p.r[2] = 0u32 | 0xFFF;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DD8), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DDC), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DDE), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DE0), 0u32 as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801274C0 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = 0x80190000;
                p.r[17] = p.r[17].wrapping_add(0x00000DB8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = (p.r8(p.r[17].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80127734 } else { 0x801274E8 };
                if b_taken { return; }
            }
            0x801274E8 => {
                p.cycles += 5;
                p.r[2] = 0x80190000;
                p.r[2] = (p.r8(p.r[2].wrapping_add(0x00000DB9)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80127734 } else { 0x801274FC };
                if b_taken { return; }
            }
            0x801274FC => {
                p.cycles += 10;
                p.r[2] = 0x80190000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000DBC)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DBC), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = p.r[17].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8012753C } else { 0x80127524 };
            }
            0x80127524 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127530;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127530 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012753C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x8012753C => {
                p.cycles += 11;
                p.r[2] = 0x80190000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000DBE)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DBE), p.r[3] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80127570 } else { 0x80127568 };
            }
            0x80127568 => {
                p.cycles += 2;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DBE), p.r[2] as u16);
                p.pc = 0x80127570;
            }
            0x80127570 => {
                p.cycles += 2;
                p.r[31] = 0x80127578;
                p.pc = 0x80138888;
                return;
            }
            0x80127578 => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00000DBE)) as i16 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80127594 } else { 0x80127590 };
                if b_taken { return; }
            }
            0x80127590 => {
                p.cycles += 1;
                p.on_break(0x80127590);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127594(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80127594 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801275AC } else { 0x801275A0 };
            }
            0x801275A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801275AC } else { 0x801275A8 };
            }
            0x801275A8 => {
                p.cycles += 1;
                p.on_break(0x801275A8);
                return;
            }
            0x801275AC => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80127610 } else { 0x801275BC };
            }
            0x801275BC => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0xC;
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x801275CC;
                p.r[7] = 0u32 | 0x29;
                p.pc = 0x8010BDE8;
                return;
            }
            0x801275CC => {
                p.cycles += 2;
                p.r[31] = 0x801275D4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x801275D4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801275FC } else { 0x801275E0 };
            }
            0x801275E0 => {
                p.cycles += 2;
                p.r[31] = 0x801275E8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x801275E8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801275F4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x801275F4 => {
                p.cycles += 2;
                p.pc = 0x80127610;
            }
            0x801275FC => {
                p.cycles += 2;
                p.r[31] = 0x80127604;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127604 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127610;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x80127610 => {
                p.cycles += 7;
                p.r[17] = 0x80190000;
                p.r[17] = p.r[17].wrapping_add(0x00000DBC);
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x801276B0 } else { 0x8012762C };
            }
            0x8012762C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x80127640;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x80127640 => {
                p.cycles += 4;
                p.r[16] = p.r[17].wrapping_add(0x0000000C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127650;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127650 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012765C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x8012765C => {
                p.cycles += 13;
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000DC4));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0x00000018);
                p.r[7] = p.r[17].wrapping_add(0x00000020);
                p.r[2] = 0u32 | 0x28;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x78;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80127690;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.pc = 0x8014B820;
                return;
            }
            0x80127690 => {
                p.cycles += 5;
                p.r[5] = 0x80190000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00000DBA)) as i16 as i32) as u32;
                p.r[4] = 0u32 | 0x1FC;
                p.r[31] = 0x801276A4;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x801276A4 => {
                p.cycles += 3;
                p.r[2] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                p.pc = 0x801276B0;
            }
            0x801276B0 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80127734 } else { 0x801276B8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801276b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801276B8 => {
                p.cycles += 2;
                p.r[31] = 0x801276C0;
                p.pc = 0x800D1C18;
                return;
            }
            0x801276C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x801276D8 } else { 0x801276C8 };
            }
            0x801276C8 => {
                p.cycles += 2;
                p.r[31] = 0x801276D0;
                p.r[4] = p.r[17].wrapping_add(0x0000000C);
                p.pc = 0x800D3550;
                return;
            }
            0x801276D0 => {
                p.cycles += 2;
                p.pc = 0x801276E0;
            }
            0x801276D8 => {
                p.cycles += 2;
                p.r[31] = 0x801276E0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801276E0 => {
                p.cycles += 2;
                p.r[31] = 0x801276E8;
                p.pc = 0x800D3590;
                return;
            }
            0x801276E8 => {
                p.cycles += 2;
                p.r[31] = 0x801276F0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801276F0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80127704;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80127704 => {
                p.cycles += 2;
                p.r[31] = 0x8012770C;
                p.pc = 0x800D3590;
                return;
            }
            0x8012770C => {
                p.cycles += 2;
                p.r[31] = 0x80127714;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80127714 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80127728;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80127728 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00000DB9), p.r[2] as u8);
                p.pc = 0x80127734;
            }
            0x80127734 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012774C => {
                p.cycles += 23;
                p.r[2] = 0u32 | 0x14;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DEC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x50;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DEE), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3FF8;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000DF0), p.r[2]);
                p.r[2] = 0u32 | 0x4D50;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000DF4), p.r[2]);
                p.r[2] = 0u32 | 0x15E0;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00000DE4), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00000DE5), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DEA), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000DF8), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801277A8 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[17] = 0x80190000;
                p.r[17] = p.r[17].wrapping_add(0x00000DE4);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[2] = (p.r8(p.r[17].wrapping_add(0x00000000)) as i8 as i32) as u32;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000BC0);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[4]);
                p.op_swl(p.r[29].wrapping_add(0x0000002B), p.r[3]);
                p.op_swr(p.r[29].wrapping_add(0x00000028), p.r[3]);
                p.op_swl(p.r[29].wrapping_add(0x0000002F), p.r[4]);
                p.op_swr(p.r[29].wrapping_add(0x0000002C), p.r[4]);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80127ACC } else { 0x801277F4 };
                if b_taken { return; }
            }
            0x801277F4 => {
                p.cycles += 6;
                p.r[2] = 0x80190000;
                p.r[2] = (p.r8(p.r[2].wrapping_add(0x00000DE5)) as i8 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80127ACC } else { 0x8012780C };
                if b_taken { return; }
            }
            0x8012780C => {
                p.cycles += 10;
                p.r[2] = 0x80190000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000DEA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DEA), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = p.r[17].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x8012784C } else { 0x80127834 };
            }
            0x80127834 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127840;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127840 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012784C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x8012784C => {
                p.cycles += 11;
                p.r[2] = 0x80190000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000DEC)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DEC), p.r[3] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80127880 } else { 0x80127878 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127878(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80127878 => {
                p.cycles += 2;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DEC), p.r[2] as u16);
                p.pc = 0x80127880;
            }
            0x80127880 => {
                p.cycles += 2;
                p.r[31] = 0x80127888;
                p.pc = 0x80138888;
                return;
            }
            0x80127888 => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00000DEC)) as i16 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801278A4 } else { 0x801278A0 };
            }
            0x801278A0 => {
                p.cycles += 1;
                p.on_break(0x801278A0);
                return;
            }
            0x801278A4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801278BC } else { 0x801278B0 };
            }
            0x801278B0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801278BC } else { 0x801278B8 };
            }
            0x801278B8 => {
                p.cycles += 1;
                p.on_break(0x801278B8);
                return;
            }
            0x801278BC => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x80127920 } else { 0x801278CC };
            }
            0x801278CC => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x14;
                p.r[6] = 0u32 | 0x14;
                p.r[31] = 0x801278DC;
                p.r[7] = 0u32 | 0xA;
                p.pc = 0x8010BDE8;
                return;
            }
            0x801278DC => {
                p.cycles += 2;
                p.r[31] = 0x801278E4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x801278E4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012790C } else { 0x801278F0 };
            }
            0x801278F0 => {
                p.cycles += 2;
                p.r[31] = 0x801278F8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x801278F8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127904;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x80127904 => {
                p.cycles += 2;
                p.pc = 0x80127920;
            }
            0x8012790C => {
                p.cycles += 2;
                p.r[31] = 0x80127914;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127914 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127920;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x80127920 => {
                p.cycles += 8;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x00000DEA);
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = 0x80190000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x00000DEE)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80127ACC } else { 0x80127940 };
                if b_taken { return; }
            }
            0x80127940 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x80127950;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x80127950 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000006);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127960;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127960 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012796C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012796c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012796C => {
                p.cycles += 5;
                p.r[2] = 0x80190000;
                p.r[2] = (p.r8(p.r[2].wrapping_add(0x00000DE5)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1FD;
                p.pc = if b_taken { 0x80127A30 } else { 0x80127980 };
            }
            0x80127980 => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = (p.r16(p.r[4].wrapping_add(0x00000DE6)) as i16 as i32) as u32;
                p.r[31] = 0x80127990;
                p.pc = 0x80124EDC;
                return;
            }
            0x80127990 => {
                p.cycles += 6;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < 0x00000003 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80127A00 } else { 0x801279A8 };
            }
            0x801279A8 => {
                p.cycles += 21;
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = (p.r16(p.r[3].wrapping_add(0x00000DE6)) as i16 as i32) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x3C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0xB4;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x000009D8);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[5] = p.r[3] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[5] = p.r[5] << 2;
                p.r[31] = 0x801279FC;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.pc = 0x8014B820;
                return;
            }
            0x801279FC => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x80127A00;
            }
            0x80127A00 => {
                p.cycles += 6;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[16] as u8);
                p.r[5] = 0x80190000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00000DE6)) as i16 as i32) as u32;
                p.r[4] = 0u32 | 0x207;
                p.r[31] = 0x80127A18;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x80127A18 => {
                p.cycles += 2;
                p.r[31] = 0x80127A20;
                p.pc = 0x8012774C;
                return;
            }
            0x80127A20 => {
                p.cycles += 4;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00000DE5), p.r[16] as u8);
                p.pc = 0x80127A4C;
            }
            0x80127A30 => {
                p.cycles += 4;
                p.r[5] = 0x80190000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00000DE8)) as i16 as i32) as u32;
                p.r[31] = 0x80127A40;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x80127A40 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00000DE5), p.r[2] as u8);
                p.pc = 0x80127A4C;
            }
            0x80127A4C => {
                p.cycles += 2;
                p.r[31] = 0x80127A54;
                p.pc = 0x800D1C18;
                return;
            }
            0x80127A54 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80127A74 } else { 0x80127A5C };
            }
            0x80127A5C => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00000DF0);
                p.r[31] = 0x80127A6C;
                p.pc = 0x800D3550;
                return;
            }
            0x80127A6C => {
                p.cycles += 2;
                p.pc = 0x80127A84;
            }
            0x80127A74 => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00000DF0);
                p.r[31] = 0x80127A84;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80127A84 => {
                p.cycles += 2;
                p.r[31] = 0x80127A8C;
                p.pc = 0x800D3590;
                return;
            }
            0x80127A8C => {
                p.cycles += 2;
                p.r[31] = 0x80127A94;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80127A94 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80127AA8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80127AA8 => {
                p.cycles += 2;
                p.r[31] = 0x80127AB0;
                p.pc = 0x800D3590;
                return;
            }
            0x80127AB0 => {
                p.cycles += 2;
                p.r[31] = 0x80127AB8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127ab8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80127AB8 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80127ACC;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80127ACC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80127AE4 => {
                p.cycles += 36;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0u32 | 0x14;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000E02), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000DFC), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00000DFD), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000E00), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000E04), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E08), p.r[4]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000DFE), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0xF70;
                p.pc = if b_taken { 0x80127BA0 } else { 0x80127B74 };
            }
            0x80127B74 => {
                p.cycles += 11;
                p.r[2] = 0u32 | 0xF40;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000E38), p.r[2]);
                p.r[2] = 0u32 | 0xEE8;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000E3C), p.r[2]);
                p.r[2] = 0u32 | 0x2A8;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000E40), p.r[2]);
                p.pc = 0x80127BCC;
            }
            0x80127BA0 => {
                p.cycles += 11;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF008);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E10), p.r[2]);
                p.r[2] = 0u32 | 0x2A8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E14), p.r[2]);
                p.pc = 0x80127BCC;
            }
            0x80127BCC => {
                p.cycles += 2;
                p.r[31] = 0x80127BD4;
                p.pc = 0x80138888;
                return;
            }
            0x80127BD4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80127BF0 } else { 0x80127BE0 };
            }
            0x80127BE0 => {
                p.cycles += 2;
                p.r[31] = 0x80127BE8;
                p.pc = 0x80138888;
                return;
            }
            0x80127BE8 => {
                p.cycles += 2;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80127BFC;
            }
            0x80127BF0 => {
                p.cycles += 2;
                p.r[31] = 0x80127BF8;
                p.pc = 0x80138888;
                return;
            }
            0x80127BF8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80127BFC;
            }
            0x80127BFC => {
                p.cycles += 6;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2] << 2;
                p.pc = if b_taken { 0x80127C18 } else { 0x80127C14 };
            }
            0x80127C14 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                p.pc = 0x80127C18;
            }
            0x80127C18 => {
                p.cycles += 6;
                p.r[2] = ((p.r[3] as i32) >> 3) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00000E18), p.r[2] as u16);
                p.r[31] = 0x80127C30;
                p.pc = 0x80138888;
                return;
            }
            0x80127C30 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80127C4C } else { 0x80127C3C };
            }
            0x80127C3C => {
                p.cycles += 2;
                p.r[31] = 0x80127C44;
                p.pc = 0x80138888;
                return;
            }
            0x80127C44 => {
                p.cycles += 2;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80127C58;
            }
            0x80127C4C => {
                p.cycles += 2;
                p.r[31] = 0x80127C54;
                p.pc = 0x80138888;
                return;
            }
            0x80127C54 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80127C58;
            }
            0x80127C58 => {
                p.cycles += 6;
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[2] << 2;
                p.pc = if b_taken { 0x80127C74 } else { 0x80127C70 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127c70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80127C70 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                p.pc = 0x80127C74;
            }
            0x80127C74 => {
                p.cycles += 27;
                p.r[2] = ((p.r[3] as i32) >> 3) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00000E1A), p.r[2] as u16);
                p.r[2] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0u32 | 0xFFF;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000E1C), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000E20), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000E22), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000E24), 0u32 as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80127CE0 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = 0x80127D0C;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = 0x8011EDAC;
                return;
            }
            0x80127D0C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] == p.r[3];
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80127D30 } else { 0x80127D18 };
            }
            0x80127D18 => {
                p.cycles += 2;
                p.r[31] = 0x80127D20;
                p.pc = 0x8011EDAC;
                return;
            }
            0x80127D20 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] != p.r[3];
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80127E2C } else { 0x80127D2C };
                if b_taken { return; }
            }
            0x80127D2C => {
                p.cycles += 1;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = 0x80127D30;
            }
            0x80127D30 => {
                p.cycles += 4;
                p.r[17] = 0x80190000;
                p.r[17] = p.r[17].wrapping_add(0x00000DFD);
                p.r[19] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x80127D40;
            }
            0x80127D40 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[19].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80127E0C } else { 0x80127D50 };
                if b_taken { return; }
            }
            0x80127D50 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[17].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80127E0C } else { 0x80127D60 };
                if b_taken { return; }
            }
            0x80127D60 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x80127D70;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x80127D70 => {
                p.cycles += 6;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x00000E0C);
                p.r[16] = p.r[18].wrapping_add(p.r[16]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127D88;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127D88 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127D94;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x80127D94 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[18]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00000DFE)) as i16 as i32) as u32;
                p.r[4] = 0u32 | 0x1FE;
                p.r[31] = 0x80127DAC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x80127DAC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127DB8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80127DB8 => {
                p.cycles += 2;
                p.r[31] = 0x80127DC0;
                p.pc = 0x800D3590;
                return;
            }
            0x80127DC0 => {
                p.cycles += 2;
                p.r[31] = 0x80127DC8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80127DC8 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80127DDC;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80127DDC => {
                p.cycles += 2;
                p.r[31] = 0x80127DE4;
                p.pc = 0x800D3590;
                return;
            }
            0x80127DE4 => {
                p.cycles += 2;
                p.r[31] = 0x80127DEC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127dec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80127DEC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80127E00;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80127E00 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[19].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x80127E0C;
            }
            0x80127E0C => {
                p.cycles += 6;
                p.r[17] = p.r[17].wrapping_add(0x0000002C);
                p.r[19] = p.r[19].wrapping_add(0x0000002C);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                p.pc = if b_taken { 0x80127D40 } else { 0x80127E24 };
                if b_taken { return; }
            }
            0x80127E24 => {
                p.cycles += 2;
                p.pc = 0x80128100;
                return;
            }
            0x80127E2C => {
                p.cycles += 8;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00000DFC);
                p.r[23] = p.r[2].wrapping_add(0x00000024);
                p.r[20] = p.r[2].wrapping_add(0x00000001);
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[21] = p.r[19].wrapping_add(0x00000010);
                p.r[18] = p.r[21].wrapping_add(0u32);
                p.r[22] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80127E4C;
            }
            0x80127E4C => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[19].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801280DC } else { 0x80127E5C };
                if b_taken { return; }
            }
            0x80127E5C => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[20].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801280DC } else { 0x80127E6C };
                if b_taken { return; }
            }
            0x80127E6C => {
                p.cycles += 12;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000E00)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[22].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000E00)) as i16 as i32) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80127EB0 } else { 0x80127E9C };
            }
            0x80127E9C => {
                p.cycles += 2;
                p.r[31] = 0x80127EA4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127EA4 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80127EB0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x80127EB0 => {
                p.cycles += 13;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00000E02)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00000E02), p.r[3] as u16);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80127EF0 } else { 0x80127EE4 };
            }
            0x80127EE4 => {
                p.cycles += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00000E02), p.r[2] as u16);
                p.pc = 0x80127EF0;
            }
            0x80127EF0 => {
                p.cycles += 2;
                p.r[31] = 0x80127EF8;
                p.pc = 0x80138888;
                return;
            }
            0x80127EF8 => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000E02)) as i16 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80127F18 } else { 0x80127F14 };
            }
            0x80127F14 => {
                p.cycles += 1;
                p.on_break(0x80127F14);
                return;
            }
            0x80127F18 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80127F30 } else { 0x80127F24 };
            }
            0x80127F24 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80127F30 } else { 0x80127F2C };
            }
            0x80127F2C => {
                p.cycles += 1;
                p.on_break(0x80127F2C);
                return;
            }
            0x80127F30 => {
                p.cycles += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80127F94 } else { 0x80127F40 };
                if b_taken { return; }
            }
            0x80127F40 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x52;
                p.r[6] = 0u32 | 0x52;
                p.r[31] = 0x80127F50;
                p.r[7] = 0u32 | 0x30;
                p.pc = 0x8010BDE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80127f50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80127F50 => {
                p.cycles += 2;
                p.r[31] = 0x80127F58;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x80127F58 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80127F80 } else { 0x80127F64 };
            }
            0x80127F64 => {
                p.cycles += 2;
                p.r[31] = 0x80127F6C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x80127F6C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127F78;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x80127F78 => {
                p.cycles += 2;
                p.pc = 0x80127F94;
            }
            0x80127F80 => {
                p.cycles += 2;
                p.r[31] = 0x80127F88;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x80127F88 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127F94;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x80127F94 => {
                p.cycles += 9;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000E00)) as i16 as i32) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000E04)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.pc = if b_taken { 0x80128058 } else { 0x80127FB8 };
            }
            0x80127FB8 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x80127FCC;
                p.r[7] = 0u32 | 0xC8;
                p.pc = 0x800DC45C;
                return;
            }
            0x80127FCC => {
                p.cycles += 4;
                p.r[16] = p.r[17].wrapping_add(p.r[21]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127FDC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80127FDC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80127FE8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011223C;
                return;
            }
            0x80127FE8 => {
                p.cycles += 15;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00000E08));
                p.r[6] = p.r[21].wrapping_add(0x0000000C);
                p.r[6] = p.r[17].wrapping_add(p.r[6]);
                p.r[7] = p.r[17].wrapping_add(p.r[23]);
                p.r[2] = 0u32 | 0x28;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x78;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80128024;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.pc = 0x8014B820;
                return;
            }
            0x80128024 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00000DFE)) as i16 as i32) as u32;
                p.r[4] = 0u32 | 0x1FE;
                p.r[31] = 0x8012803C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x8012803C => {
                p.cycles += 7;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000E04)) as i16 as i32) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00000E00)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.pc = 0x80128058;
            }
            0x80128058 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801280DC } else { 0x80128060 };
                if b_taken { return; }
            }
            0x80128060 => {
                p.cycles += 2;
                p.r[31] = 0x80128068;
                p.pc = 0x800D1C18;
                return;
            }
            0x80128068 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[21]);
                p.pc = if b_taken { 0x80128080 } else { 0x80128070 };
            }
            0x80128070 => {
                p.cycles += 2;
                p.r[31] = 0x80128078;
                p.r[4] = p.r[17].wrapping_add(p.r[21]);
                p.pc = 0x800D3550;
                return;
            }
            0x80128078 => {
                p.cycles += 2;
                p.pc = 0x80128088;
                return;
            }
            0x80128080 => {
                p.cycles += 2;
                p.r[31] = 0x80128088;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128088(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128088 => {
                p.cycles += 2;
                p.r[31] = 0x80128090;
                p.pc = 0x800D3590;
                return;
            }
            0x80128090 => {
                p.cycles += 2;
                p.r[31] = 0x80128098;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80128098 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x801280AC;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x801280AC => {
                p.cycles += 2;
                p.r[31] = 0x801280B4;
                p.pc = 0x800D3590;
                return;
            }
            0x801280B4 => {
                p.cycles += 2;
                p.r[31] = 0x801280BC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801280BC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x801280D0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x801280D0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[19].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x801280DC;
            }
            0x801280DC => {
                p.cycles += 9;
                p.r[20] = p.r[20].wrapping_add(0x0000002C);
                p.r[19] = p.r[19].wrapping_add(0x0000002C);
                p.r[17] = p.r[17].wrapping_add(0x0000002C);
                p.r[18] = p.r[18].wrapping_add(0x0000002C);
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00000E55);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[22] = p.r[22].wrapping_add(0x0000002C);
                p.pc = if b_taken { 0x80127E4C } else { 0x80128100 };
                if b_taken { return; }
            }
            0x80128100 => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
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
                p.pc = j_tgt;
                return;
            }
            0x80128130 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128138 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128140 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128148 => {
                p.cycles += 4;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1FA;
                let b_taken = p.r[6] != p.r[2];
                p.r[2] = 0u32 | 0x1FB;
                p.pc = if b_taken { 0x8012819C } else { 0x80128158 };
            }
            0x80128158 => {
                p.cycles += 17;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001DC));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009D8), p.r[4]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009DC), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009E0), p.r[3]);
                p.r[2] = 0u32 | 0x1FB;
                p.pc = 0x8012819C;
            }
            0x8012819C => {
                p.cycles += 2;
                let b_taken = p.r[6] != p.r[2];
                p.pc = if b_taken { 0x801281E4 } else { 0x801281A4 };
            }
            0x801281A4 => {
                p.cycles += 16;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001E0));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009D8), p.r[4]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009DC), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000009E0), p.r[3]);
                p.pc = 0x801281E4;
            }
            0x801281E4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801281EC => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x80128208;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8016006C;
                return;
            }
            0x80128208 => {
                p.cycles += 3;
                p.r[16] = 0u32 | 0x1;
                p.r[18] = 0u32 | 0xE0;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = 0x80128214;
            }
            0x80128214 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x80128280 } else { 0x80128220 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128220(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128220 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x6;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x80128280 } else { 0x8012822C };
            }
            0x8012822C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x11;
                p.pc = if b_taken { 0x80128280 } else { 0x80128234 };
            }
            0x80128234 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x14;
                p.pc = if b_taken { 0x80128280 } else { 0x8012823C };
            }
            0x8012823C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x27;
                p.pc = if b_taken { 0x80128280 } else { 0x80128244 };
            }
            0x80128244 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x16;
                p.pc = if b_taken { 0x80128280 } else { 0x8012824C };
            }
            0x8012824C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x21;
                p.pc = if b_taken { 0x80128280 } else { 0x80128254 };
            }
            0x80128254 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x80128280 } else { 0x8012825C };
            }
            0x8012825C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x22;
                p.pc = if b_taken { 0x80128280 } else { 0x80128264 };
            }
            0x80128264 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x80128280 } else { 0x8012826C };
            }
            0x8012826C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x3B;
                p.pc = if b_taken { 0x80128280 } else { 0x80128274 };
            }
            0x80128274 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0xC;
                p.pc = if b_taken { 0x80128288 } else { 0x8012827C };
            }
            0x8012827C => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                p.pc = 0x80128280;
            }
            0x80128280 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80128370;
                return;
            }
            0x80128288 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x801282E8 } else { 0x80128290 };
                if b_taken { return; }
            }
            0x80128290 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xE;
                p.pc = if b_taken { 0x801282E8 } else { 0x80128298 };
                if b_taken { return; }
            }
            0x80128298 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282A0 };
                if b_taken { return; }
            }
            0x801282A0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x13;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282A8 };
                if b_taken { return; }
            }
            0x801282A8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x23;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282B0 };
                if b_taken { return; }
            }
            0x801282B0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x2B;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282B8 };
                if b_taken { return; }
            }
            0x801282B8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x37;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282C0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801282c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801282C0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282C8 };
            }
            0x801282C8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x3D;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282D0 };
            }
            0x801282D0 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x31;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282D8 };
            }
            0x801282D8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xB;
                p.pc = if b_taken { 0x801282E8 } else { 0x801282E0 };
            }
            0x801282E0 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x18;
                p.pc = if b_taken { 0x801282F4 } else { 0x801282E8 };
            }
            0x801282E8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x80128370;
                return;
            }
            0x801282F4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x80128324 } else { 0x801282FC };
            }
            0x801282FC => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xF;
                p.pc = if b_taken { 0x80128324 } else { 0x80128304 };
            }
            0x80128304 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80128324 } else { 0x8012830C };
            }
            0x8012830C => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0x1D;
                p.pc = if b_taken { 0x80128324 } else { 0x80128314 };
            }
            0x80128314 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80128324 } else { 0x8012831C };
            }
            0x8012831C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x80128330 } else { 0x80128324 };
            }
            0x80128324 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                p.r[5] = 0u32 | 0x4;
                p.pc = 0x80128370;
                return;
            }
            0x80128330 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x80128344 } else { 0x80128338 };
            }
            0x80128338 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000338);
                p.r[5] = 0u32 | 0x5;
                p.pc = 0x80128370;
                return;
            }
            0x80128344 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x1C;
                p.pc = if b_taken { 0x80128358 } else { 0x8012834C };
            }
            0x8012834C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000158);
                p.r[5] = 0u32 | 0x6;
                p.pc = 0x80128370;
                return;
            }
            0x80128358 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[4] = p.r[17].wrapping_add(p.r[18]);
                p.pc = if b_taken { 0x8012836C } else { 0x80128360 };
            }
            0x80128360 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x000002FC);
                p.r[5] = 0u32 | 0x7;
                p.pc = 0x80128370;
                return;
            }
            0x8012836C => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80128370;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128370(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128370 => {
                p.cycles += 2;
                p.r[31] = 0x80128378;
                p.r[18] = p.r[18].wrapping_add(0x00000014);
                p.pc = 0x8015E190;
                return;
            }
            0x80128378 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 67 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80128214 } else { 0x80128388 };
                if b_taken { return; }
            }
            0x80128388 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000608);
                p.r[31] = 0x80128394;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8015E190;
                return;
            }
            0x80128394 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x0000061C);
                p.r[31] = 0x801283A0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8015E190;
                return;
            }
            0x801283A0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000630);
                p.r[31] = 0x801283AC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8015E190;
                return;
            }
            0x801283AC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000644);
                p.r[31] = 0x801283B8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8015E190;
                return;
            }
            0x801283B8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000658);
                p.r[31] = 0x801283C4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8015E190;
                return;
            }
            0x801283C4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x0000066C);
                p.r[31] = 0x801283D0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8015E190;
                return;
            }
            0x801283D0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0x00000680);
                p.r[31] = 0x801283DC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8015E190;
                return;
            }
            0x801283DC => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801283F8 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x14;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF278);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80128420;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.pc = 0x801461C0;
                return;
            }
            0x80128420 => {
                p.cycles += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF478), p.r[2]);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80128470 } else { 0x8012843C };
            }
            0x8012843C => {
                p.cycles += 1;
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80128440;
            }
            0x80128440 => {
                p.cycles += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                p.pc = if b_taken { 0x80128470 } else { 0x80128448 };
            }
            0x80128448 => {
                p.cycles += 4;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF278);
                p.r[31] = 0x80128458;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801461C0;
                return;
            }
            0x80128458 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF478), p.r[2]);
                let b_taken = p.r[2] == p.r[18];
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80128440 } else { 0x80128470 };
                if p.cycles >= p.next_event { return; }
            }
            0x80128470 => {
                p.cycles += 2;
                p.r[31] = 0x80128478;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x801467A8;
                return;
            }
            0x80128478 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128494 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x801284CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8015F194;
                return;
            }
            0x801284CC => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80128524 } else { 0x801284D8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801284d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801284D8 => {
                p.cycles += 9;
                p.r[5] = p.r[17] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.r[5] = p.r[5] << 2;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000040DC);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x801284FC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015F378;
                return;
            }
            0x801284FC => {
                p.cycles += 8;
                p.r[4] = p.r[18].wrapping_add(0x00000658);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[5].wrapping_add(0x00000020), p.r[19]);
                p.w32(p.r[5].wrapping_add(0x00000024), p.r[20]);
                p.w32(p.r[5].wrapping_add(0x00000028), p.r[21]);
                p.r[31] = 0x8012851C;
                p.pc = 0x8015E57C;
                return;
            }
            0x8012851C => {
                p.cycles += 2;
                p.r[31] = 0x80128524;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D3908;
                return;
            }
            0x80128524 => {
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
            0x8012854C => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x8012858C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8015F194;
                return;
            }
            0x8012858C => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80128714 } else { 0x80128598 };
                if b_taken { return; }
            }
            0x80128598 => {
                p.cycles += 9;
                p.r[5] = p.r[17] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.r[5] = p.r[5] << 2;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x000040DC);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801285BC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015F378;
                return;
            }
            0x801285BC => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[19]);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[20]);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[22]);
                let b_taken = p.r[21] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80128660 } else { 0x801285D0 };
                if b_taken { return; }
            }
            0x801285D0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x9;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x80128608 } else { 0x801285DC };
            }
            0x801285DC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801285F4 } else { 0x801285E4 };
            }
            0x801285E4 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80128628 } else { 0x801285EC };
            }
            0x801285EC => {
                p.cycles += 2;
                p.pc = 0x801286F4;
                return;
            }
            0x801285F4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[17] == p.r[2];
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80128644 } else { 0x80128600 };
                if b_taken { return; }
            }
            0x80128600 => {
                p.cycles += 2;
                p.pc = 0x801286F4;
                return;
            }
            0x80128608 => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0x00000630);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80128618;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015E57C;
                return;
            }
            0x80128618 => {
                p.cycles += 2;
                p.r[31] = 0x80128620;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D38F0;
                return;
            }
            0x80128620 => {
                p.cycles += 2;
                p.pc = 0x80128714;
                return;
            }
            0x80128628 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0x00000608);
                p.r[31] = 0x80128634;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015E57C;
                return;
            }
            0x80128634 => {
                p.cycles += 2;
                p.r[31] = 0x8012863C;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D38D8;
                return;
            }
            0x8012863C => {
                p.cycles += 2;
                p.pc = 0x80128714;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128644(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128644 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0x0000066C);
                p.r[31] = 0x80128650;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015E57C;
                return;
            }
            0x80128650 => {
                p.cycles += 2;
                p.r[31] = 0x80128658;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D38C0;
                return;
            }
            0x80128658 => {
                p.cycles += 2;
                p.pc = 0x80128714;
                return;
            }
            0x80128660 => {
                p.cycles += 2;
                let b_taken = p.r[21] != p.r[2];
                p.r[2] = 0u32 | 0x9;
                p.pc = if b_taken { 0x80128714 } else { 0x80128668 };
                if b_taken { return; }
            }
            0x80128668 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012869C } else { 0x80128670 };
            }
            0x80128670 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80128688 } else { 0x80128678 };
            }
            0x80128678 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801286BC } else { 0x80128680 };
            }
            0x80128680 => {
                p.cycles += 2;
                p.pc = 0x801286F4;
            }
            0x80128688 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[17] == p.r[2];
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801286D8 } else { 0x80128694 };
            }
            0x80128694 => {
                p.cycles += 2;
                p.pc = 0x801286F4;
            }
            0x8012869C => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0x00000644);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801286AC;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015E57C;
                return;
            }
            0x801286AC => {
                p.cycles += 2;
                p.r[31] = 0x801286B4;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D38FC;
                return;
            }
            0x801286B4 => {
                p.cycles += 2;
                p.pc = 0x80128714;
                return;
            }
            0x801286BC => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0x0000061C);
                p.r[31] = 0x801286C8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015E57C;
                return;
            }
            0x801286C8 => {
                p.cycles += 2;
                p.r[31] = 0x801286D0;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D38E4;
                return;
            }
            0x801286D0 => {
                p.cycles += 2;
                p.pc = 0x80128714;
                return;
            }
            0x801286D8 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0x00000680);
                p.r[31] = 0x801286E4;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015E57C;
                return;
            }
            0x801286E4 => {
                p.cycles += 2;
                p.r[31] = 0x801286EC;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D38CC;
                return;
            }
            0x801286EC => {
                p.cycles += 2;
                p.pc = 0x80128714;
                return;
            }
            0x801286F4 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80128714;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128714(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128714 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x80128740 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[6] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x801287BC } else { 0x80128754 };
            }
            0x80128754 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x9;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012878C } else { 0x80128760 };
            }
            0x80128760 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80128778 } else { 0x80128768 };
            }
            0x80128768 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x8012879C } else { 0x80128770 };
            }
            0x80128770 => {
                p.cycles += 2;
                p.pc = 0x80128834;
                return;
            }
            0x80128778 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x801287AC } else { 0x80128784 };
            }
            0x80128784 => {
                p.cycles += 2;
                p.pc = 0x80128834;
                return;
            }
            0x8012878C => {
                p.cycles += 2;
                p.r[31] = 0x80128794;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D38F0;
                return;
            }
            0x80128794 => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0x00000630);
                p.pc = 0x80128828;
                return;
            }
            0x8012879C => {
                p.cycles += 2;
                p.r[31] = 0x801287A4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D38D8;
                return;
            }
            0x801287A4 => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0x00000608);
                p.pc = 0x80128828;
                return;
            }
            0x801287AC => {
                p.cycles += 2;
                p.r[31] = 0x801287B4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D38C0;
                return;
            }
            0x801287B4 => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0x0000066C);
                p.pc = 0x80128828;
                return;
            }
            0x801287BC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[6] != p.r[2];
                p.r[2] = 0u32 | 0x9;
                p.pc = if b_taken { 0x80128834 } else { 0x801287C8 };
                if b_taken { return; }
            }
            0x801287C8 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 10 { 1 } else { 0 };
                p.pc = if b_taken { 0x801287FC } else { 0x801287D0 };
                if b_taken { return; }
            }
            0x801287D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801287E8 } else { 0x801287D8 };
            }
            0x801287D8 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x8012880C } else { 0x801287E0 };
                if b_taken { return; }
            }
            0x801287E0 => {
                p.cycles += 2;
                p.pc = 0x80128834;
                return;
            }
            0x801287E8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x8012881C } else { 0x801287F4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

