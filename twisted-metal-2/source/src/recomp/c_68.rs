// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8013B0AC {
        if v_pc >= 0x8013A32C && v_pc <= 0x8013A540 { f_8013a32c(p); return; }
        if v_pc >= 0x8013A560 && v_pc <= 0x8013A664 { f_8013a560(p); return; }
        if v_pc >= 0x8013A66C && v_pc <= 0x8013A7D8 { f_8013a66c(p); return; }
        if v_pc >= 0x8013A7E8 && v_pc <= 0x8013A938 { f_8013a7e8(p); return; }
        if v_pc >= 0x8013A940 && v_pc <= 0x8013AA88 { f_8013a940(p); return; }
        if v_pc >= 0x8013AA98 && v_pc <= 0x8013ABB0 { f_8013aa98(p); return; }
        if v_pc >= 0x8013ABE4 && v_pc <= 0x8013AE80 { f_8013abe4(p); return; }
        if v_pc >= 0x8013AE94 && v_pc <= 0x8013B0A4 { f_8013ae94(p); return; }
    } else {
        if v_pc >= 0x8013B0AC && v_pc <= 0x8013B1E0 { f_8013b0ac(p); return; }
        if v_pc >= 0x8013B1E4 && v_pc <= 0x8013B36C { f_8013b1e4(p); return; }
        if v_pc >= 0x8013B384 && v_pc <= 0x8013B4D0 { f_8013b384(p); return; }
        if v_pc >= 0x8013B4D8 && v_pc <= 0x8013B6B4 { f_8013b4d8(p); return; }
        if v_pc >= 0x8013B6BC && v_pc <= 0x8013B7C4 { f_8013b6bc(p); return; }
        if v_pc >= 0x8013B7D8 && v_pc <= 0x8013B9A4 { f_8013b7d8(p); return; }
        if v_pc >= 0x8013B9CC && v_pc <= 0x8013BB64 { f_8013b9cc(p); return; }
        if v_pc >= 0x8013BB70 && v_pc <= 0x8013BD3C { f_8013bb70(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8013a32c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013A32C => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001CBC));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013A35C } else { 0x8013A344 };
            }
            0x8013A344 => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002B1B)) as u32;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00005308);
                p.r[2] = p.r[2] << 3;
                p.pc = 0x8013A370;
            }
            0x8013A35C => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002B1B)) as u32;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00004B08);
                p.r[2] = p.r[2] << 3;
                p.pc = 0x8013A370;
            }
            0x8013A370 => {
                p.cycles += 16;
                p.r[7] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B18));
                p.r[5] = p.r16(p.r[7].wrapping_add(0x00000000)) as u32;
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
                p.pc = if b_taken { 0x8013A3E8 } else { 0x8013A3B0 };
            }
            0x8013A3B0 => {
                p.cycles += 14;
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
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[2]);
                p.pc = 0x8013A3E8;
            }
            0x8013A3E8 => {
                p.cycles += 4;
                p.r[4] = p.r16(p.r[7].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x8013A48C } else { 0x8013A3F8 };
            }
            0x8013A3F8 => {
                p.cycles += 10;
                p.r[7] = 0x801B0000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00002B18));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[7] >> (p.r[2] & 31);
                p.r[2] = 0u32 | 0x1;
                p.r[5] = p.r[2] << (p.r[3] & 31);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[6].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013A428 } else { 0x8013A420 };
            }
            0x8013A420 => {
                p.cycles += 2;
                p.r[2] = p.r[5] << 1;
                p.r[6] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8013A428;
            }
            0x8013A428 => {
                p.cycles += 11;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002D18));
                p.r[5] = p.r[7] << (p.r[4] & 31);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002B18), p.r[5]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[4] & 0x10;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D18), p.r[4]);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013A48C } else { 0x8013A454 };
            }
            0x8013A454 => {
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
                p.pc = 0x8013A48C;
            }
            0x8013A48C => {
                p.cycles += 5;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001CBC));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013A4B0 } else { 0x8013A4A0 };
            }
            0x8013A4A0 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8013A4D4 } else { 0x8013A4A8 };
            }
            0x8013A4A8 => {
                p.cycles += 2;
                p.pc = 0x8013A4F4;
            }
            0x8013A4B0 => {
                p.cycles += 9;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00005AE0));
                                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[1] = 0x801A0000;
                p.w32(p.r[1].wrapping_add(0x00005AE0), p.r[6]);
                p.pc = 0x8013A510;
            }
            0x8013A4D4 => {
                p.cycles += 8;
                p.r[2] = 0x80200000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFACF0));
                                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFACF0), p.r[2]);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013A510;
            }
            0x8013A4F4 => {
                p.cycles += 7;
                p.r[2] = 0x801F0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00005A8C));
                                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[1] = 0x801F0000;
                p.w32(p.r[1].wrapping_add(0x00005A8C), p.r[2]);
                p.pc = 0x8013A510;
            }
            0x8013A510 => {
                p.cycles += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00001CBC));
                p.r[3] = 0u32 | 0x6;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00001CBC), p.r[2]);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8013A538 } else { 0x8013A530 };
            }
            0x8013A530 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00001CBC), 0u32);
                p.pc = 0x8013A538;
            }
            0x8013A538 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[6] << 2;
                p.pc = j_tgt;
                return;
            }
            0x8013A540 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAC64), p.r[4]);
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFFAD34), p.r[5]);
                p.r[31] = 0x8013A560;
                p.pc = 0x8013DA48;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a560(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013A560 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A570 => {
                p.cycles += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BA8)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A580 => {
                p.cycles += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A590 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[16] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8013A5B8 } else { 0x8013A5A8 };
            }
            0x8013A5A8 => {
                p.cycles += 2;
                p.r[31] = 0x8013A5B0;
                p.pc = 0x8013C028;
                return;
            }
            0x8013A5B0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8013A5E8;
            }
            0x8013A5B8 => {
                p.cycles += 2;
                p.r[31] = 0x8013A5C0;
                p.pc = 0x8013C098;
                return;
            }
            0x8013A5C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013A5E8 } else { 0x8013A5C8 };
            }
            0x8013A5C8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x8013A5E8 } else { 0x8013A5D4 };
            }
            0x8013A5D4 => {
                p.cycles += 2;
                p.r[31] = 0x8013A5DC;
                p.pc = 0x8013BF34;
                return;
            }
            0x8013A5DC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013A5E8 } else { 0x8013A5E4 };
            }
            0x8013A5E4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8013A5E8;
            }
            0x8013A5E8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A5FC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013A60C;
                p.pc = 0x8013BE4C;
                return;
            }
            0x8013A60C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A61C => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BA4), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A634 => {
                p.cycles += 4;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = if p.r[4] < 0x0000001C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8013A65C } else { 0x8013A644 };
            }
            0x8013A644 => {
                p.cycles += 6;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BBC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.pc = 0x8013A664;
            }
            0x8013A65C => {
                p.cycles += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00000498);
                p.pc = 0x8013A664;
            }
            0x8013A664 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a66c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013A66C => {
                p.cycles += 4;
                p.r[4] = p.r[4] & 0xFF;
                p.r[2] = if p.r[4] < 0x00000007 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8013A694 } else { 0x8013A67C };
            }
            0x8013A67C => {
                p.cycles += 6;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006C3C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.pc = 0x8013A69C;
            }
            0x8013A694 => {
                p.cycles += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00000498);
                p.pc = 0x8013A69C;
            }
            0x8013A69C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A6A4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013A6B4;
                p.pc = 0x8013B2F8;
                return;
            }
            0x8013A6B4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A6C4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013A6D4;
                p.pc = 0x8013B57C;
                return;
            }
            0x8013A6D4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A6E4 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B98));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A6FC => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B9C));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B9C), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A714 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA0));
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BA0), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013A72C => {
                p.cycles += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x3;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[20] & 0xFF;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006B18);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0x80170000;
                p.r[21] = p.r32(p.r[21].wrapping_add(0x00006B98));
                p.r[2] = p.r[18] << 2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[2] = 0u32 | 0x10;
                p.pc = 0x8013A788;
            }
            0x8013A788 => {
                p.cycles += 2;
                let b_taken = p.r[18] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013A7B8 } else { 0x8013A790 };
            }
            0x8013A790 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BA8)) as u32;
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013A7B8 } else { 0x8013A7A8 };
            }
            0x8013A7A8 => {
                p.cycles += 2;
                p.r[31] = 0x8013A7B0;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013BD3C;
                return;
            }
            0x8013A7B0 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013A82C;
                return;
            }
            0x8013A7B8 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x8013A80C } else { 0x8013A7C0 };
                if b_taken { return; }
            }
            0x8013A7C0 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[31] = 0x8013A7D0;
                p.pc = 0x8013BD3C;
                return;
            }
            0x8013A7D0 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x8013A800 } else { 0x8013A7D8 };
                if b_taken { return; }
            }
            0x8013A7D8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8013A800 } else { 0x8013A7E8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a7e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013A7E8 => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8013A7F8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013A7F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013A824 } else { 0x8013A800 };
            }
            0x8013A800 => {
                p.cycles += 3;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[21]);
                p.r[4] = p.r[20] & 0xFF;
                p.pc = 0x8013A80C;
            }
            0x8013A80C => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8013A81C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013A81C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013A844 } else { 0x8013A824 };
            }
            0x8013A824 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013A82C;
            }
            0x8013A82C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x8013A788 } else { 0x8013A834 };
                if b_taken { return; }
            }
            0x8013A834 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[21]);
                p.r[23] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[23].wrapping_add(0x00000001);
                p.pc = 0x8013A844;
            }
            0x8013A844 => {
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
            0x8013A874 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x3;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[19] & 0xFF;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006B18);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0x80170000;
                p.r[20] = p.r32(p.r[20].wrapping_add(0x00006B98));
                p.r[2] = p.r[18] << 2;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[2] = 0u32 | 0x10;
                p.pc = 0x8013A8C8;
            }
            0x8013A8C8 => {
                p.cycles += 2;
                let b_taken = p.r[18] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013A8F8 } else { 0x8013A8D0 };
            }
            0x8013A8D0 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BA8)) as u32;
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013A8F8 } else { 0x8013A8E8 };
            }
            0x8013A8E8 => {
                p.cycles += 2;
                p.r[31] = 0x8013A8F0;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013BD3C;
                return;
            }
            0x8013A8F0 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013A96C;
                return;
            }
            0x8013A8F8 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[19] & 0xFF;
                p.pc = if b_taken { 0x8013A94C } else { 0x8013A900 };
                if b_taken { return; }
            }
            0x8013A900 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[31] = 0x8013A910;
                p.pc = 0x8013BD3C;
                return;
            }
            0x8013A910 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x8013A940 } else { 0x8013A918 };
                if b_taken { return; }
            }
            0x8013A918 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8013A940 } else { 0x8013A928 };
                if b_taken { return; }
            }
            0x8013A928 => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013A938;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013A938 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013A964 } else { 0x8013A940 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013a940(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013A940 => {
                p.cycles += 3;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[20]);
                p.r[4] = p.r[19] & 0xFF;
                p.pc = 0x8013A94C;
            }
            0x8013A94C => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013A95C;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x8013B84C;
                return;
            }
            0x8013A95C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[22].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013A984 } else { 0x8013A964 };
            }
            0x8013A964 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013A96C;
            }
            0x8013A96C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x8013A8C8 } else { 0x8013A974 };
                if b_taken { return; }
            }
            0x8013A974 => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[20]);
                p.r[22] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[22].wrapping_add(0x00000001);
                p.pc = 0x8013A984;
            }
            0x8013A984 => {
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
            0x8013A9B0 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x3;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[20] & 0xFF;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006B18);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0x80170000;
                p.r[21] = p.r32(p.r[21].wrapping_add(0x00006B98));
                p.r[2] = p.r[18] << 2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.pc = 0x8013AA00;
            }
            0x8013AA00 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x10;
                let b_taken = p.r[18] != p.r[2];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013AA34 } else { 0x8013AA0C };
            }
            0x8013AA0C => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BA8)) as u32;
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013AA34 } else { 0x8013AA24 };
            }
            0x8013AA24 => {
                p.cycles += 2;
                p.r[31] = 0x8013AA2C;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013BD3C;
                return;
            }
            0x8013AA2C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013AAA8;
                return;
            }
            0x8013AA34 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x8013AA88 } else { 0x8013AA3C };
            }
            0x8013AA3C => {
                p.cycles += 4;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), 0u32);
                p.r[31] = 0x8013AA4C;
                p.pc = 0x8013BD3C;
                return;
            }
            0x8013AA4C => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x8013AA7C } else { 0x8013AA54 };
            }
            0x8013AA54 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8013AA7C } else { 0x8013AA64 };
            }
            0x8013AA64 => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8013AA74;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            0x8013AA74 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013AAA0 } else { 0x8013AA7C };
                if b_taken { return; }
            }
            0x8013AA7C => {
                p.cycles += 3;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[21]);
                p.r[4] = p.r[20] & 0xFF;
                p.pc = 0x8013AA88;
            }
            0x8013AA88 => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8013AA98;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B84C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013aa98(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013AA98 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013AAB8 } else { 0x8013AAA0 };
            }
            0x8013AAA0 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013AAA8;
            }
            0x8013AAA8 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x8013AA00 } else { 0x8013AAB0 };
                if b_taken { return; }
            }
            0x8013AAB0 => {
                p.cycles += 2;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006B98), p.r[21]);
                p.pc = 0x8013AAB8;
            }
            0x8013AAB8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013AAD4 } else { 0x8013AAC0 };
            }
            0x8013AAC0 => {
                p.cycles += 2;
                p.r[31] = 0x8013AAC8;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8013B2F8;
                return;
            }
            0x8013AAC8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] ^ 0x2;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x8013AAD8;
            }
            0x8013AAD4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013AAD8;
            }
            0x8013AAD8 => {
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
            0x8013AB04 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013AB14;
                p.pc = 0x8013BCB4;
                return;
            }
            0x8013AB14 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013AB28 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013AB38;
                p.pc = 0x8013CC40;
                return;
            }
            0x8013AB38 => {
                p.cycles += 5;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013AB4C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[31] = 0x8013AB60;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x80145350;
                return;
            }
            0x8013AB60 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013AB70 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013AB80;
                p.pc = 0x8013CAD4;
                return;
            }
            0x8013AB80 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013AB90 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8013ABA0;
                p.pc = 0x8013C81C;
                return;
            }
            0x8013ABA0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013ABB0 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0x3;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8013ABE4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013abe4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013ABE4 => {
                p.cycles += 3;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8013ABF0;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8013C724;
                return;
            }
            0x8013ABF0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013AC00 } else { 0x8013ABF8 };
            }
            0x8013ABF8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8013AC0C;
            }
            0x8013AC00 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[20];
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013ABE4 } else { 0x8013AC08 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013AC08 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013AC0C;
            }
            0x8013AC0C => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013AC30 => {
                p.cycles += 48;
                p.r[3] = 0x1B4E0000;
                p.r[3] = p.r[3] | 0x81B5;
                p.r[4] = p.r[4].wrapping_add(0x00000096);
                p.op_mult(p.r[4], p.r[3]);
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.r[7] = 0x66660000;
                p.r[7] = p.r[7] | 0x6667;
                p.r[3] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[6] = ((p.r[6] as i32) >> 3) as u32;
                p.r[6] = p.r[6].wrapping_sub(p.r[3]);
                p.r[5] = p.r[6] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[6]);
                p.r[3] = p.r[5] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.op_mult(p.r[4], p.r[7]);
                p.r[8] = p.hi;
                p.r[3] = 0x88880000;
                p.r[3] = p.r[3] | 0x8889;
                p.op_mult(p.r[6], p.r[3]);
                p.r[3] = ((p.r[6] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[9] = p.r[9].wrapping_add(p.r[6]);
                p.r[9] = ((p.r[9] as i32) >> 5) as u32;
                p.r[9] = p.r[9].wrapping_sub(p.r[3]);
                p.r[3] = p.r[9] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[9]);
                p.r[3] = p.r[3] << 2;
                p.r[6] = p.r[6].wrapping_sub(p.r[3]);
                p.op_mult(p.r[6], p.r[7]);
                p.r[8] = ((p.r[8] as i32) >> 2) as u32;
                p.r[3] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.r[8].wrapping_sub(p.r[3]);
                p.r[3] = p.r[8] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.hi;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = ((p.r[6] as i32) >> 31) as u32;
                p.op_mult(p.r[9], p.r[7]);
                p.r[7] = p.r[8] << 4;
                p.r[7] = p.r[7].wrapping_add(p.r[4]);
                p.r[5] = ((p.r[5] as i32) >> 2) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[4] = p.r[5] << 4;
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.pc = 0x8013ACF0;
            }
            0x8013ACF0 => {
                p.cycles += 17;
                p.r[3] = p.r[3] << 1;
                p.r[6] = p.r[6].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.w8(p.r[2].wrapping_add(0x00000001), p.r[4] as u8);
                p.r[4] = ((p.r[9] as i32) >> 31) as u32;
                p.w8(p.r[2].wrapping_add(0x00000002), p.r[7] as u8);
                p.r[3] = p.hi;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[5] = p.r[3] << 4;
                p.r[4] = p.r[3] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 1;
                p.r[9] = p.r[9].wrapping_sub(p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[9]);
                let j_tgt = p.r[31];
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[5] as u8);
                p.pc = j_tgt;
                return;
            }
            0x8013AD34 => {
                p.cycles += 32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[6] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                p.r[5] = p.r[3] >> 4;
                p.r[2] = p.r[5] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 1;
                p.r[3] = p.r[3] & 0xF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 4;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5] << 2;
                p.r[3] = p.r[6] >> 4;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[6] = p.r[6] & 0xF;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[3] << 4;
                p.r[5] = p.r8(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[5] >> 4;
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5] & 0xF;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF6A);
                p.pc = j_tgt;
                return;
            }
            0x8013ADB4 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[4] = 0x80170000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00006E68));
                                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013AE14 } else { 0x8013ADFC };
            }
            0x8013ADFC => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B2E4;
                return;
            }
            0x8013AE04 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x7;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.pc = 0x8013AE14;
            }
            0x8013AE14 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013AE04 } else { 0x8013AE28 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013AE28 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013AE2C;
            }
            0x8013AE2C => {
                p.cycles += 8;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x20;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                p.pc = if b_taken { 0x8013AE74 } else { 0x8013AE4C };
            }
            0x8013AE4C => {
                p.cycles += 9;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E60));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013AE2C } else { 0x8013AE70 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013AE70 => {
                p.cycles += 1;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                p.pc = 0x8013AE74;
            }
            0x8013AE74 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013AE94 } else { 0x8013AE7C };
                if b_taken { return; }
            }
            0x8013AE7C => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x8013AE80;
            }
            0x8013AE80 => {
                p.cycles += 5;
                p.w8(p.r[3].wrapping_add(0x00000000), 0u32 as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013AE80 } else { 0x8013AE94 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013ae94(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013AE94 => {
                p.cycles += 17;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E68));
                p.r[3] = 0u32 | 0x7;
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E64));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0u32 | 0x3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8013AF04 } else { 0x8013AED8 };
            }
            0x8013AED8 => {
                p.cycles += 11;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006D5C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013AF68 } else { 0x8013AF04 };
            }
            0x8013AF04 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA8));
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013AF48 } else { 0x8013AF1C };
            }
            0x8013AF1C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013AF48 } else { 0x8013AF30 };
            }
            0x8013AF30 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BB0));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BB0), p.r[2]);
                p.pc = 0x8013AF48;
            }
            0x8013AF48 => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000019)) as u32;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = p.r[2] & 0x1D;
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BA8), p.r[2]);
                p.r[1] = 0x80170000;
                p.w32(p.r[1].wrapping_add(0x00006BAC), p.r[3]);
                p.pc = 0x8013AF68;
            }
            0x8013AF68 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8013AFDC } else { 0x8013AF7C };
            }
            0x8013AF7C => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000608);
                p.r[31] = 0x8013AF8C;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013AF8C => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8013AFDC } else { 0x8013AFA0 };
            }
            0x8013AFA0 => {
                p.cycles += 15;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                p.r[6] = 0x80170000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00006BA8));
                p.r[7] = 0x80170000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00006BAC));
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BBC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000614);
                p.r[31] = 0x8013AFDC;
                p.pc = 0x801388A8;
                return;
            }
            0x8013AFDC => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x8013B2BC } else { 0x8013AFF4 };
                if b_taken { return; }
            }
            0x8013AFF4 => {
                p.cycles += 7;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(0x00000650);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8013B010 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x8013B05C } else { 0x8013B018 };
            }
            0x8013B018 => {
                p.cycles += 7;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006E74);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000014E8);
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013B158 } else { 0x8013B034 };
                if b_taken { return; }
            }
            0x8013B034 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B03C;
            }
            0x8013B03C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B03C } else { 0x8013B054 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B054 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x8013B2E4;
                return;
            }
            0x8013B05C => {
                p.cycles += 11;
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006C5C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8013B0CC } else { 0x8013B088 };
                if b_taken { return; }
            }
            0x8013B088 => {
                p.cycles += 7;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006E74);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000014E8);
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013B0C4 } else { 0x8013B0A4 };
                if b_taken { return; }
            }
            0x8013B0A4 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B0AC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b0ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013B0AC => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B0AC } else { 0x8013B0C4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B0C4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8013B2E4;
                return;
            }
            0x8013B0CC => {
                p.cycles += 8;
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006E74);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000014E8);
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013B158 } else { 0x8013B0EC };
            }
            0x8013B0EC => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B0F4;
            }
            0x8013B0F4 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B0F4 } else { 0x8013B10C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B10C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x8013B2E4;
                return;
            }
            0x8013B114 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8013B120 } else { 0x8013B11C };
            }
            0x8013B11C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x8013B120;
            }
            0x8013B120 => {
                p.cycles += 6;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E74), p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000014E8);
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013B158 } else { 0x8013B138 };
            }
            0x8013B138 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B140;
            }
            0x8013B140 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B140 } else { 0x8013B158 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B158 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x8013B2E4;
                return;
            }
            0x8013B160 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8013B16C } else { 0x8013B168 };
            }
            0x8013B168 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x8013B16C;
            }
            0x8013B16C => {
                p.cycles += 6;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E75), p.r[2] as u8);
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000014F0);
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013B22C } else { 0x8013B184 };
                if b_taken { return; }
            }
            0x8013B184 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B18C;
            }
            0x8013B18C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B18C } else { 0x8013B1A4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B1A4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x8013B2E4;
                return;
            }
            0x8013B1AC => {
                p.cycles += 13;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x000014F8);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = 0u32 | 0x4;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E76), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00006E76)) as u32;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E75);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                let b_taken = p.r[4] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8013B1FC } else { 0x8013B1E0 };
                if b_taken { return; }
            }
            0x8013B1E0 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B1E4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b1e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013B1E4 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[3] != p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B1E4 } else { 0x8013B1FC };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B1FC => {
                p.cycles += 4;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000014F0);
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013B22C } else { 0x8013B20C };
            }
            0x8013B20C => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B214;
            }
            0x8013B214 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B214 } else { 0x8013B22C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B22C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x8013B2E4;
            }
            0x8013B234 => {
                p.cycles += 13;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x000014E8);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = 0u32 | 0x5;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E75), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00006E75)) as u32;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E74);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[3] as u8);
                let b_taken = p.r[4] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8013B284 } else { 0x8013B268 };
            }
            0x8013B268 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B26C;
            }
            0x8013B26C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[3] != p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B26C } else { 0x8013B284 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B284 => {
                p.cycles += 4;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x000014F0);
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8013B2B4 } else { 0x8013B294 };
            }
            0x8013B294 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B29C;
            }
            0x8013B29C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[4] != p.r[6];
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B29C } else { 0x8013B2B4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B2B4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x6;
                p.pc = 0x8013B2E4;
            }
            0x8013B2BC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000630);
                p.r[31] = 0x8013B2CC;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013B2CC => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000644);
                p.r[31] = 0x8013B2E0;
                p.pc = 0x801388A8;
                return;
            }
            0x8013B2E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B2E4;
            }
            0x8013B2E4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013B2F8 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8013B32C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8014510C;
                return;
            }
            0x8013B32C => {
                p.cycles += 14;
                p.r[19] = 0x80170000;
                p.r[19] = p.r[19].wrapping_add(0x00006C3C);
                p.r[18] = 0x80170000;
                p.r[18] = p.r[18].wrapping_add(0x00006E74);
                p.r[20] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001500), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00000664);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), 0u32);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001508), p.r[2]);
                p.pc = 0x8013B364;
            }
            0x8013B364 => {
                p.cycles += 2;
                p.r[31] = 0x8013B36C;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8013B36C => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001500));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8013B3AC } else { 0x8013B384 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b384(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013B384 => {
                p.cycles += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001504));
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B424 } else { 0x8013B3AC };
            }
            0x8013B3AC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005DC);
                p.r[31] = 0x8013B3BC;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013B3BC => {
                p.cycles += 22;
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00001508));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BBC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005EC);
                p.r[31] = 0x8013B414;
                p.pc = 0x801388A8;
                return;
            }
            0x8013B414 => {
                p.cycles += 2;
                p.r[31] = 0x8013B41C;
                p.pc = 0x8013BE4C;
                return;
            }
            0x8013B41C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B428;
            }
            0x8013B424 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B428;
            }
            0x8013B428 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013B550 } else { 0x8013B430 };
                if b_taken { return; }
            }
            0x8013B430 => {
                p.cycles += 2;
                p.r[31] = 0x8013B438;
                p.pc = 0x80145444;
                return;
            }
            0x8013B438 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B4E8 } else { 0x8013B440 };
                if b_taken { return; }
            }
            0x8013B440 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[17] = p.r[2] & 0x3;
                p.pc = 0x8013B458;
            }
            0x8013B458 => {
                p.cycles += 2;
                p.r[31] = 0x8013B460;
                p.pc = 0x8013ADB4;
                return;
            }
            0x8013B460 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                p.pc = if b_taken { 0x8013B4D8 } else { 0x8013B46C };
                if b_taken { return; }
            }
            0x8013B46C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                p.pc = if b_taken { 0x8013B4A0 } else { 0x8013B474 };
            }
            0x8013B474 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B9C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B49C } else { 0x8013B488 };
            }
            0x8013B488 => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[20].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014F0);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013B49C;
                p.pc = j_tgt;
                return;
            }
            0x8013B49C => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0x2;
                p.pc = 0x8013B4A0;
            }
            0x8013B4A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B458 } else { 0x8013B4A8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B4A8 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B98));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B458 } else { 0x8013B4BC };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B4BC => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014E8);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013B4D0;
                p.pc = j_tgt;
                return;
            }
            0x8013B4D0 => {
                p.cycles += 2;
                p.pc = 0x8013B458;
                if p.cycles >= p.next_event { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b4d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013B4D8 => {
                p.cycles += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[17] as u8);
                p.pc = 0x8013B4E8;
            }
            0x8013B4E8 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                p.r[6] = p.r[2] & 0xFF;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[6] == p.r[2];
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x8013B508 } else { 0x8013B500 };
            }
            0x8013B500 => {
                p.cycles += 2;
                let b_taken = p.r[6] != p.r[2];
                p.pc = if b_taken { 0x8013B548 } else { 0x8013B508 };
            }
            0x8013B508 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[18].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x000014E8);
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8013B540 } else { 0x8013B524 };
            }
            0x8013B524 => {
                p.cycles += 1;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B528;
            }
            0x8013B528 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[3] != p.r[7];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B528 } else { 0x8013B540 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B540 => {
                p.cycles += 2;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8013B550;
            }
            0x8013B548 => {
                p.cycles += 2;
                let b_taken = p.r[21] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013B364 } else { 0x8013B550 };
                if b_taken { return; }
            }
            0x8013B550 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013B57C => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8013B5B4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8014510C;
                return;
            }
            0x8013B5B4 => {
                p.cycles += 15;
                p.r[21] = 0x80170000;
                p.r[21] = p.r[21].wrapping_add(0x00006C3C);
                p.r[18] = 0x80170000;
                p.r[18] = p.r[18].wrapping_add(0x00006E74);
                p.r[22] = p.r[18].wrapping_add(0x00000001);
                p.r[19] = p.r[18].wrapping_add(0x00000002);
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001500), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x0000066C);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), 0u32);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001508), p.r[2]);
                p.pc = 0x8013B5F0;
            }
            0x8013B5F0 => {
                p.cycles += 2;
                p.r[31] = 0x8013B5F8;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8013B5F8 => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001500));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8013B638 } else { 0x8013B610 };
            }
            0x8013B610 => {
                p.cycles += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001504));
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B6B0 } else { 0x8013B638 };
            }
            0x8013B638 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005DC);
                p.r[31] = 0x8013B648;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013B648 => {
                p.cycles += 22;
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00001508));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BBC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005EC);
                p.r[31] = 0x8013B6A0;
                p.pc = 0x801388A8;
                return;
            }
            0x8013B6A0 => {
                p.cycles += 2;
                p.r[31] = 0x8013B6A8;
                p.pc = 0x8013BE4C;
                return;
            }
            0x8013B6A8 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B6B4;
            }
            0x8013B6B0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B6B4;
            }
            0x8013B6B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013B81C } else { 0x8013B6BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b6bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013B6BC => {
                p.cycles += 2;
                p.r[31] = 0x8013B6C4;
                p.pc = 0x80145444;
                return;
            }
            0x8013B6C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B774 } else { 0x8013B6CC };
            }
            0x8013B6CC => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[17] = p.r[2] & 0x3;
                p.pc = 0x8013B6E4;
            }
            0x8013B6E4 => {
                p.cycles += 2;
                p.r[31] = 0x8013B6EC;
                p.pc = 0x8013ADB4;
                return;
            }
            0x8013B6EC => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                p.pc = if b_taken { 0x8013B764 } else { 0x8013B6F8 };
            }
            0x8013B6F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                p.pc = if b_taken { 0x8013B72C } else { 0x8013B700 };
            }
            0x8013B700 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B9C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B728 } else { 0x8013B714 };
            }
            0x8013B714 => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[22].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014F0);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013B728;
                p.pc = j_tgt;
                return;
            }
            0x8013B728 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0x2;
                p.pc = 0x8013B72C;
            }
            0x8013B72C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B6E4 } else { 0x8013B734 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B734 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B98));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B6E4 } else { 0x8013B748 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B748 => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014E8);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013B75C;
                p.pc = j_tgt;
                return;
            }
            0x8013B75C => {
                p.cycles += 2;
                p.pc = 0x8013B6E4;
                if p.cycles >= p.next_event { return; }
            }
            0x8013B764 => {
                p.cycles += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[17] as u8);
                p.pc = 0x8013B774;
            }
            0x8013B774 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000000)) as u32;
                                p.r[6] = p.r[2] & 0xFF;
                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x8013B7C4 } else { 0x8013B788 };
            }
            0x8013B788 => {
                p.cycles += 5;
                p.w8(p.r[19].wrapping_add(0x00000000), 0u32 as u8);
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x000014F8);
                let b_taken = p.r[20] == 0u32;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013B80C } else { 0x8013B79C };
                if b_taken { return; }
            }
            0x8013B79C => {
                p.cycles += 2;
                p.r[3] = 0u32 | 0x7;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B7A4;
            }
            0x8013B7A4 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[3] != p.r[7];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B7A4 } else { 0x8013B7BC };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B7BC => {
                p.cycles += 2;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8013B81C;
                return;
            }
            0x8013B7C4 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[19].wrapping_add(0xFFFFFFFF)) as u32;
                                p.r[6] = p.r[2] & 0xFF;
                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x8013B814 } else { 0x8013B7D8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b7d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013B7D8 => {
                p.cycles += 6;
                p.w8(p.r[19].wrapping_add(0xFFFFFFFF), 0u32 as u8);
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x000014F0);
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8013B80C } else { 0x8013B7F0 };
            }
            0x8013B7F0 => {
                p.cycles += 1;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013B7F4;
            }
            0x8013B7F4 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[3] != p.r[7];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B7F4 } else { 0x8013B80C };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B80C => {
                p.cycles += 2;
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8013B81C;
            }
            0x8013B814 => {
                p.cycles += 2;
                let b_taken = p.r[23] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013B5F0 } else { 0x8013B81C };
                if b_taken { return; }
            }
            0x8013B81C => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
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
                p.pc = j_tgt;
                return;
            }
            0x8013B84C => {
                p.cycles += 18;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.pc = if b_taken { 0x8013B8BC } else { 0x8013B894 };
            }
            0x8013B894 => {
                p.cycles += 10;
                p.r[2] = p.r[19] & 0xFF;
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BBC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000678);
                p.r[31] = 0x8013B8BC;
                p.pc = 0x801388A8;
                return;
            }
            0x8013B8BC => {
                p.cycles += 9;
                p.r[2] = p.r[19] & 0xFF;
                p.r[3] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006DDC);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013B924 } else { 0x8013B8E0 };
            }
            0x8013B8E0 => {
                p.cycles += 2;
                let b_taken = p.r[21] != 0u32;
                p.pc = if b_taken { 0x8013B924 } else { 0x8013B8E8 };
            }
            0x8013B8E8 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006BA4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x8013BC84 } else { 0x8013B8FC };
                if b_taken { return; }
            }
            0x8013B8FC => {
                p.cycles += 8;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BBC);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000680);
                p.r[31] = 0x8013B91C;
                p.pc = 0x801388A8;
                return;
            }
            0x8013B91C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = 0x8013BC84;
                return;
            }
            0x8013B924 => {
                p.cycles += 2;
                p.r[31] = 0x8013B92C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013B2F8;
                return;
            }
            0x8013B92C => {
                p.cycles += 4;
                p.r[3] = p.r[19] & 0xFF;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013B968 } else { 0x8013B93C };
            }
            0x8013B93C => {
                p.cycles += 1;
                p.r[3] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8013B940;
            }
            0x8013B940 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BB4);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013B940 } else { 0x8013B968 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B968 => {
                p.cycles += 13;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E74);
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = p.r[19] & 0xFF;
                p.r[4] = p.r[2] << 2;
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006CDC);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[3] = 0x80170000;
                p.r[3] = p.r[3].wrapping_add(0x00006CDC);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013B9A4 } else { 0x8013B99C };
            }
            0x8013B99C => {
                p.cycles += 2;
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006E75), 0u32 as u8);
                p.pc = 0x8013B9A4;
            }
            0x8013B9A4 => {
                p.cycles += 10;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.r[2] = p.r[3].wrapping_add(0x00000100);
                p.r[3] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013B9FC } else { 0x8013B9CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013b9cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013B9CC => {
                p.cycles += 2;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8013B9D4;
            }
            0x8013B9D4 => {
                p.cycles += 10;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E64));
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013B9D4 } else { 0x8013B9FC };
                if p.cycles >= p.next_event { return; }
            }
            0x8013B9FC => {
                p.cycles += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E60));
                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006BB9), p.r[19] as u8);
                p.w8(p.r[2].wrapping_add(0x00000000), p.r[19] as u8);
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013BC84 } else { 0x8013BA18 };
                if b_taken { return; }
            }
            0x8013BA18 => {
                p.cycles += 2;
                p.r[31] = 0x8013BA20;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8013BA20 => {
                p.cycles += 14;
                p.r[2] = p.r[2].wrapping_add(0x000001E0);
                p.r[4] = 0x80170000;
                p.r[4] = p.r[4].wrapping_add(0x00006E74);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001500), p.r[2]);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), 0u32);
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00000690);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001508), p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8013BBFC } else { 0x8013BA58 };
                if b_taken { return; }
            }
            0x8013BA58 => {
                p.cycles += 4;
                p.r[20] = 0x80170000;
                p.r[20] = p.r[20].wrapping_add(0x00006C3C);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.r[22] = p.r[4].wrapping_add(0x00000001);
                p.pc = 0x8013BA68;
            }
            0x8013BA68 => {
                p.cycles += 2;
                p.r[31] = 0x8013BA70;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x8013BA70 => {
                p.cycles += 6;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001500));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8013BAB0 } else { 0x8013BA88 };
            }
            0x8013BA88 => {
                p.cycles += 10;
                p.r[3] = 0x80190000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00001504));
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00001504), p.r[2]);
                p.r[2] = 0x001E0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013BB28 } else { 0x8013BAB0 };
            }
            0x8013BAB0 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005DC);
                p.r[31] = 0x8013BAC0;
                p.pc = 0x8013CF7C;
                return;
            }
            0x8013BAC0 => {
                p.cycles += 22;
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000001)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00001508));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0x80170000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00006BB9)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[1] = 0x80170000;
                p.r[1] = p.r[1].wrapping_add(0x00006BBC);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000005EC);
                p.r[31] = 0x8013BB18;
                p.pc = 0x801388A8;
                return;
            }
            0x8013BB18 => {
                p.cycles += 2;
                p.r[31] = 0x8013BB20;
                p.pc = 0x8013BE4C;
                return;
            }
            0x8013BB20 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013BB2C;
            }
            0x8013BB28 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013BB2C;
            }
            0x8013BB2C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013BC84 } else { 0x8013BB34 };
                if b_taken { return; }
            }
            0x8013BB34 => {
                p.cycles += 2;
                p.r[31] = 0x8013BB3C;
                p.pc = 0x80145444;
                return;
            }
            0x8013BB3C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013BBEC } else { 0x8013BB44 };
                if b_taken { return; }
            }
            0x8013BB44 => {
                p.cycles += 6;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[17] = p.r[2] & 0x3;
                p.pc = 0x8013BB5C;
            }
            0x8013BB5C => {
                p.cycles += 2;
                p.r[31] = 0x8013BB64;
                p.pc = 0x8013ADB4;
                return;
            }
            0x8013BB64 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[16] & 0x4;
                p.pc = if b_taken { 0x8013BBDC } else { 0x8013BB70 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013bb70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013BB70 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0x2;
                p.pc = if b_taken { 0x8013BBA4 } else { 0x8013BB78 };
            }
            0x8013BB78 => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B9C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013BBA0 } else { 0x8013BB8C };
            }
            0x8013BB8C => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[22].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014F0);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013BBA0;
                p.pc = j_tgt;
                return;
            }
            0x8013BBA0 => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0x2;
                p.pc = 0x8013BBA4;
            }
            0x8013BBA4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013BB5C } else { 0x8013BBAC };
                if b_taken { return; }
            }
            0x8013BBAC => {
                p.cycles += 5;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006B98));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013BB5C } else { 0x8013BBC0 };
                if b_taken { return; }
            }
            0x8013BBC0 => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x000014E8);
                let j_tgt = p.r[2];
                p.r[31] = 0x8013BBD4;
                p.pc = j_tgt;
                return;
            }
            0x8013BBD4 => {
                p.cycles += 2;
                p.pc = 0x8013BB5C;
                return;
            }
            0x8013BBDC => {
                p.cycles += 4;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006E5C));
                                p.w8(p.r[2].wrapping_add(0x00000000), p.r[17] as u8);
                p.pc = 0x8013BBEC;
            }
            0x8013BBEC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013BA68 } else { 0x8013BBFC };
                if b_taken { return; }
            }
            0x8013BBFC => {
                p.cycles += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E74);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013BC38 } else { 0x8013BC18 };
            }
            0x8013BC18 => {
                p.cycles += 4;
                p.r[3] = p.r[19] & 0xFF;
                p.r[2] = 0u32 | 0xE;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8013BC38 } else { 0x8013BC28 };
            }
            0x8013BC28 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000000)) as u32;
                                p.r[1] = 0x80170000;
                p.w8(p.r[1].wrapping_add(0x00006BB8), p.r[2] as u8);
                p.pc = 0x8013BC38;
            }
            0x8013BC38 => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x000014E8);
                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x8013BC68 } else { 0x8013BC48 };
            }
            0x8013BC48 => {
                p.cycles += 2;
                p.r[3] = 0u32 | 0x7;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013BC50;
            }
            0x8013BC50 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[6].wrapping_add(0x00000000), p.r[2] as u8);
                let b_taken = p.r[3] != p.r[5];
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8013BC50 } else { 0x8013BC68 };
                if p.cycles >= p.next_event { return; }
            }
            0x8013BC68 => {
                p.cycles += 7;
                p.r[2] = 0x80170000;
                p.r[2] = p.r[2].wrapping_add(0x00006E74);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] ^ 0x5;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8013BC84;
            }
            0x8013BC84 => {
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
            0x8013BCB4 => {
                p.cycles += 34;
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E64));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E68));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E5C));
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E60));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E64));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006E68));
                p.r[2] = 0u32 | 0x20;
                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8013BD3C => {
                p.cycles += 11;
                p.r[2] = 0x80170000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00006EA0));
                p.r[3] = 0x80170000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00006BB0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = if b_taken { 0x8013BE34 } else { 0x8013BD68 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

