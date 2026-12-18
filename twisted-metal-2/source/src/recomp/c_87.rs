// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8015E04C {
        if v_pc >= 0x8015D6AC && v_pc <= 0x8015D7EC { f_8015d6ac(p); return; }
        if v_pc >= 0x8015D7F0 && v_pc <= 0x8015D8B0 { f_8015d7f0(p); return; }
        if v_pc >= 0x8015D8B8 && v_pc <= 0x8015D95C { f_8015d8b8(p); return; }
        if v_pc >= 0x8015D964 && v_pc <= 0x8015DA50 { f_8015d964(p); return; }
        if v_pc >= 0x8015DA54 && v_pc <= 0x8015DC28 { f_8015da54(p); return; }
        if v_pc >= 0x8015DC84 && v_pc <= 0x8015DD94 { f_8015dc84(p); return; }
        if v_pc >= 0x8015DD9C && v_pc <= 0x8015DECC { f_8015dd9c(p); return; }
        if v_pc >= 0x8015DF0C && v_pc <= 0x8015E048 { f_8015df0c(p); return; }
    } else {
        if v_pc >= 0x8015E04C && v_pc <= 0x8015E204 { f_8015e04c(p); return; }
        if v_pc >= 0x8015E20C && v_pc <= 0x8015E3BC { f_8015e20c(p); return; }
        if v_pc >= 0x8015E3C8 && v_pc <= 0x8015E540 { f_8015e3c8(p); return; }
        if v_pc >= 0x8015E548 && v_pc <= 0x8015E664 { f_8015e548(p); return; }
        if v_pc >= 0x8015E67C && v_pc <= 0x8015E7DC { f_8015e67c(p); return; }
        if v_pc >= 0x8015E7E8 && v_pc <= 0x8015E95C { f_8015e7e8(p); return; }
        if v_pc >= 0x8015E964 && v_pc <= 0x8015EAC4 { f_8015e964(p); return; }
        if v_pc >= 0x8015EACC && v_pc <= 0x8015EC44 { f_8015eacc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8015d6ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015D6AC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015D6D4 } else { 0x8015D6B4 };
            }
            0x8015D6B4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE13C), 0u32);
                p.r[3] = p.r[3] & 0xFF7F;
                p.pc = 0x8015D6F0;
            }
            0x8015D6D4 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[3] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE13C), p.r[16]);
                p.r[3] = p.r[3] | 0x80;
                p.pc = 0x8015D6F0;
            }
            0x8015D6F0 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x000001AA), p.r[3] as u16);
                p.pc = 0x8015D6F4;
            }
            0x8015D6F4 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE13C));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D710 => {
                p.cycles += 6;
                p.r[8] = 0x80000000;
                p.r[7] = 0x40000000;
                p.r[6] = 0x0FFF0000;
                p.r[6] = p.r[6] | 0xFFFF;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE5A0));
                p.pc = 0x8015D728;
            }
            0x8015D728 => {
                p.cycles += 6;
                                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & p.r[7];
                p.pc = if b_taken { 0x8015D76C } else { 0x8015D740 };
            }
            0x8015D740 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3] & p.r[6];
                p.pc = if b_taken { 0x8015D774 } else { 0x8015D748 };
            }
            0x8015D748 => {
                p.cycles += 3;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015D778 } else { 0x8015D754 };
            }
            0x8015D754 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if p.r[4] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015D778 } else { 0x8015D76C };
            }
            0x8015D76C => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000008);
                p.pc = 0x8015D728;
                if p.cycles >= p.next_event { return; }
            }
            0x8015D774 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D778;
            }
            0x8015D778 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D780 => {
                p.cycles += 9;
                p.r[8] = 0x80000000;
                p.r[7] = 0x40000000;
                p.r[6] = 0x0FFF0000;
                p.r[6] = p.r[6] | 0xFFFF;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE100));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFE5A0));
                p.r[4] = p.r[4] << (p.r[2] & 31);
                p.pc = 0x8015D7A4;
            }
            0x8015D7A4 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] & p.r[8];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & p.r[7];
                p.pc = if b_taken { 0x8015D7E4 } else { 0x8015D7B8 };
            }
            0x8015D7B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3] & p.r[6];
                p.pc = if b_taken { 0x8015D7EC } else { 0x8015D7C0 };
            }
            0x8015D7C0 => {
                p.cycles += 3;
                p.r[2] = if p.r[3] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015D7F0 } else { 0x8015D7CC };
                if b_taken { return; }
            }
            0x8015D7CC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if p.r[4] < p.r[2] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015D7F0 } else { 0x8015D7E4 };
                if b_taken { return; }
            }
            0x8015D7E4 => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(0x00000008);
                p.pc = 0x8015D7A4;
                if p.cycles >= p.next_event { return; }
            }
            0x8015D7EC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D7F0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d7f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015D7F0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015D7F8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[7] = p.r16(p.r[2].wrapping_add(0x00000180)) as u32;
                p.r[8] = p.r16(p.r[2].wrapping_add(0x00000182)) as u32;
                p.r[2] = p.r[7] & 0x8000;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[7] & 0xF000;
                p.pc = if b_taken { 0x8015D820 } else { 0x8015D818 };
            }
            0x8015D818 => {
                p.cycles += 2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D8E0;
                return;
            }
            0x8015D820 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015D8C0 } else { 0x8015D82C };
                if b_taken { return; }
            }
            0x8015D82C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD000;
                p.pc = if b_taken { 0x8015D86C } else { 0x8015D834 };
            }
            0x8015D834 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x9000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015D8B0 } else { 0x8015D840 };
            }
            0x8015D840 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xA000;
                p.pc = if b_taken { 0x8015D85C } else { 0x8015D848 };
            }
            0x8015D848 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8000;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015D8A8 } else { 0x8015D854 };
            }
            0x8015D854 => {
                p.cycles += 2;
                p.r[7] = p.r[7] & 0xFFF;
                p.pc = 0x8015D8E0;
                return;
            }
            0x8015D85C => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015D8B8 } else { 0x8015D864 };
                if b_taken { return; }
            }
            0x8015D864 => {
                p.cycles += 2;
                p.r[7] = p.r[7] & 0xFFF;
                p.pc = 0x8015D8E0;
                return;
            }
            0x8015D86C => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015D8D0 } else { 0x8015D874 };
                if b_taken { return; }
            }
            0x8015D874 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xE000;
                p.pc = if b_taken { 0x8015D890 } else { 0x8015D87C };
            }
            0x8015D87C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC000;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015D8C8 } else { 0x8015D888 };
                if b_taken { return; }
            }
            0x8015D888 => {
                p.cycles += 2;
                p.r[7] = p.r[7] & 0xFFF;
                p.pc = 0x8015D8E0;
                return;
            }
            0x8015D890 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0xF000;
                p.pc = if b_taken { 0x8015D8D8 } else { 0x8015D898 };
                if b_taken { return; }
            }
            0x8015D898 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015D8D8 } else { 0x8015D8A0 };
                if b_taken { return; }
            }
            0x8015D8A0 => {
                p.cycles += 2;
                p.r[7] = p.r[7] & 0xFFF;
                p.pc = 0x8015D8E0;
                return;
            }
            0x8015D8A8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8015D8DC;
                return;
            }
            0x8015D8B0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x8015D8DC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d8b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015D8B8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x8015D8DC;
            }
            0x8015D8C0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x4;
                p.pc = 0x8015D8DC;
            }
            0x8015D8C8 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x5;
                p.pc = 0x8015D8DC;
            }
            0x8015D8D0 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x6;
                p.pc = 0x8015D8DC;
            }
            0x8015D8D8 => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x7;
                p.pc = 0x8015D8DC;
            }
            0x8015D8DC => {
                p.cycles += 1;
                p.r[7] = p.r[7] & 0xFFF;
                p.pc = 0x8015D8E0;
            }
            0x8015D8E0 => {
                p.cycles += 3;
                p.r[2] = p.r[8] & 0x8000;
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[8] & 0xF000;
                p.pc = if b_taken { 0x8015D8F4 } else { 0x8015D8EC };
            }
            0x8015D8EC => {
                p.cycles += 2;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D9B4;
                return;
            }
            0x8015D8F4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015D994 } else { 0x8015D900 };
                if b_taken { return; }
            }
            0x8015D900 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD000;
                p.pc = if b_taken { 0x8015D940 } else { 0x8015D908 };
            }
            0x8015D908 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x9000;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015D984 } else { 0x8015D914 };
                if b_taken { return; }
            }
            0x8015D914 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xA000;
                p.pc = if b_taken { 0x8015D930 } else { 0x8015D91C };
            }
            0x8015D91C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x8000;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015D97C } else { 0x8015D928 };
                if b_taken { return; }
            }
            0x8015D928 => {
                p.cycles += 2;
                p.r[8] = p.r[8] & 0xFFF;
                p.pc = 0x8015D9B4;
                return;
            }
            0x8015D930 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015D98C } else { 0x8015D938 };
                if b_taken { return; }
            }
            0x8015D938 => {
                p.cycles += 2;
                p.r[8] = p.r[8] & 0xFFF;
                p.pc = 0x8015D9B4;
                return;
            }
            0x8015D940 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8015D9A4 } else { 0x8015D948 };
                if b_taken { return; }
            }
            0x8015D948 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xE000;
                p.pc = if b_taken { 0x8015D964 } else { 0x8015D950 };
                if b_taken { return; }
            }
            0x8015D950 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC000;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015D99C } else { 0x8015D95C };
                if b_taken { return; }
            }
            0x8015D95C => {
                p.cycles += 2;
                p.r[8] = p.r[8] & 0xFFF;
                p.pc = 0x8015D9B4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015d964(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015D964 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0xF000;
                p.pc = if b_taken { 0x8015D9AC } else { 0x8015D96C };
            }
            0x8015D96C => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015D9AC } else { 0x8015D974 };
            }
            0x8015D974 => {
                p.cycles += 2;
                p.r[8] = p.r[8] & 0xFFF;
                p.pc = 0x8015D9B4;
            }
            0x8015D97C => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8015D9B0;
            }
            0x8015D984 => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x8015D9B0;
            }
            0x8015D98C => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x3;
                p.pc = 0x8015D9B0;
            }
            0x8015D994 => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x4;
                p.pc = 0x8015D9B0;
            }
            0x8015D99C => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x5;
                p.pc = 0x8015D9B0;
            }
            0x8015D9A4 => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x6;
                p.pc = 0x8015D9B0;
            }
            0x8015D9AC => {
                p.cycles += 1;
                p.r[6] = 0u32 | 0x7;
                p.pc = 0x8015D9B0;
            }
            0x8015D9B0 => {
                p.cycles += 1;
                p.r[8] = p.r[8] & 0xFFF;
                p.pc = 0x8015D9B4;
            }
            0x8015D9B4 => {
                p.cycles += 4;
                p.r[3] = p.r[7] & 0xFFFF;
                p.r[2] = if p.r[3] < 0x00004000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8000;
                p.pc = if b_taken { 0x8015D9CC } else { 0x8015D9C4 };
            }
            0x8015D9C4 => {
                p.cycles += 2;
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[7] as u16);
                p.pc = 0x8015D9D4;
            }
            0x8015D9CC => {
                p.cycles += 2;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x8015D9D4;
            }
            0x8015D9D4 => {
                p.cycles += 4;
                p.r[3] = p.r[8] & 0xFFFF;
                p.r[2] = if p.r[3] < 0x00004000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8000;
                p.pc = if b_taken { 0x8015D9EC } else { 0x8015D9E4 };
            }
            0x8015D9E4 => {
                p.cycles += 2;
                p.w16(p.r[4].wrapping_add(0x00000006), p.r[8] as u16);
                p.pc = 0x8015D9F4;
            }
            0x8015D9EC => {
                p.cycles += 2;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[4].wrapping_add(0x00000006), p.r[2] as u16);
                p.pc = 0x8015D9F4;
            }
            0x8015D9F4 => {
                p.cycles += 21;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.w16(p.r[4].wrapping_add(0x00000008), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[6] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B8)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001BA)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B0)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B2)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015DA50 } else { 0x8015DA48 };
            }
            0x8015DA48 => {
                p.cycles += 2;
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x8015DA54;
                return;
            }
            0x8015DA50 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000014), 0u32);
                p.pc = 0x8015DA54;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015da54(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015DA54 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015DA7C } else { 0x8015DA74 };
            }
            0x8015DA74 => {
                p.cycles += 2;
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x8015DA80;
            }
            0x8015DA7C => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000018), 0u32);
                p.pc = 0x8015DA80;
            }
            0x8015DA80 => {
                p.cycles += 14;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B4)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001B6)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015DAC0 } else { 0x8015DAB8 };
            }
            0x8015DAB8 => {
                p.cycles += 2;
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x8015DAC4;
            }
            0x8015DAC0 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000020), 0u32);
                p.pc = 0x8015DAC4;
            }
            0x8015DAC4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001AA)) as u32;
                                p.r[2] = p.r[2] & 0x2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8015DAEC } else { 0x8015DAE4 };
            }
            0x8015DAE4 => {
                p.cycles += 2;
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x8015DAF0;
            }
            0x8015DAEC => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000024), 0u32);
                p.pc = 0x8015DAF0;
            }
            0x8015DAF0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015DAF8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[30]);
                p.r[30] = p.r[29].wrapping_add(0u32);
                p.pc = 0x8015DB14;
            }
            0x8015DB14 => {
                p.cycles += 5;
                p.r[29] = p.r[30].wrapping_add(0u32);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000000));
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015DB28 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x00001124);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[31] = 0x8015DB50;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015DBB0;
                return;
            }
            0x8015DB50 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015DB68 => {
                p.cycles += 18;
                p.r[3] = 0u32 | 0x16B7;
                p.r[2] = 0u32 | 0xD1D;
                p.w32(p.r[28].wrapping_add(0x00000484), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFF2E3);
                p.w32(p.r[28].wrapping_add(0x00000480), p.r[2]);
                p.r[2] = 0u32 | 0x280;
                p.w32(p.r[28].wrapping_add(0x00000494), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFD80);
                p.w32(p.r[28].wrapping_add(0x00000490), p.r[2]);
                p.r[2] = 0u32 | 0x400;
                p.w32(p.r[28].wrapping_add(0x00000498), p.r[2]);
                p.r[2] = 0u32 | 0x1F4;
                p.w32(p.r[28].wrapping_add(0x0000048C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000488), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000047C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000478), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015DBB0 => {
                p.cycles += 14;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[6]);
                p.w32(p.r[4].wrapping_add(0x00000034), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015DBE8 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                let b_taken = p.r[16] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = if b_taken { 0x8015DD94 } else { 0x8015DC14 };
                if b_taken { return; }
            }
            0x8015DC14 => {
                p.cycles += 2;
                p.r[31] = 0x8015DC1C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80156694;
                return;
            }
            0x8015DC1C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004A8), p.r[2]);
                p.r[31] = 0x8015DC28;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801566B0;
                return;
            }
            0x8015DC28 => {
                p.cycles += 23;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x000004A8));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF1E0);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF1E4), p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFF1D4);
                p.w32(p.r[28].wrapping_add(0x000004A4), p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF1E8), p.r[2]);
                p.r[31] = 0x8015DC84;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80153FE4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015dc84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015DC84 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000498));
                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015DCA0 } else { 0x8015DC9C };
            }
            0x8015DC9C => {
                p.cycles += 1;
                p.on_break(0x8015DC9C);
                return;
            }
            0x8015DCA0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015DCB8 } else { 0x8015DCAC };
            }
            0x8015DCAC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8015DCB8 } else { 0x8015DCB4 };
            }
            0x8015DCB4 => {
                p.cycles += 1;
                p.on_break(0x8015DCB4);
                return;
            }
            0x8015DCB8 => {
                p.cycles += 7;
                p.r[2] = p.lo;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000484));
                p.w32(p.r[28].wrapping_add(0x000004A0), p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[3]);
                p.pc = if b_taken { 0x8015DCD8 } else { 0x8015DCD4 };
            }
            0x8015DCD4 => {
                p.cycles += 1;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015DCD8;
            }
            0x8015DCD8 => {
                p.cycles += 5;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000480));
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015DCF0 } else { 0x8015DCEC };
            }
            0x8015DCEC => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8015DCF0;
            }
            0x8015DCF0 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[4]);
                p.pc = if b_taken { 0x8015DD08 } else { 0x8015DD04 };
            }
            0x8015DD04 => {
                p.cycles += 1;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015DD08;
            }
            0x8015DD08 => {
                p.cycles += 4;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015DD1C } else { 0x8015DD18 };
            }
            0x8015DD18 => {
                p.cycles += 1;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8015DD1C;
            }
            0x8015DD1C => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = if (p.r[8] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[6]);
                p.pc = if b_taken { 0x8015DD34 } else { 0x8015DD30 };
            }
            0x8015DD30 => {
                p.cycles += 1;
                p.r[5] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015DD34;
            }
            0x8015DD34 => {
                p.cycles += 4;
                p.r[3] = p.r[7].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[5]);
                p.pc = if b_taken { 0x8015DD48 } else { 0x8015DD44 };
            }
            0x8015DD44 => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015DD48;
            }
            0x8015DD48 => {
                p.cycles += 16;
                p.op_mult(p.r[4], p.r[4]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[6], p.r[6]);
                p.r[7] = p.lo;
                                                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.r[2] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[4]);
                p.r[31] = 0x8015DD88;
                p.pc = 0x8013FC44;
                return;
            }
            0x8015DD88 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[2]);
                p.pc = 0x8015E0B0;
                return;
            }
            0x8015DD94 => {
                p.cycles += 2;
                p.r[31] = 0x8015DD9C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80156694;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015dd9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015DD9C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004A8), p.r[2]);
                p.r[31] = 0x8015DDA8;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801566B0;
                return;
            }
            0x8015DDA8 => {
                p.cycles += 24;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000004A8));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFF1E0);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF1E4), p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFF1D4);
                p.w32(p.r[28].wrapping_add(0x000004A4), p.r[4]);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF1E8), p.r[2]);
                p.r[31] = 0x8015DE08;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80153FE4;
                return;
            }
            0x8015DE08 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000498));
                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015DE24 } else { 0x8015DE20 };
            }
            0x8015DE20 => {
                p.cycles += 1;
                p.on_break(0x8015DE20);
                return;
            }
            0x8015DE24 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015DE3C } else { 0x8015DE30 };
            }
            0x8015DE30 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8015DE3C } else { 0x8015DE38 };
            }
            0x8015DE38 => {
                p.cycles += 1;
                p.on_break(0x8015DE38);
                return;
            }
            0x8015DE3C => {
                p.cycles += 7;
                p.r[2] = p.lo;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000484));
                p.w32(p.r[28].wrapping_add(0x000004A0), p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[3]);
                p.pc = if b_taken { 0x8015DE5C } else { 0x8015DE58 };
            }
            0x8015DE58 => {
                p.cycles += 1;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015DE5C;
            }
            0x8015DE5C => {
                p.cycles += 5;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000480));
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015DE74 } else { 0x8015DE70 };
            }
            0x8015DE70 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8015DE74;
            }
            0x8015DE74 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[19] = p.r[17].wrapping_add(0x00000004);
                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[4]);
                p.pc = if b_taken { 0x8015DE8C } else { 0x8015DE88 };
            }
            0x8015DE88 => {
                p.cycles += 1;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015DE8C;
            }
            0x8015DE8C => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015DEA0 } else { 0x8015DE9C };
            }
            0x8015DE9C => {
                p.cycles += 1;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8015DEA0;
            }
            0x8015DEA0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[20] = p.r[17].wrapping_add(0x00000008);
                p.r[2] = if (p.r[8] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[6]);
                p.pc = if b_taken { 0x8015DEB8 } else { 0x8015DEB4 };
            }
            0x8015DEB4 => {
                p.cycles += 1;
                p.r[5] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015DEB8;
            }
            0x8015DEB8 => {
                p.cycles += 4;
                p.r[3] = p.r[7].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[5]);
                p.pc = if b_taken { 0x8015DECC } else { 0x8015DEC8 };
            }
            0x8015DEC8 => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015DECC;
            }
            0x8015DECC => {
                p.cycles += 16;
                p.op_mult(p.r[4], p.r[4]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[6], p.r[6]);
                p.r[7] = p.lo;
                                                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.r[2] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[4]);
                p.r[31] = 0x8015DF0C;
                p.pc = 0x8013FC44;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015df0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015DF0C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[2]);
                p.r[31] = 0x8015DF18;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80156694;
                return;
            }
            0x8015DF18 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004A8), p.r[2]);
                p.r[31] = 0x8015DF24;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x801566B0;
                return;
            }
            0x8015DF24 => {
                p.cycles += 25;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004A8));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x000004A4), p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF1E4), p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[19].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[20].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF1E8), p.r[2]);
                p.r[31] = 0x8015DF88;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80153FE4;
                return;
            }
            0x8015DF88 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000498));
                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015DFA4 } else { 0x8015DFA0 };
            }
            0x8015DFA0 => {
                p.cycles += 1;
                p.on_break(0x8015DFA0);
                return;
            }
            0x8015DFA4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8015DFBC } else { 0x8015DFB0 };
            }
            0x8015DFB0 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8015DFBC } else { 0x8015DFB8 };
            }
            0x8015DFB8 => {
                p.cycles += 1;
                p.on_break(0x8015DFB8);
                return;
            }
            0x8015DFBC => {
                p.cycles += 7;
                p.r[2] = p.lo;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000484));
                p.w32(p.r[28].wrapping_add(0x0000049C), p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[3]);
                p.pc = if b_taken { 0x8015DFDC } else { 0x8015DFD8 };
            }
            0x8015DFD8 => {
                p.cycles += 1;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015DFDC;
            }
            0x8015DFDC => {
                p.cycles += 5;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x00000480));
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015DFF4 } else { 0x8015DFF0 };
            }
            0x8015DFF0 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8015DFF4;
            }
            0x8015DFF4 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[8] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[4]);
                p.pc = if b_taken { 0x8015E00C } else { 0x8015E008 };
            }
            0x8015E008 => {
                p.cycles += 1;
                p.r[3] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015E00C;
            }
            0x8015E00C => {
                p.cycles += 4;
                p.w32(p.r[19].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E020 } else { 0x8015E01C };
            }
            0x8015E01C => {
                p.cycles += 1;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8015E020;
            }
            0x8015E020 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[20].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[8] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[19].wrapping_add(0x00000000), p.r[6]);
                p.pc = if b_taken { 0x8015E038 } else { 0x8015E034 };
            }
            0x8015E034 => {
                p.cycles += 1;
                p.r[5] = p.r[8].wrapping_add(0u32);
                p.pc = 0x8015E038;
            }
            0x8015E038 => {
                p.cycles += 4;
                p.r[3] = p.r[7].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[5]);
                p.pc = if b_taken { 0x8015E04C } else { 0x8015E048 };
                if b_taken { return; }
            }
            0x8015E048 => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015E04C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e04c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015E04C => {
                p.cycles += 16;
                p.op_mult(p.r[4], p.r[4]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[6], p.r[6]);
                p.r[7] = p.lo;
                                                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000000), p.r[3]);
                p.r[4] = p.r[4].wrapping_add(p.r[7]);
                p.r[2] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004AC), p.r[4]);
                p.r[31] = 0x8015E08C;
                p.pc = 0x8013FC44;
                return;
            }
            0x8015E08C => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004B0));
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x000004AC), p.r[4]);
                p.r[3] = if p.r[4] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8015E0B0 } else { 0x8015E0A4 };
            }
            0x8015E0A4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000049C));
                p.w32(p.r[28].wrapping_add(0x000004B0), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x000004A0), p.r[2]);
                p.pc = 0x8015E0B0;
            }
            0x8015E0B0 => {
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
            0x8015E0D4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8015E0E8;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8015E144;
                return;
            }
            0x8015E0E8 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E100 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8015E11C;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8015E144;
                return;
            }
            0x8015E11C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8015E128;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015E190;
                return;
            }
            0x8015E128 => {
                p.cycles += 7;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E144 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8015E15C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015E190;
                return;
            }
            0x8015E15C => {
                p.cycles += 8;
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E17C => {
                p.cycles += 5;
                p.w32(p.r[4].wrapping_add(0x0000000C), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E190 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E19C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[18] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015E1BC;
            }
            0x8015E1BC => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8015E204 } else { 0x8015E1C4 };
            }
            0x8015E1C4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015E1E4 } else { 0x8015E1E0 };
            }
            0x8015E1E0 => {
                p.cycles += 1;
                p.r[18] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015E1E4;
            }
            0x8015E1E4 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015E234 } else { 0x8015E1F8 };
                if b_taken { return; }
            }
            0x8015E1F8 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.pc = 0x8015E1BC;
                if p.cycles >= p.next_event { return; }
            }
            0x8015E204 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[18];
                p.pc = if b_taken { 0x8015E284 } else { 0x8015E20C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e20c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015E20C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E22C;
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E22C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015E388;
            }
            0x8015E234 => {
                p.cycles += 18;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E27C;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E27C => {
                p.cycles += 2;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015E388;
            }
            0x8015E284 => {
                p.cycles += 17;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[3]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000030));
                                p.w32(p.r[18].wrapping_add(0x00000030), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0u32 | 0x5;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E308 } else { 0x8015E2C8 };
            }
            0x8015E2C8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0u32 | 0x6;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015E308 } else { 0x8015E2D8 };
            }
            0x8015E2D8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015E308 } else { 0x8015E2E8 };
            }
            0x8015E2E8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8015E308 } else { 0x8015E2F8 };
            }
            0x8015E2F8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = 0u32 | 0x9;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015E31C } else { 0x8015E308 };
            }
            0x8015E308 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8015E31C } else { 0x8015E318 };
            }
            0x8015E318 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8015E31C;
            }
            0x8015E31C => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8015E364 } else { 0x8015E324 };
            }
            0x8015E324 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E344;
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E344 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E364;
                p.r[4] = p.r[18].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E364 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E384;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E384 => {
                p.cycles += 1;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015E388;
            }
            0x8015E388 => {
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
            0x8015E3A4 => {
                p.cycles += 2;
                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x8015E420 } else { 0x8015E3AC };
                if b_taken { return; }
            }
            0x8015E3AC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015E3C8 } else { 0x8015E3BC };
                if b_taken { return; }
            }
            0x8015E3BC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.pc = 0x8015E3C8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e3c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015E3C8 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[6]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015E404 } else { 0x8015E400 };
            }
            0x8015E400 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[5]);
                p.pc = 0x8015E404;
            }
            0x8015E404 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015E47C } else { 0x8015E414 };
            }
            0x8015E414 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                p.pc = 0x8015E47C;
            }
            0x8015E420 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015E448 } else { 0x8015E430 };
            }
            0x8015E430 => {
                p.cycles += 6;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[5].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.pc = 0x8015E468;
            }
            0x8015E448 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.w32(p.r[2].wrapping_add(0x00000004), p.r[5]);
                p.w32(p.r[5].wrapping_add(0x00000004), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                p.pc = 0x8015E468;
            }
            0x8015E468 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.pc = 0x8015E47C;
            }
            0x8015E47C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E484 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E4D4 } else { 0x8015E49C };
            }
            0x8015E49C => {
                p.cycles += 1;
                p.r[6] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.pc = 0x8015E4A0;
            }
            0x8015E4A0 => {
                p.cycles += 3;
                                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x8015E4D0 } else { 0x8015E4AC };
            }
            0x8015E4AC => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015E4D4 } else { 0x8015E4C4 };
            }
            0x8015E4C4 => {
                p.cycles += 3;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.pc = 0x8015E4A0;
                if p.cycles >= p.next_event { return; }
            }
            0x8015E4D0 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015E4D4;
            }
            0x8015E4D4 => {
                p.cycles += 2;
                p.r[31] = 0x8015E4DC;
                p.pc = 0x8015E3A4;
                return;
            }
            0x8015E4DC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E4EC => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015E548 } else { 0x8015E520 };
                if b_taken { return; }
            }
            0x8015E520 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E540;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E540 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015E564;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e548(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015E548 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x8015E554;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015E6B4;
                return;
            }
            0x8015E554 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8015E560;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015E484;
                return;
            }
            0x8015E560 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015E564;
            }
            0x8015E564 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E57C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[16] = p.r[5].wrapping_add(0u32);
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E62C } else { 0x8015E59C };
            }
            0x8015E59C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015E5D0 } else { 0x8015E5B4 };
            }
            0x8015E5B4 => {
                p.cycles += 2;
                p.r[31] = 0x8015E5BC;
                p.pc = 0x8015E484;
                return;
            }
            0x8015E5BC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8015E5C8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80160174;
                return;
            }
            0x8015E5C8 => {
                p.cycles += 2;
                p.pc = 0x8015E64C;
            }
            0x8015E5D0 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = if p.r[3] < 0x0000000F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x8015E64C } else { 0x8015E5E4 };
            }
            0x8015E5E4 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x0000115C));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8015E5FC => {
                p.cycles += 2;
                p.r[31] = 0x8015E604;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015E19C;
                return;
            }
            0x8015E604 => {
                p.cycles += 2;
                p.pc = 0x8015E614;
            }
            0x8015E60C => {
                p.cycles += 2;
                p.r[31] = 0x8015E614;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015E4EC;
                return;
            }
            0x8015E614 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E64C } else { 0x8015E61C };
            }
            0x8015E61C => {
                p.cycles += 2;
                p.r[31] = 0x8015E624;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80160174;
                return;
            }
            0x8015E624 => {
                p.cycles += 2;
                p.pc = 0x8015E64C;
            }
            0x8015E62C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E64C;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E64C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E664 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.pc = 0x8015E67C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e67c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015E67C => {
                p.cycles += 3;
                                let b_taken = p.r[16] == 0u32;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E69C } else { 0x8015E688 };
            }
            0x8015E688 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x8015E694;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015E6B4;
                return;
            }
            0x8015E694 => {
                p.cycles += 2;
                p.pc = 0x8015E67C;
                if p.cycles >= p.next_event { return; }
            }
            0x8015E69C => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E6B4 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015E6F0 } else { 0x8015E6E0 };
            }
            0x8015E6E0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x8015E6F0;
            }
            0x8015E6F0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015E710 } else { 0x8015E700 };
            }
            0x8015E700 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x8015E710;
            }
            0x8015E710 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x8015E72C } else { 0x8015E720 };
            }
            0x8015E720 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                p.pc = 0x8015E72C;
            }
            0x8015E72C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x8015E748 } else { 0x8015E73C };
            }
            0x8015E73C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8015E748;
            }
            0x8015E748 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.w32(p.r[5].wrapping_add(0x00000004), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E770;
                p.r[4] = p.r[5].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E770 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E780 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[6] != p.r[2];
                p.pc = if b_taken { 0x8015E7E8 } else { 0x8015E7A4 };
                if b_taken { return; }
            }
            0x8015E7A4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8015E814 } else { 0x8015E7AC };
                if b_taken { return; }
            }
            0x8015E7AC => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000002C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E7CC;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E7CC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E7DC } else { 0x8015E7D4 };
            }
            0x8015E7D4 => {
                p.cycles += 2;
                p.r[31] = 0x8015E7DC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80160204;
                return;
            }
            0x8015E7DC => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.pc = 0x8015E7A4;
                if p.cycles >= p.next_event { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e7e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015E7E8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8015E814 } else { 0x8015E7F0 };
            }
            0x8015E7F0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                let b_taken = p.r[2] == p.r[6];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E80C } else { 0x8015E800 };
            }
            0x8015E800 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.pc = 0x8015E7E8;
                if p.cycles >= p.next_event { return; }
            }
            0x8015E80C => {
                p.cycles += 2;
                p.r[31] = 0x8015E814;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80160204;
                return;
            }
            0x8015E814 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E82C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.pc = 0x8015E844;
            }
            0x8015E844 => {
                p.cycles += 3;
                                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8015E898 } else { 0x8015E850 };
            }
            0x8015E850 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000002C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8015E870;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8015E870 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8015E88C } else { 0x8015E878 };
            }
            0x8015E878 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x8015E884;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015E6B4;
                return;
            }
            0x8015E884 => {
                p.cycles += 2;
                p.pc = 0x8015E844;
                if p.cycles >= p.next_event { return; }
            }
            0x8015E88C => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.pc = 0x8015E844;
                if p.cycles >= p.next_event { return; }
            }
            0x8015E898 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E8B0 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8015E8C4;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8015F094;
                return;
            }
            0x8015E8C4 => {
                p.cycles += 10;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x00001198);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000004CC), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E8EC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015E8FC;
                p.pc = 0x8015F08C;
                return;
            }
            0x8015E8FC => {
                p.cycles += 5;
                p.w32(p.r[28].wrapping_add(0x000004B4), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015E910 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004CC));
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[18].wrapping_add(0x00000004), p.r[19]);
                p.r[2] = p.r[2] ^ p.r[19];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = if p.r[3] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x8015E964 } else { 0x8015E954 };
                if b_taken { return; }
            }
            0x8015E954 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x8015E964 } else { 0x8015E95C };
                if b_taken { return; }
            }
            0x8015E95C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015E9C8 } else { 0x8015E964 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015e964(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015E964 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015E970;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015EAE4;
                return;
            }
            0x8015E970 => {
                p.cycles += 4;
                p.r[16] = 0x801A0000;
                p.r[16] = p.r[16].wrapping_add(0x00005950);
                p.r[31] = 0x8015E980;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015EE44;
                return;
            }
            0x8015E980 => {
                p.cycles += 3;
                p.r[17] = p.r[19] << 2;
                p.r[31] = 0x8015E98C;
                p.r[4] = p.r[17].wrapping_add(p.r[16]);
                p.pc = 0x8013AD34;
                return;
            }
            0x8015E98C => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[4] = p.r[17].wrapping_add(p.r[16]);
                p.r[31] = 0x8015E99C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013AD34;
                return;
            }
            0x8015E99C => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8015E9AC;
                p.r[6] = p.r[2].wrapping_add(0xFFFFFF6A);
                p.pc = 0x8015EB04;
                return;
            }
            0x8015E9AC => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004BC));
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000E9C);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000004CC), p.r[2]);
                p.r[31] = 0x8015E9C8;
                p.pc = 0x8013AC30;
                return;
            }
            0x8015E9C8 => {
                p.cycles += 10;
                p.w32(p.r[28].wrapping_add(0x000004B4), 0u32);
                p.r[2] = p.r[19].wrapping_add(0u32);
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
            0x8015E9F0 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004CC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8015EA3C } else { 0x8015EA0C };
            }
            0x8015EA0C => {
                p.cycles += 2;
                p.r[31] = 0x8015EA14;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A6FC;
                return;
            }
            0x8015EA14 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015EA20;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015EAE4;
                return;
            }
            0x8015EA20 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004BC));
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000E9C);
                p.r[31] = 0x8015EA34;
                p.pc = 0x8013AC30;
                return;
            }
            0x8015EA34 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x4;
                p.w32(p.r[28].wrapping_add(0x000004CC), p.r[2]);
                p.pc = 0x8015EA3C;
            }
            0x8015EA3C => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EA54 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004CC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = if b_taken { 0x8015EACC } else { 0x8015EA70 };
                if b_taken { return; }
            }
            0x8015EA70 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x5;
                p.r[31] = 0x8015EA84;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.pc = 0x8015EAE4;
                return;
            }
            0x8015EA84 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xE;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EA94;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x8015EA94 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFEC2C);
                p.r[31] = 0x8015EAA4;
                p.pc = 0x8013A6FC;
                return;
            }
            0x8015EAA4 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015EAB0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015EAE4;
                return;
            }
            0x8015EAB0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000E9C);
                p.r[31] = 0x8015EAC4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x8015EAC4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000004CC), p.r[2]);
                p.pc = 0x8015EACC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015eacc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015EACC => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EAE4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015EAF4;
                p.pc = 0x8013A6A4;
                return;
            }
            0x8015EAF4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EB04 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x000004C4), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[2]);
                p.r[2] = 0u32 | 0x5;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000004C0), p.r[6]);
                p.w32(p.r[28].wrapping_add(0x000004B8), 0u32);
                p.r[31] = 0x8015EB34;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.pc = 0x8015EAE4;
                return;
            }
            0x8015EB34 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xE;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EB44;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A9B0;
                return;
            }
            0x8015EB44 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFEC2C);
                p.r[31] = 0x8015EB54;
                p.pc = 0x8013A6FC;
                return;
            }
            0x8015EB54 => {
                p.cycles += 2;
                p.r[31] = 0x8015EB5C;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x8015EDAC;
                return;
            }
            0x8015EB5C => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015EB6C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80145EF8;
                return;
            }
            0x8015EB6C => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[31] = 0x8015EB7C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80145EF8;
                return;
            }
            0x8015EB7C => {
                p.cycles += 5;
                p.r[5] = 0x80180000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00000E0C)) as i16 as i32) as u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015EB90;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x8015EB90 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EBA0 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x000004C4), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004BC), p.r[2]);
                p.r[2] = 0u32 | 0xC0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000004C0), p.r[6]);
                p.w32(p.r[28].wrapping_add(0x000004B8), 0u32);
                p.r[31] = 0x8015EBD0;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.pc = 0x8015EAE4;
                return;
            }
            0x8015EBD0 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0xE;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8015EBE0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A9B0;
                return;
            }
            0x8015EBE0 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFECD8);
                p.r[31] = 0x8015EBF0;
                p.pc = 0x80145380;
                return;
            }
            0x8015EBF0 => {
                p.cycles += 2;
                p.r[31] = 0x8015EBF8;
                p.r[4] = 0u32 | 0x6;
                p.pc = 0x8015EDAC;
                return;
            }
            0x8015EBF8 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015EC08;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80145EF8;
                return;
            }
            0x8015EC08 => {
                p.cycles += 5;
                p.r[5] = 0x80180000;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00000E0C)) as i16 as i32) as u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8015EC1C;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x8015EC1C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015EC2C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[16] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = if b_taken { 0x8015ECBC } else { 0x8015EC44 };
                if b_taken { return; }
            }
            0x8015EC44 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015EC7C } else { 0x8015EC58 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

