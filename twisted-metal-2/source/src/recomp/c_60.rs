// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8012DAB8 {
        if v_pc >= 0x8012CD3C && v_pc <= 0x8012CF2C { f_8012cd3c(p); return; }
        if v_pc >= 0x8012CF34 && v_pc <= 0x8012D0E4 { f_8012cf34(p); return; }
        if v_pc >= 0x8012D12C && v_pc <= 0x8012D318 { f_8012d12c(p); return; }
        if v_pc >= 0x8012D324 && v_pc <= 0x8012D4C0 { f_8012d324(p); return; }
        if v_pc >= 0x8012D4EC && v_pc <= 0x8012D638 { f_8012d4ec(p); return; }
        if v_pc >= 0x8012D64C && v_pc <= 0x8012D794 { f_8012d64c(p); return; }
        if v_pc >= 0x8012D7A0 && v_pc <= 0x8012D92C { f_8012d7a0(p); return; }
        if v_pc >= 0x8012D93C && v_pc <= 0x8012DAAC { f_8012d93c(p); return; }
    } else {
        if v_pc >= 0x8012DAB8 && v_pc <= 0x8012DC48 { f_8012dab8(p); return; }
        if v_pc >= 0x8012DC58 && v_pc <= 0x8012DDF0 { f_8012dc58(p); return; }
        if v_pc >= 0x8012DDF8 && v_pc <= 0x8012DF44 { f_8012ddf8(p); return; }
        if v_pc >= 0x8012DF50 && v_pc <= 0x8012E0D0 { f_8012df50(p); return; }
        if v_pc >= 0x8012E0EC && v_pc <= 0x8012E28C { f_8012e0ec(p); return; }
        if v_pc >= 0x8012E2AC && v_pc <= 0x8012E470 { f_8012e2ac(p); return; }
        if v_pc >= 0x8012E488 && v_pc <= 0x8012E694 { f_8012e488(p); return; }
        if v_pc >= 0x8012E6A4 && v_pc <= 0x8012E7FC { f_8012e6a4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8012cd3c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012CD3C => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012CD48;
                p.r[6] = 0u32 | 0xE;
                p.pc = 0x80137854;
                return;
            }
            0x8012CD48 => {
                p.cycles += 2;
                p.pc = 0x8012CDE4;
            }
            0x8012CD50 => {
                p.cycles += 6;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[19] = p.r8(p.r[28].wrapping_add(0x00000330)) as u32;
                p.r[18] = 0x4EC40000;
                p.r[18] = p.r[18] | 0xEC4F;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[28].wrapping_add(0x00000330), p.r[2] as u8);
                p.pc = 0x8012CD68;
            }
            0x8012CD68 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x8012CD78;
                p.pc = 0x8013790C;
                return;
            }
            0x8012CD78 => {
                p.cycles += 4;
                p.r[3] = p.r[17] & 0xFF;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8012CDE0 } else { 0x8012CD88 };
            }
            0x8012CD88 => {
                p.cycles += 2;
                p.r[31] = 0x8012CD90;
                p.pc = 0x80138888;
                return;
            }
            0x8012CD90 => {
                p.cycles += 12;
                p.op_mult(p.r[2], p.r[18]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[4] = ((p.r[7] as i32) >> 2) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[16] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8012CDC0;
                p.r[4] = p.r[16] & 0xFF;
                p.pc = 0x8012CC10;
                return;
            }
            0x8012CDC0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[17] & 0xFF;
                p.pc = if b_taken { 0x8012CD88 } else { 0x8012CDC8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012CDC8 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x8012CDD8;
                p.r[6] = p.r[16] & 0xFF;
                p.pc = 0x80137854;
                return;
            }
            0x8012CDD8 => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8012CD68;
                if p.cycles >= p.next_event { return; }
            }
            0x8012CDE0 => {
                p.cycles += 1;
                p.w8(p.r[28].wrapping_add(0x00000330), p.r[19] as u8);
                p.pc = 0x8012CDE4;
            }
            0x8012CDE4 => {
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
            0x8012CE04 => {
                p.cycles += 30;
                p.r[2] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[4] & 0xFFFF;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x4EC40000;
                p.r[3] = p.r[3] | 0xEC4F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[6] = p.r[6] & 0xFF;
                p.r[6] = p.r[6] << 9;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[5] = p.r[5] << 4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[4] << 1;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 2) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[3] = p.r[7] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 10;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2] & 0xFFFE;
                p.pc = j_tgt;
                return;
            }
            0x8012CE7C => {
                p.cycles += 6;
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[9] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[4] & 0x1;
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CF8C } else { 0x8012CE94 };
                if b_taken { return; }
            }
            0x8012CE94 => {
                p.cycles += 11;
                p.r[3] = p.r[9] & 0xFFFF;
                p.r[2] = p.r[3] >> 1;
                p.r[2] = p.r[2] & 0x7;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[8].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.r[2] = if p.r[2] < 0x00000007 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] >> 4;
                p.pc = if b_taken { 0x8012CF2C } else { 0x8012CEC0 };
            }
            0x8012CEC0 => {
                p.cycles += 8;
                p.r[2] = p.r[2] & 0xF;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] >> 9;
                p.pc = if b_taken { 0x8012CF2C } else { 0x8012CEE0 };
            }
            0x8012CEE0 => {
                p.cycles += 10;
                p.r[2] = p.r[2] & 0x1;
                p.w8(p.r[7].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r[3] >> 8;
                p.r[2] = p.r[2] & 0x1;
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = p.r8(p.r[7].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012CF1C } else { 0x8012CF08 };
            }
            0x8012CF08 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                                p.r[2] = if p.r[2] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CF8C } else { 0x8012CF1C };
                if b_taken { return; }
            }
            0x8012CF1C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012CF34 } else { 0x8012CF2C };
                if b_taken { return; }
            }
            0x8012CF2C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012CF8C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012cf34(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012CF34 => {
                p.cycles += 22;
                p.r[5] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.op_mult(p.r[5], p.r[2]);
                p.r[5] = p.lo;
                p.r[2] = 0x4EC40000;
                p.r[2] = p.r[2] | 0xEC4F;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.r[9] >> 10;
                p.r[2] = p.r[2] & 0xF;
                p.r[3] = ((p.r[5] as i32) >> 31) as u32;
                p.r[10] = p.hi;
                p.r[4] = ((p.r[10] as i32) >> 2) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] ^ p.r[5];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x8012CF8C;
            }
            0x8012CF8C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CF94 => {
                p.cycles += 6;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[6] & 0xFFFF;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012CFF4 } else { 0x8012CFAC };
            }
            0x8012CFAC => {
                p.cycles += 1;
                p.r[5] = p.r[5] & 0xFFFF;
                p.pc = 0x8012CFB0;
            }
            0x8012CFB0 => {
                p.cycles += 3;
                p.op_divu(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8012CFC0 } else { 0x8012CFBC };
            }
            0x8012CFBC => {
                p.cycles += 1;
                p.on_break(0x8012CFBC);
                return;
            }
            0x8012CFC0 => {
                p.cycles += 13;
                p.r[3] = p.lo;
                p.r[2] = p.hi;
                                                p.op_mult(p.r[2], p.r[7]);
                p.r[10] = p.lo;
                                                p.op_mult(p.r[7], p.r[5]);
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                p.r[7] = p.lo;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[8].wrapping_add(p.r[10]);
                p.pc = if b_taken { 0x8012CFB0 } else { 0x8012CFF4 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012CFF4 => {
                p.cycles += 4;
                p.r[2] = p.r[6] & 0xFFFF;
                p.op_divu(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012D008 } else { 0x8012D004 };
            }
            0x8012D004 => {
                p.cycles += 1;
                p.on_break(0x8012D004);
                return;
            }
            0x8012D008 => {
                p.cycles += 7;
                p.r[3] = p.hi;
                                                p.op_mult(p.r[3], p.r[7]);
                p.r[9] = p.lo;
                let j_tgt = p.r[31];
                p.r[2] = p.r[8].wrapping_add(p.r[9]);
                p.pc = j_tgt;
                return;
            }
            0x8012D024 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012D034;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80150E00;
                return;
            }
            0x8012D034 => {
                p.cycles += 4;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32 | 0xA;
                p.r[31] = 0x8012D044;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D044 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x8;
                p.pc = if b_taken { 0x8012D064 } else { 0x8012D050 };
            }
            0x8012D050 => {
                p.cycles += 2;
                p.r[31] = 0x8012D058;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D058 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012D06C } else { 0x8012D064 };
            }
            0x8012D064 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012D06C;
            }
            0x8012D06C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012D080 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[5] = p.r[5] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012D09C;
                p.r[6] = p.r[6] & 0xFFFF;
                p.pc = 0x80123E98;
                return;
            }
            0x8012D09C => {
                p.cycles += 18;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x5;
                p.r[9] = 0u32 | 0x4;
                p.r[6] = p.r[16].wrapping_add(0x0000000A);
                p.r[3] = p.r[16].wrapping_add(0x00000078);
                p.r[5] = 0u32 | 0x108;
                p.r[4] = p.r[16].wrapping_add(0x00000014);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x000002EC);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000034), p.r[2] as u8);
                p.r[2] = 0u32 | 0x6;
                p.w8(p.r[16].wrapping_add(0x00000048), p.r[2] as u8);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[16].wrapping_add(0x00000049), p.r[2] as u8);
                p.pc = 0x8012D0E4;
            }
            0x8012D0E4 => {
                p.cycles += 18;
                p.r[2] = p.r[16].wrapping_add(p.r[5]);
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x00000090), p.r[9] as u8);
                p.w16(p.r[3].wrapping_add(0x000000A0), 0u32 as u16);
                p.w8(p.r[3].wrapping_add(0x000000A2), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x000000A3), 0u32 as u8);
                p.w32(p.r[3].wrapping_add(0x000000A4), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000094), p.r[8]);
                p.r[8] = p.r[8].wrapping_add(0x000000B8);
                p.w32(p.r[3].wrapping_add(0x00000098), 0u32);
                p.w32(p.r[3].wrapping_add(0x0000009C), 0u32);
                p.w16(p.r[6].wrapping_add(0x00000120), 0u32 as u16);
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFE);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFE8);
                p.r[7] = p.r[7].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[7] as i32) >= 0;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFC);
                p.pc = if b_taken { 0x8012D0E4 } else { 0x8012D12C };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d12c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012D12C => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012D144 => {
                p.cycles += 16;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[2] = 0xAAAA0000;
                p.r[2] = p.r[2] | 0xAAAB;
                p.op_multu(p.r[5], p.r[2]);
                p.r[7] = p.hi;
                p.r[3] = p.r[7] >> 2;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[5] = p.r[5] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.w16(p.r[5].wrapping_add(0x00000120), p.r[6] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012D184 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012D364 } else { 0x8012D1A8 };
                if b_taken { return; }
            }
            0x8012D1A8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012D1E8 } else { 0x8012D1B8 };
            }
            0x8012D1B8 => {
                p.cycles += 2;
                p.r[31] = 0x8012D1C0;
                p.pc = 0x8014952C;
                return;
            }
            0x8012D1C0 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x8012D1D0;
                p.pc = 0x80153E3C;
                return;
            }
            0x8012D1D0 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012D1E8;
                p.r[5] = p.r[16].wrapping_add(0x00000034);
                p.pc = 0x801495A8;
                return;
            }
            0x8012D1E8 => {
                p.cycles += 5;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = 0u32 | 0x5;
                p.r[7] = 0u32 | 0x1;
                p.r[4] = p.r[16].wrapping_add(0x0000000A);
                p.r[3] = p.r[16].wrapping_add(0x00000078);
                p.pc = 0x8012D1FC;
            }
            0x8012D1FC => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000120)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFE);
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[3].wrapping_add(0x000000A4), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x000000A2), p.r[7] as u8);
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE8);
                p.pc = if b_taken { 0x8012D1FC } else { 0x8012D228 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012D228 => {
                p.cycles += 29;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x8012D29C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x8012D29C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012D2BC } else { 0x8012D2AC };
            }
            0x8012D2AC => {
                p.cycles += 2;
                p.r[31] = 0x8012D2B4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80155E80;
                return;
            }
            0x8012D2B4 => {
                p.cycles += 2;
                p.pc = 0x8012D358;
                return;
            }
            0x8012D2BC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012D2E8 } else { 0x8012D2D4 };
            }
            0x8012D2D4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8012D2E8;
            }
            0x8012D2E8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8012D340 } else { 0x8012D2F8 };
                if b_taken { return; }
            }
            0x8012D2F8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x8012D304;
                p.pc = 0x80138858;
                return;
            }
            0x8012D304 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x8;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012D318 } else { 0x8012D314 };
            }
            0x8012D314 => {
                p.cycles += 1;
                p.on_break(0x8012D314);
                return;
            }
            0x8012D318 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8012D330 } else { 0x8012D324 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d324(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012D324 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x8012D330 } else { 0x8012D32C };
            }
            0x8012D32C => {
                p.cycles += 1;
                p.on_break(0x8012D32C);
                return;
            }
            0x8012D330 => {
                p.cycles += 4;
                p.r[5] = p.lo;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012D350;
            }
            0x8012D340 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[5] = p.r[5] << 3;
                p.pc = 0x8012D350;
            }
            0x8012D350 => {
                p.cycles += 2;
                p.r[31] = 0x8012D358;
                p.pc = 0x801566F8;
                return;
            }
            0x8012D358 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012D364;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80151378;
                return;
            }
            0x8012D364 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012D37C => {
                p.cycles += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x000003AC);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x0000037C);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x000002DC);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[3]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r[16].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8012D3D8;
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.pc = 0x80123DDC;
                return;
            }
            0x8012D3D8 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012D3F0 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.r[31] = 0x8012D420;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80123DDC;
                return;
            }
            0x8012D420 => {
                p.cycles += 14;
                p.r[8] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = 0u32 | 0x5;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[31] = 0x8012D458;
                p.r[5] = p.r[8].wrapping_add(p.r[5]);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012D458 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012D46C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E8C;
                return;
            }
            0x8012D46C => {
                p.cycles += 2;
                p.r[31] = 0x8012D474;
                p.pc = 0x80150E00;
                return;
            }
            0x8012D474 => {
                p.cycles += 2;
                p.r[31] = 0x8012D47C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CD8;
                return;
            }
            0x8012D47C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012D820 } else { 0x8012D488 };
                if b_taken { return; }
            }
            0x8012D488 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000332)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8012D824 } else { 0x8012D498 };
                if b_taken { return; }
            }
            0x8012D498 => {
                p.cycles += 2;
                p.r[31] = 0x8012D4A0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D4A0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8012D504 } else { 0x8012D4AC };
                if b_taken { return; }
            }
            0x8012D4AC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012D56C } else { 0x8012D4C0 };
                if b_taken { return; }
            }
            0x8012D4C0 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D4EC;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d4ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012D4EC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8012D7B4;
                return;
            }
            0x8012D504 => {
                p.cycles += 2;
                p.r[31] = 0x8012D50C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D50C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012D574 } else { 0x8012D518 };
            }
            0x8012D518 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012D56C } else { 0x8012D528 };
            }
            0x8012D528 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D554;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012D554 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8012D7B4;
                return;
            }
            0x8012D56C => {
                p.cycles += 2;
                p.r[19] = 0u32 | 0x1;
                p.pc = 0x8012D7B0;
                return;
            }
            0x8012D574 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012D580;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D580 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012D5A0 } else { 0x8012D58C };
            }
            0x8012D58C => {
                p.cycles += 2;
                p.r[31] = 0x8012D594;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D594 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012D5A4 } else { 0x8012D5A0 };
            }
            0x8012D5A0 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x8012D5A4;
            }
            0x8012D5A4 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[4] = 0u32 | 0xD;
                p.pc = if b_taken { 0x8012D5F4 } else { 0x8012D5AC };
            }
            0x8012D5AC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D5D8;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012D5D8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0u32 | 0x1;
                p.r[31] = 0x8012D5EC;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012D144;
                return;
            }
            0x8012D5EC => {
                p.cycles += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8012D7B4;
                return;
            }
            0x8012D5F4 => {
                p.cycles += 3;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012D600;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D600 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xB;
                p.pc = if b_taken { 0x8012D654 } else { 0x8012D60C };
                if b_taken { return; }
            }
            0x8012D60C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D638;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012D638 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0u32 | 0x1;
                p.r[31] = 0x8012D64C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012D144;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d64c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012D64C => {
                p.cycles += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8012D7B4;
                return;
            }
            0x8012D654 => {
                p.cycles += 2;
                p.r[31] = 0x8012D65C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D65C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xA;
                p.pc = if b_taken { 0x8012D6B0 } else { 0x8012D668 };
            }
            0x8012D668 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D694;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012D694 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0u32 | 0x1;
                p.r[31] = 0x8012D6A8;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x8012D144;
                return;
            }
            0x8012D6A8 => {
                p.cycles += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8012D7B4;
                return;
            }
            0x8012D6B0 => {
                p.cycles += 2;
                p.r[31] = 0x8012D6B8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D6B8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0xC;
                p.pc = if b_taken { 0x8012D70C } else { 0x8012D6C4 };
            }
            0x8012D6C4 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D6F0;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012D6F0 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0u32 | 0x1;
                p.r[31] = 0x8012D704;
                p.r[6] = 0u32 | 0x3;
                p.pc = 0x8012D144;
                return;
            }
            0x8012D704 => {
                p.cycles += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8012D7B4;
                return;
            }
            0x8012D70C => {
                p.cycles += 2;
                p.r[31] = 0x8012D714;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D714 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x8;
                p.pc = if b_taken { 0x8012D768 } else { 0x8012D720 };
            }
            0x8012D720 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012D74C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012D74C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                p.r[18] = 0u32 | 0x1;
                p.r[31] = 0x8012D760;
                p.r[6] = 0u32 | 0x4;
                p.pc = 0x8012D144;
                return;
            }
            0x8012D760 => {
                p.cycles += 2;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8012D7B4;
                return;
            }
            0x8012D768 => {
                p.cycles += 2;
                p.r[31] = 0x8012D770;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012D770 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = if b_taken { 0x8012D7B4 } else { 0x8012D77C };
                if b_taken { return; }
            }
            0x8012D77C => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0u32 | 0x2;
                p.r[2] = 0u32 | 0x5;
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[31] = 0x8012D794;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x8012D794 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x8012D7A0;
                p.pc = 0x80137E5C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d7a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012D7A0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0u32 | 0x3;
                p.r[31] = 0x8012D7B0;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x8012D7B0 => {
                p.cycles += 1;
                p.r[2] = p.r[19] & 0xFFFF;
                p.pc = 0x8012D7B4;
            }
            0x8012D7B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFFFF;
                p.pc = if b_taken { 0x8012D7F0 } else { 0x8012D7BC };
            }
            0x8012D7BC => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = 0u32 | 0x5;
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[31] = 0x8012D7D0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E8C;
                return;
            }
            0x8012D7D0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0u32 | 0x2;
                p.r[31] = 0x8012D7E0;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x8012D7E0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x8012D7EC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122630;
                return;
            }
            0x8012D7EC => {
                p.cycles += 1;
                p.r[2] = p.r[18] & 0xFFFF;
                p.pc = 0x8012D7F0;
            }
            0x8012D7F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012D814 } else { 0x8012D7F8 };
            }
            0x8012D7F8 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000334)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8012D80C } else { 0x8012D808 };
            }
            0x8012D808 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x8012D80C;
            }
            0x8012D80C => {
                p.cycles += 2;
                p.w16(p.r[28].wrapping_add(0x00000334), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8012D814;
            }
            0x8012D814 => {
                p.cycles += 3;
                p.w16(p.r[28].wrapping_add(0x00000332), p.r[2] as u16);
                p.pc = 0x8012D824;
            }
            0x8012D820 => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x00000332), 0u32 as u16);
                p.pc = 0x8012D824;
            }
            0x8012D824 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012D844 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[5] = p.r[5] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012D860;
                p.r[6] = p.r[6] & 0xFFFF;
                p.pc = 0x80123E98;
                return;
            }
            0x8012D860 => {
                p.cycles += 17;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[8] = 0u32 | 0x4;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x90;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x000002CC);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000034), p.r[2] as u8);
                p.r[2] = 0u32 | 0x10;
                p.w8(p.r[16].wrapping_add(0x00000048), p.r[2] as u8);
                p.r[2] = 0u32 | 0x4;
                p.w8(p.r[16].wrapping_add(0x00000049), p.r[2] as u8);
                p.pc = 0x8012D8A4;
            }
            0x8012D8A4 => {
                p.cycles += 17;
                p.r[2] = p.r[16].wrapping_add(p.r[5]);
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x00000090), p.r[8] as u8);
                p.w16(p.r[3].wrapping_add(0x000000A0), 0u32 as u16);
                p.w8(p.r[3].wrapping_add(0x000000A2), 0u32 as u8);
                p.w8(p.r[3].wrapping_add(0x000000A3), 0u32 as u8);
                p.w32(p.r[3].wrapping_add(0x000000A4), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000094), p.r[7]);
                p.r[7] = p.r[7].wrapping_add(0x00000040);
                p.w32(p.r[3].wrapping_add(0x00000098), 0u32);
                p.w32(p.r[3].wrapping_add(0x0000009C), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.r[5] = p.r[5].wrapping_add(0x00000018);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8012D8A4 } else { 0x8012D8E8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012D8E8 => {
                p.cycles += 8;
                p.r[2] = 0u32 | 0x8;
                p.w8(p.r[16].wrapping_add(0x00000210), p.r[2] as u8);
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012D908 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012DAF8 } else { 0x8012D92C };
                if b_taken { return; }
            }
            0x8012D92C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012D970 } else { 0x8012D93C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012d93c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012D93C => {
                p.cycles += 2;
                p.r[31] = 0x8012D944;
                p.pc = 0x8014952C;
                return;
            }
            0x8012D944 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x8012D954;
                p.pc = 0x80153E3C;
                return;
            }
            0x8012D954 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012D96C;
                p.r[5] = p.r[16].wrapping_add(0x00000034);
                p.pc = 0x801495A8;
                return;
            }
            0x8012D96C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012D970;
            }
            0x8012D970 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012D978;
            }
            0x8012D978 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000210)) as u32;
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012D9A4 } else { 0x8012D98C };
            }
            0x8012D98C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000A4), p.r[2]);
                p.w8(p.r[3].wrapping_add(0x000000A2), p.r[5] as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = 0x8012D9B0;
            }
            0x8012D9A4 => {
                p.cycles += 3;
                p.w32(p.r[3].wrapping_add(0x000000A4), 0u32);
                p.w8(p.r[3].wrapping_add(0x000000A2), 0u32 as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = 0x8012D9B0;
            }
            0x8012D9B0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8012D978 } else { 0x8012D9BC };
                if p.cycles >= p.next_event { return; }
            }
            0x8012D9BC => {
                p.cycles += 29;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x8012DA30;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x8012DA30 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012DA50 } else { 0x8012DA40 };
            }
            0x8012DA40 => {
                p.cycles += 2;
                p.r[31] = 0x8012DA48;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80155E80;
                return;
            }
            0x8012DA48 => {
                p.cycles += 2;
                p.pc = 0x8012DAEC;
                return;
            }
            0x8012DA50 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012DA7C } else { 0x8012DA68 };
            }
            0x8012DA68 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8012DA7C;
            }
            0x8012DA7C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8012DAD4 } else { 0x8012DA8C };
                if b_taken { return; }
            }
            0x8012DA8C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x8012DA98;
                p.pc = 0x80138858;
                return;
            }
            0x8012DA98 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x8;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012DAAC } else { 0x8012DAA8 };
            }
            0x8012DAA8 => {
                p.cycles += 1;
                p.on_break(0x8012DAA8);
                return;
            }
            0x8012DAAC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8012DAC4 } else { 0x8012DAB8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012dab8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012DAB8 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x8012DAC4 } else { 0x8012DAC0 };
            }
            0x8012DAC0 => {
                p.cycles += 1;
                p.on_break(0x8012DAC0);
                return;
            }
            0x8012DAC4 => {
                p.cycles += 4;
                p.r[5] = p.lo;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012DAE4;
            }
            0x8012DAD4 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[5] = p.r[5] << 3;
                p.pc = 0x8012DAE4;
            }
            0x8012DAE4 => {
                p.cycles += 2;
                p.r[31] = 0x8012DAEC;
                p.pc = 0x801566F8;
                return;
            }
            0x8012DAEC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012DAF8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80151378;
                return;
            }
            0x8012DAF8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DB10 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8012DB30;
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80123828;
                return;
            }
            0x8012DB30 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[17].wrapping_add(0u32);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x0000029C);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x8012DB44;
            }
            0x8012DB44 => {
                p.cycles += 7;
                p.w32(p.r[3].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                p.w8(p.r[3].wrapping_add(0x0000001C), 0u32 as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x8012DB44 } else { 0x8012DB60 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012DB60 => {
                p.cycles += 13;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000030), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3C;
                p.w32(p.r[17].wrapping_add(0x00000038), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[2].wrapping_add(0x00000034), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DB94 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0u32 | 0x18;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8012DBC0;
            }
            0x8012DBC0 => {
                p.cycles += 9;
                p.r[16] = p.r[17].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[20];
                p.pc = if b_taken { 0x8012DC0C } else { 0x8012DBE4 };
            }
            0x8012DBE4 => {
                p.cycles += 10;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                p.pc = 0x8012DC10;
            }
            0x8012DC0C => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.pc = 0x8012DC10;
            }
            0x8012DC10 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012DC48 } else { 0x8012DC24 };
            }
            0x8012DC24 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[31] = 0x8012DC30;
                p.pc = 0x80137E5C;
                return;
            }
            0x8012DC30 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[18].wrapping_add(0x00000011);
                p.r[31] = 0x8012DC40;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x8012DC40 => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x00000030), p.r[18] as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                p.pc = 0x8012DC48;
            }
            0x8012DC48 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x8012DBC0 } else { 0x8012DC58 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012dc58(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012DC58 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012DC80 } else { 0x8012DC68 };
            }
            0x8012DC68 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012DC6C;
            }
            0x8012DC6C => {
                p.cycles += 5;
                p.w8(p.r[4].wrapping_add(0x0000001C), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x8012DC6C } else { 0x8012DC80 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012DC80 => {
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
            0x8012DCA4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012DCB8;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80123430;
                return;
            }
            0x8012DCB8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8012DCDC } else { 0x8012DCC8 };
            }
            0x8012DCC8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x8012DCDC;
            }
            0x8012DCDC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x8012DCF8 } else { 0x8012DCEC };
            }
            0x8012DCEC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x8012DCF8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012DB94;
                return;
            }
            0x8012DCF8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DD0C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x8012DD28;
                p.pc = 0x8012AEC4;
                return;
            }
            0x8012DD28 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DD38 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFD9C);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DD48 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0x00000001);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x8012DD64;
                p.pc = 0x8012ACB8;
                return;
            }
            0x8012DD64 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DD74 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF60);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFDB0);
                p.r[6] = 0u32 | 0x53;
                p.r[7] = 0u32 | 0x1;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFD024);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[16]);
                p.r[31] = 0x8012DDAC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8012B898;
                return;
            }
            0x8012DDAC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFDC8);
                p.r[31] = 0x8012DDBC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C64;
                return;
            }
            0x8012DDBC => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80040000;
                p.r[5] = p.r[5] | 0x8270;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012DDD4;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x8012DDD4 => {
                p.cycles += 7;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[17] = 0u32 | 0xF0;
                p.r[31] = 0x8012DDF0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80143E64;
                return;
            }
            0x8012DDF0 => {
                p.cycles += 2;
                p.r[31] = 0x8012DDF8;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80141BA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ddf8(p: &mut Psx) {
    match p.pc {
            0x8012DDF8 => {
                p.cycles += 7;
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[31] = 0x8012DE14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80143DA4;
                return;
            }
            0x8012DE14 => {
                p.cycles += 2;
                p.r[31] = 0x8012DE1C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80141AA4;
                return;
            }
            0x8012DE1C => {
                p.cycles += 8;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFDF84);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[29] = p.r[29].wrapping_add(0x000000A0);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DE3C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012DE58;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012DE7C;
                return;
            }
            0x8012DE58 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012DE64;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012DD74;
                return;
            }
            0x8012DE64 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DE7C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.r[31] = 0x8012DE9C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137954;
                return;
            }
            0x8012DE9C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012DEA8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137948;
                return;
            }
            0x8012DEA8 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000338));
                p.r[31] = 0x8012DEB4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137814;
                return;
            }
            0x8012DEB4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012DEC0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137930;
                return;
            }
            0x8012DEC0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012DECC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137900;
                return;
            }
            0x8012DECC => {
                p.cycles += 2;
                p.r[31] = 0x8012DED4;
                p.pc = 0x80138888;
                return;
            }
            0x8012DED4 => {
                p.cycles += 15;
                p.r[3] = 0x4EC40000;
                p.r[3] = p.r[3] | 0xEC4F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[3] = ((p.r[7] as i32) >> 2) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[6] = p.r[3] << 1;
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[6] = p.r[6] << 2;
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[31] = 0x8012DF10;
                p.r[6] = p.r[2].wrapping_sub(p.r[6]);
                p.pc = 0x801378A4;
                return;
            }
            0x8012DF10 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012DF1C;
                p.r[5] = 0u32 | 0x4;
                p.pc = 0x80137918;
                return;
            }
            0x8012DF1C => {
                p.cycles += 2;
                p.r[31] = 0x8012DF24;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137864;
                return;
            }
            0x8012DF24 => {
                p.cycles += 2;
                p.r[31] = 0x8012DF2C;
                p.pc = 0x8012CD08;
                return;
            }
            0x8012DF2C => {
                p.cycles += 2;
                p.r[31] = 0x8012DF34;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8012DF34 => {
                p.cycles += 2;
                p.r[31] = 0x8012DF3C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x8012DF3C => {
                p.cycles += 2;
                p.r[31] = 0x8012DF44;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012BE5C;
                return;
            }
            0x8012DF44 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012DF50;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80137954;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012df50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012DF50 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000338));
                                p.r[2] = if (p.r[3] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8012DF68 } else { 0x8012DF64 };
            }
            0x8012DF64 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8012DF68;
            }
            0x8012DF68 => {
                p.cycles += 7;
                p.w32(p.r[28].wrapping_add(0x00000338), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012DF84 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFC80);
                p.r[4] = 0u32 | 0x1B;
                p.w32(p.r[29].wrapping_add(0x0000037C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000378), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000374), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000370), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000036C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000368), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000364), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000360), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000035C), p.r[17]);
                p.r[31] = 0x8012DFB8;
                p.w32(p.r[29].wrapping_add(0x00000358), p.r[16]);
                p.pc = 0x800D3464;
                return;
            }
            0x8012DFB8 => {
                p.cycles += 2;
                p.r[31] = 0x8012DFC0;
                p.r[16] = 0u32 | 0xF;
                p.pc = 0x800D34C0;
                return;
            }
            0x8012DFC0 => {
                p.cycles += 2;
                p.r[31] = 0x8012DFC8;
                p.pc = 0x800D34E8;
                return;
            }
            0x8012DFC8 => {
                p.cycles += 10;
                p.r[30] = 0x80160000;
                p.r[30] = p.r[30].wrapping_add(0x0000303C);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0x80130000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDF84);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.r[31] = 0x8012DFF0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x8012DFF0 => {
                p.cycles += 8;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFB50);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8012E010;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            0x8012E010 => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFDC8);
                p.r[6] = 0x80040000;
                p.r[31] = 0x8012E028;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            0x8012E028 => {
                p.cycles += 7;
                p.r[17] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2329;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFE908);
                p.r[31] = 0x8012E044;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x8012E044 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFA60);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E058;
                p.r[7] = 0u32.wrapping_add(0xFFFFFD58);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012E058 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012E064;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012E064 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012E070;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012E070 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012E07C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012E07C => {
                p.cycles += 7;
                p.r[18] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232A;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF5F8);
                p.r[31] = 0x8012E098;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x8012E098 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E0AC;
                p.r[7] = 0u32.wrapping_add(0xFFFFFB00);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012E0AC => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8012E0B8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012E0B8 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8012E0C4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012E0C4 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8012E0D0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012E0D0 => {
                p.cycles += 7;
                p.r[19] = p.r[29].wrapping_add(0x000000C0);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232B;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x00003C08);
                p.r[31] = 0x8012E0EC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012e0ec(p: &mut Psx) {
    match p.pc {
            0x8012E0EC => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x5A0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E100;
                p.r[7] = 0u32.wrapping_add(0xFFFFFD58);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012E100 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8012E10C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012E10C => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8012E118;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012E118 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8012E124;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012E124 => {
                p.cycles += 5;
                p.r[20] = p.r[29].wrapping_add(0x000000F8);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232C;
                p.r[31] = 0x8012E138;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x8012E138 => {
                p.cycles += 5;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x38;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E14C;
                p.r[7] = 0u32.wrapping_add(0xFFFFFF48);
                p.pc = 0x80123E1C;
                return;
            }
            0x8012E14C => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8012E158;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x8012E158 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8012E164;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8012E164 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8012E170;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8012E170 => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x00000130);
                p.w32(p.r[29].wrapping_add(0x000002F8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000002F8));
                p.r[31] = 0x8012E184;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B8C;
                return;
            }
            0x8012E184 => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x00000140);
                p.w32(p.r[29].wrapping_add(0x00000300), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000300));
                p.r[31] = 0x8012E198;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B34;
                return;
            }
            0x8012E198 => {
                p.cycles += 7;
                p.r[9] = p.r[29].wrapping_add(0x00000150);
                p.w32(p.r[29].wrapping_add(0x00000308), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000308));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E1B4;
                p.r[7] = 0u32 | 0x7D0;
                p.pc = 0x80123828;
                return;
            }
            0x8012E1B4 => {
                p.cycles += 5;
                p.r[23] = p.r[29].wrapping_add(0x00000168);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012E1C8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123870;
                return;
            }
            0x8012E1C8 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000180);
                p.w32(p.r[29].wrapping_add(0x00000310), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000310));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012E1E0;
                p.r[6] = 0u32 | 0x3;
                p.pc = 0x80123870;
                return;
            }
            0x8012E1E0 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000198);
                p.w32(p.r[29].wrapping_add(0x00000318), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000318));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8012E204;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8012E204 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000001B8);
                p.w32(p.r[29].wrapping_add(0x00000320), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000320));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x28;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8012E22C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8012E22C => {
                p.cycles += 8;
                p.r[22] = p.r[29].wrapping_add(0x000001D8);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8012E24C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8012E24C => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000001F8);
                p.w32(p.r[29].wrapping_add(0x00000328), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000328));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012E26C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012E26C => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000218);
                p.w32(p.r[29].wrapping_add(0x00000330), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000330));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8012E28C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012E28C => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000238);
                p.w32(p.r[29].wrapping_add(0x00000338), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000338));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012E2AC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012e2ac(p: &mut Psx) {
    match p.pc {
            0x8012E2AC => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000258);
                p.w32(p.r[29].wrapping_add(0x00000340), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000340));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8012E2CC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012E2CC => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000278);
                p.w32(p.r[29].wrapping_add(0x00000348), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000348));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012E2EC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012E2EC => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000298);
                p.w32(p.r[29].wrapping_add(0x00000350), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000350));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8012E30C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8012E30C => {
                p.cycles += 8;
                p.r[21] = p.r[29].wrapping_add(0x000002B8);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E32C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x8012E32C => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x000002D8);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E34C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x8012E34C => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012E358;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50;
                return;
            }
            0x8012E358 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012E364;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8012E364 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012E370;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8012E370 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012E37C;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8012E37C => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012E388;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x8012E388 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E3A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E3A0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000300));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E3BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E3BC => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E3D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E3D4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000002F8));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E3F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E3F0 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E408;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E408 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000308));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012E424;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E424 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E43C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E43C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E454;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E454 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000308));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8012E470;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E470 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E488;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012e488(p: &mut Psx) {
    match p.pc {
            0x8012E488 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000318));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E4A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E4A4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000320));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E4C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E4C0 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E4D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E4D8 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E4F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E4F0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000328));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E50C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E50C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000308));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012E528;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E528 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000330));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E544;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E544 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000348));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E560;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E560 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000330));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E57C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E57C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000338));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E598;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E598 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000340));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E5B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E5B4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000328));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E5D0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E5D0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000340));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E5EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E5EC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000348));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E608;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E608 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000350));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E624;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E624 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000338));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E640;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E640 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000350));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E65C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E65C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000328));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E678;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E678 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000308));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000310));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8012E694;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8012E694 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFDDC);
                p.r[31] = 0x8012E6A4;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8012e6a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012E6A4 => {
                p.cycles += 2;
                p.r[31] = 0x8012E6AC;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80121FE8;
                return;
            }
            0x8012E6AC => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000BCC));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0u32 | 0xB;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012E6DC;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012E6DC => {
                p.cycles += 2;
                p.r[31] = 0x8012E6E4;
                p.pc = 0x800D362C;
                return;
            }
            0x8012E6E4 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012E700 } else { 0x8012E6FC };
            }
            0x8012E6FC => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8012E700;
            }
            0x8012E700 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012E724 } else { 0x8012E720 };
            }
            0x8012E720 => {
                p.cycles += 1;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8012E724;
            }
            0x8012E724 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8012E740;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x8012E740 => {
                p.cycles += 2;
                p.r[31] = 0x8012E748;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            0x8012E748 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8012E754;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137F1C;
                return;
            }
            0x8012E754 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012E790 } else { 0x8012E760 };
            }
            0x8012E760 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E0C));
                p.r[31] = 0x8012E770;
                p.pc = 0x800D3A44;
                return;
            }
            0x8012E770 => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000BCC));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0xB;
                p.pc = 0x8012E870;
                return;
            }
            0x8012E790 => {
                p.cycles += 4;
                p.r[16] = 0x80180000;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000E18));
                p.r[31] = 0x8012E7A0;
                p.pc = 0x800D362C;
                return;
            }
            0x8012E7A0 => {
                p.cycles += 6;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012E7BC } else { 0x8012E7B8 };
            }
            0x8012E7B8 => {
                p.cycles += 1;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8012E7BC;
            }
            0x8012E7BC => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[4]);
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012E7E0 } else { 0x8012E7DC };
            }
            0x8012E7DC => {
                p.cycles += 1;
                p.r[8] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8012E7E0;
            }
            0x8012E7E0 => {
                p.cycles += 7;
                p.r[4] = 0u32 | 0x1B;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[8]);
                p.r[31] = 0x8012E7FC;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8012E7FC => {
                p.cycles += 2;
                p.r[31] = 0x8012E804;
                p.pc = 0x800D34C0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

