// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801234CC {
        if v_pc >= 0x80122904 && v_pc <= 0x80122ADC { f_80122904(p); return; }
        if v_pc >= 0x80122AE4 && v_pc <= 0x80122BF0 { f_80122ae4(p); return; }
        if v_pc >= 0x80122C04 && v_pc <= 0x80122D88 { f_80122c04(p); return; }
        if v_pc >= 0x80122D9C && v_pc <= 0x80122F10 { f_80122d9c(p); return; }
        if v_pc >= 0x80122F34 && v_pc <= 0x801230D4 { f_80122f34(p); return; }
        if v_pc >= 0x801230F8 && v_pc <= 0x801231F0 { f_801230f8(p); return; }
        if v_pc >= 0x801231F8 && v_pc <= 0x801232EC { f_801231f8(p); return; }
        if v_pc >= 0x8012332C && v_pc <= 0x801234B8 { f_8012332c(p); return; }
    } else {
        if v_pc >= 0x801234CC && v_pc <= 0x80123600 { f_801234cc(p); return; }
        if v_pc >= 0x80123614 && v_pc <= 0x8012373C { f_80123614(p); return; }
        if v_pc >= 0x80123748 && v_pc <= 0x8012391C { f_80123748(p); return; }
        if v_pc >= 0x80123938 && v_pc <= 0x80123BBC { f_80123938(p); return; }
        if v_pc >= 0x80123BDC && v_pc <= 0x80123D5C { f_80123bdc(p); return; }
        if v_pc >= 0x80123D60 && v_pc <= 0x80123E98 { f_80123d60(p); return; }
        if v_pc >= 0x80123EB8 && v_pc <= 0x80123FFC { f_80123eb8(p); return; }
        if v_pc >= 0x80124004 && v_pc <= 0x801240AC { f_80124004(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80122904(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80122904 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000138));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000138));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80122930;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80122930 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000128));
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80122868 } else { 0x80122944 };
                if b_taken { return; }
            }
            0x80122944 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000958));
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80122850 } else { 0x80122958 };
                if b_taken { return; }
            }
            0x80122958 => {
                p.cycles += 11;
                p.w32(p.r[17].wrapping_add(0x00000958), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122984 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w8(p.r[19].wrapping_add(0x00000028), p.r[2] as u8);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[31] = 0x801229D8;
                p.r[5] = 0u32 | 0x1000;
                p.pc = 0x80141938;
                return;
            }
            0x801229D8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x801229EC;
                p.r[5] = 0u32 | 0x1000;
                p.pc = 0x80141938;
                return;
            }
            0x801229EC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000060));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80122A44 } else { 0x801229FC };
            }
            0x801229FC => {
                p.cycles += 1;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80122A00;
            }
            0x80122A00 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000064));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000064));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80122A30;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80122A30 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000060));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80122A00 } else { 0x80122A44 };
                if p.cycles >= p.next_event { return; }
            }
            0x80122A44 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80122A9C } else { 0x80122A54 };
            }
            0x80122A54 => {
                p.cycles += 1;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80122A58;
            }
            0x80122A58 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A8));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000030));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80122A88;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80122A88 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80122A58 } else { 0x80122A9C };
                if p.cycles >= p.next_event { return; }
            }
            0x80122A9C => {
                p.cycles += 2;
                p.r[31] = 0x80122AA4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80122AA4 => {
                p.cycles += 2;
                p.r[31] = 0x80122AAC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80122AAC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000D68));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80122ADC } else { 0x80122ABC };
            }
            0x80122ABC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000000C));
                p.r[31] = 0x80122AC8;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.pc = 0x80141AA4;
                return;
            }
            0x80122AC8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000000C));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x80122ADC;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.pc = 0x80141A30;
                return;
            }
            0x80122ADC => {
                p.cycles += 2;
                p.r[31] = 0x80122AE4;
                p.r[4] = p.r[19].wrapping_add(0x00000010);
                p.pc = 0x80141AA4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122ae4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80122AE4 => {
                p.cycles += 2;
                p.r[31] = 0x80122AEC;
                p.r[4] = p.r[19].wrapping_add(0x0000006C);
                p.pc = 0x80141BA0;
                return;
            }
            0x80122AEC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80122B08 } else { 0x80122AFC };
            }
            0x80122AFC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[31] = 0x80122B08;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8012201C;
                return;
            }
            0x80122B08 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[31] = 0x80122B14;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.pc = 0x80141A30;
                return;
            }
            0x80122B14 => {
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
            0x80122B34 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80122B54;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80156528;
                return;
            }
            0x80122B54 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0x0000001C);
                p.r[31] = 0x80122B60;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801564D8;
                return;
            }
            0x80122B60 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80122B70;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x80122B70 => {
                p.cycles += 2;
                p.pc = 0x80122C4C;
                return;
            }
            0x80122B78 => {
                p.cycles += 2;
                p.r[31] = 0x80122B80;
                p.pc = 0x80152194;
                return;
            }
            0x80122B80 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80122B9C } else { 0x80122B98 };
            }
            0x80122B98 => {
                p.cycles += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80122B9C;
            }
            0x80122B9C => {
                p.cycles += 7;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[4]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80122BBC } else { 0x80122BB8 };
            }
            0x80122BB8 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x80122BBC;
            }
            0x80122BBC => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[5]);
                p.r[31] = 0x80122BCC;
                p.pc = 0x80122790;
                return;
            }
            0x80122BCC => {
                p.cycles += 2;
                p.r[31] = 0x80122BD4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122818;
                return;
            }
            0x80122BD4 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x80122BE0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122984;
                return;
            }
            0x80122BE0 => {
                p.cycles += 2;
                p.r[31] = 0x80122BE8;
                p.pc = 0x801551E8;
                return;
            }
            0x80122BE8 => {
                p.cycles += 2;
                p.r[31] = 0x80122BF0;
                p.r[4] = p.r[2].wrapping_sub(p.r[17]);
                p.pc = 0x801553C8;
                return;
            }
            0x80122BF0 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000D6C));
                                p.r[3] = if (p.r[3] as i32) < 60 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x80122C44 } else { 0x80122C04 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122c04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80122C04 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000D6C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80122C44 } else { 0x80122C18 };
            }
            0x80122C18 => {
                p.cycles += 2;
                p.r[31] = 0x80122C20;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80122C20 => {
                p.cycles += 2;
                p.r[31] = 0x80122C28;
                p.pc = 0x801551E8;
                return;
            }
            0x80122C28 => {
                p.cycles += 2;
                p.r[31] = 0x80122C30;
                p.r[4] = p.r[2].wrapping_sub(p.r[17]);
                p.pc = 0x801553C8;
                return;
            }
            0x80122C30 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000D6C));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80122C18 } else { 0x80122C44 };
                if p.cycles >= p.next_event { return; }
            }
            0x80122C44 => {
                p.cycles += 2;
                p.r[31] = 0x80122C4C;
                p.pc = 0x80155214;
                return;
            }
            0x80122C4C => {
                p.cycles += 2;
                p.r[31] = 0x80122C54;
                p.pc = 0x801551E8;
                return;
            }
            0x80122C54 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                let b_taken = p.r[3] == 0u32;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x80122B78 } else { 0x80122C64 };
                if b_taken { return; }
            }
            0x80122C64 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000D70));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122C80 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[31] = 0x80122CA4;
                p.pc = 0x80123E1C;
                return;
            }
            0x80122CA4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122CB4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[31] = 0x80122CD8;
                p.pc = 0x80123E08;
                return;
            }
            0x80122CD8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122CE8 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80122D58 } else { 0x80122D0C };
            }
            0x80122D0C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.r[31] = 0x80122D20;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80123DDC;
                return;
            }
            0x80122D20 => {
                p.cycles += 14;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[8] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[6]);
                p.r[31] = 0x80122D58;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[7]);
                p.pc = 0x80123E1C;
                return;
            }
            0x80122D58 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80122D9C } else { 0x80122D68 };
                if b_taken { return; }
            }
            0x80122D68 => {
                p.cycles += 5;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000303C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80122D7C;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x80122D7C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80122D88;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122630;
                return;
            }
            0x80122D88 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80122DC0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122d9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80122D9C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80122DC0 } else { 0x80122DAC };
            }
            0x80122DAC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.pc = 0x80122DC0;
            }
            0x80122DC0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122DD8 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80122E90 } else { 0x80122DFC };
            }
            0x80122DFC => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.r[31] = 0x80122E10;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80123DB0;
                return;
            }
            0x80122E10 => {
                p.cycles += 14;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[8] = p.r[7].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.pc = if b_taken { 0x80122E4C } else { 0x80122E48 };
            }
            0x80122E48 => {
                p.cycles += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x80122E4C;
            }
            0x80122E4C => {
                p.cycles += 5;
                p.r[4] = p.r[6].wrapping_add(0u32);
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[2] = p.r[2] << 12;
                let b_taken = (p.r[6] as i32) >= 0;
                p.r[5] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = if b_taken { 0x80122E64 } else { 0x80122E60 };
            }
            0x80122E60 => {
                p.cycles += 1;
                p.r[4] = p.r[6].wrapping_add(0x00000FFF);
                p.pc = 0x80122E64;
            }
            0x80122E64 => {
                p.cycles += 5;
                p.r[7] = p.r[8].wrapping_add(0u32);
                p.r[2] = ((p.r[4] as i32) >> 12) as u32;
                p.r[2] = p.r[2] << 12;
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[6] = p.r[6].wrapping_sub(p.r[2]);
                p.pc = if b_taken { 0x80122E7C } else { 0x80122E78 };
            }
            0x80122E78 => {
                p.cycles += 1;
                p.r[7] = p.r[8].wrapping_add(0x00000FFF);
                p.pc = 0x80122E7C;
            }
            0x80122E7C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = ((p.r[7] as i32) >> 12) as u32;
                p.r[7] = p.r[7] << 12;
                p.r[31] = 0x80122E90;
                p.r[7] = p.r[8].wrapping_sub(p.r[7]);
                p.pc = 0x80123E08;
                return;
            }
            0x80122E90 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80122ED4 } else { 0x80122EA0 };
            }
            0x80122EA0 => {
                p.cycles += 5;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000303C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80122EB4;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x80122EB4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80122EC0;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122630;
                return;
            }
            0x80122EC0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80122EF8;
            }
            0x80122ED4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80122EF8 } else { 0x80122EE4 };
            }
            0x80122EE4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.pc = 0x80122EF8;
            }
            0x80122EF8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122F10 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80122FDC } else { 0x80122F34 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122f34(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80122F34 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.r[31] = 0x80122F48;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80123DDC;
                return;
            }
            0x80122F48 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r[29].wrapping_add(0x0000001C);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x80122F5C;
                p.r[7] = p.r[29].wrapping_add(0x00000024);
                p.pc = 0x80123DB0;
                return;
            }
            0x80122F5C => {
                p.cycles += 26;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[9] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[11] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[12] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[7] = p.r[7].wrapping_add(p.r[9]);
                p.r[8] = p.r[8].wrapping_add(p.r[12]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[8]);
                p.r[2] = p.r[2].wrapping_add(p.r[10]);
                p.r[3] = p.r[3].wrapping_add(p.r[11]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80122FC4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.pc = 0x80123E1C;
                return;
            }
            0x80122FC4 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[31] = 0x80122FDC;
                p.pc = 0x80123E08;
                return;
            }
            0x80122FDC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80123020 } else { 0x80122FEC };
            }
            0x80122FEC => {
                p.cycles += 5;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000303C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80123000;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x80123000 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012300C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122630;
                return;
            }
            0x8012300C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80123044;
            }
            0x80123020 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80123044 } else { 0x80123030 };
            }
            0x80123030 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.pc = 0x80123044;
            }
            0x80123044 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012305C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[31] = 0x8012307C;
                p.pc = 0x80123F34;
                return;
            }
            0x8012307C => {
                p.cycles += 6;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801232D4 } else { 0x80123094 };
                if b_taken { return; }
            }
            0x80123094 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x801231A0 } else { 0x801230A4 };
                if b_taken { return; }
            }
            0x801230A4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801230C0 } else { 0x801230B0 };
            }
            0x801230B0 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x801230D4 } else { 0x801230B8 };
            }
            0x801230B8 => {
                p.cycles += 2;
                p.pc = 0x801232D4;
                return;
            }
            0x801230C0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80123210 } else { 0x801230CC };
                if b_taken { return; }
            }
            0x801230CC => {
                p.cycles += 2;
                p.pc = 0x801232D4;
                return;
            }
            0x801230D4 => {
                p.cycles += 9;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x801230FC } else { 0x801230F8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801230f8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801230F8 => {
                p.cycles += 1;
                p.on_break(0x801230F8);
                return;
            }
            0x801230FC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80123114 } else { 0x80123108 };
            }
            0x80123108 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80123114 } else { 0x80123110 };
            }
            0x80123110 => {
                p.cycles += 1;
                p.on_break(0x80123110);
                return;
            }
            0x80123114 => {
                p.cycles += 7;
                p.r[3] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[3] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801232D4 } else { 0x80123130 };
                if b_taken { return; }
            }
            0x80123130 => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80123144;
                p.pc = j_tgt;
                return;
            }
            0x80123144 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801232D4 } else { 0x8012314C };
                if b_taken { return; }
            }
            0x8012314C => {
                p.cycles += 9;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80123174 } else { 0x80123170 };
            }
            0x80123170 => {
                p.cycles += 1;
                p.on_break(0x80123170);
                return;
            }
            0x80123174 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8012318C } else { 0x80123180 };
            }
            0x80123180 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8012318C } else { 0x80123188 };
            }
            0x80123188 => {
                p.cycles += 1;
                p.on_break(0x80123188);
                return;
            }
            0x8012318C => {
                p.cycles += 5;
                p.r[3] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[3] as u8);
                p.pc = 0x80123130;
                if p.cycles >= p.next_event { return; }
            }
            0x801231A0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801231C8 } else { 0x801231B0 };
            }
            0x801231B0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000014));
                let j_tgt = p.r[2];
                p.r[31] = 0x801231C0;
                p.pc = j_tgt;
                return;
            }
            0x801231C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801232D4 } else { 0x801231C8 };
                if b_taken { return; }
            }
            0x801231C8 => {
                p.cycles += 6;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801231E4 } else { 0x801231E0 };
            }
            0x801231E0 => {
                p.cycles += 1;
                p.on_break(0x801231E0);
                return;
            }
            0x801231E4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801231FC } else { 0x801231F0 };
                if b_taken { return; }
            }
            0x801231F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x801231FC } else { 0x801231F8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801231f8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801231F8 => {
                p.cycles += 1;
                p.on_break(0x801231F8);
                return;
            }
            0x801231FC => {
                p.cycles += 5;
                p.r[3] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[3] as u8);
                p.pc = 0x801232D4;
            }
            0x80123210 => {
                p.cycles += 2;
                p.r[31] = 0x80123218;
                p.pc = 0x80138888;
                return;
            }
            0x80123218 => {
                p.cycles += 6;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_div(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x80123234 } else { 0x80123230 };
            }
            0x80123230 => {
                p.cycles += 1;
                p.on_break(0x80123230);
                return;
            }
            0x80123234 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8012324C } else { 0x80123240 };
            }
            0x80123240 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x8012324C } else { 0x80123248 };
            }
            0x80123248 => {
                p.cycles += 1;
                p.on_break(0x80123248);
                return;
            }
            0x8012324C => {
                p.cycles += 7;
                p.r[2] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801232D4 } else { 0x80123268 };
            }
            0x80123268 => {
                p.cycles += 5;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8012327C;
                p.pc = j_tgt;
                return;
            }
            0x8012327C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801232D4 } else { 0x80123284 };
            }
            0x80123284 => {
                p.cycles += 2;
                p.r[31] = 0x8012328C;
                p.pc = 0x80138888;
                return;
            }
            0x8012328C => {
                p.cycles += 6;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_div(p.r[3], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x801232A8 } else { 0x801232A4 };
            }
            0x801232A4 => {
                p.cycles += 1;
                p.on_break(0x801232A4);
                return;
            }
            0x801232A8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801232C0 } else { 0x801232B4 };
            }
            0x801232B4 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x801232C0 } else { 0x801232BC };
            }
            0x801232BC => {
                p.cycles += 1;
                p.on_break(0x801232BC);
                return;
            }
            0x801232C0 => {
                p.cycles += 5;
                p.r[2] = p.hi;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.pc = 0x80123268;
                if p.cycles >= p.next_event { return; }
            }
            0x801232D4 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801232EC => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x0000002C), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012341C } else { 0x8012332C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012332c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012332C => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF4D4));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80123350 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x80123380 } else { 0x80123368 };
            }
            0x80123368 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012338C } else { 0x80123380 };
            }
            0x80123380 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000D70), 0u32);
                p.pc = 0x8012341C;
            }
            0x8012338C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[31] = 0x801233A8;
                p.pc = 0x80123D98;
                return;
            }
            0x801233A8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.w32(p.r[3].wrapping_add(0x00000D70), p.r[2]);
                p.pc = 0x8012341C;
            }
            0x801233BC => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000D5C));
                                p.w32(p.r[3].wrapping_add(0x00000D70), p.r[2]);
                p.pc = 0x8012341C;
            }
            0x801233D8 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000D60));
                                p.w32(p.r[3].wrapping_add(0x00000D70), p.r[2]);
                p.pc = 0x8012341C;
            }
            0x801233F4 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000D64));
                                p.w32(p.r[3].wrapping_add(0x00000D70), p.r[2]);
                p.pc = 0x8012341C;
            }
            0x80123410 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.w32(p.r[2].wrapping_add(0x00000D70), 0u32);
                p.pc = 0x8012341C;
            }
            0x8012341C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123430 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80123444;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80150E00;
                return;
            }
            0x80123444 => {
                p.cycles += 7;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x6;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123460;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x80123460 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80123478 } else { 0x8012346C };
            }
            0x8012346C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80123478;
            }
            0x80123478 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012348C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x8012348C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x80123660 } else { 0x80123498 };
                if b_taken { return; }
            }
            0x80123498 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x2;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801234AC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x801234AC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x9;
                p.pc = if b_taken { 0x80123660 } else { 0x801234B8 };
                if b_taken { return; }
            }
            0x801234B8 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801234CC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801234cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801234CC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x80123660 } else { 0x801234D8 };
                if b_taken { return; }
            }
            0x801234D8 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x1;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801234EC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x801234EC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x80123660 } else { 0x801234F8 };
                if b_taken { return; }
            }
            0x801234F8 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x8;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012350C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x8012350C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80123660 } else { 0x80123518 };
                if b_taken { return; }
            }
            0x80123518 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0xA;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012352C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x8012352C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xE;
                p.pc = if b_taken { 0x80123660 } else { 0x80123538 };
                if b_taken { return; }
            }
            0x80123538 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0xB;
                p.r[5] = p.r[5] ^ 0x1;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.r[31] = 0x80123550;
                p.r[5] = p.r[5] << 1;
                p.pc = 0x80150CFC;
                return;
            }
            0x80123550 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x80123660 } else { 0x8012355C };
                if b_taken { return; }
            }
            0x8012355C => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0xC;
                p.r[5] = p.r[5] ^ 0x1;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.r[31] = 0x80123574;
                p.r[5] = p.r[5] << 1;
                p.pc = 0x80150CFC;
                return;
            }
            0x80123574 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xF;
                p.pc = if b_taken { 0x80123660 } else { 0x80123580 };
                if b_taken { return; }
            }
            0x80123580 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0xD;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123594;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x80123594 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80123660 } else { 0x801235A0 };
                if b_taken { return; }
            }
            0x801235A0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0xE;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801235B4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x801235B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xF;
                p.pc = if b_taken { 0x80123660 } else { 0x801235C0 };
                if b_taken { return; }
            }
            0x801235C0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0xF;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801235D4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x801235D4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x80123660 } else { 0x801235E0 };
                if b_taken { return; }
            }
            0x801235E0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x14;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801235F4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x801235F4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xB;
                p.pc = if b_taken { 0x80123660 } else { 0x80123600 };
                if b_taken { return; }
            }
            0x80123600 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x15;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123614;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123614(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80123614 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80123660 } else { 0x80123620 };
            }
            0x80123620 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x11;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123634;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x80123634 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0xC;
                p.pc = if b_taken { 0x80123660 } else { 0x80123640 };
            }
            0x80123640 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32 | 0x10;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80123654;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80150CFC;
                return;
            }
            0x80123654 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6;
                p.pc = if b_taken { 0x80123664 } else { 0x80123660 };
            }
            0x80123660 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x80123664;
            }
            0x80123664 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80123690 } else { 0x80123674 };
            }
            0x80123674 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80123680;
                p.pc = 0x80123CD8;
                return;
            }
            0x80123680 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x80123690;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x80123690 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801236D0 } else { 0x801236A0 };
            }
            0x801236A0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0u32 | 0x2;
                p.r[31] = 0x801236B0;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801226FC;
                return;
            }
            0x801236B0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x801236BC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122630;
                return;
            }
            0x801236BC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x801236F4;
            }
            0x801236D0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801236F4 } else { 0x801236E0 };
            }
            0x801236E0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.pc = 0x801236F4;
            }
            0x801236F4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123708 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012371C;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80150E00;
                return;
            }
            0x8012371C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80123730;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80150CD8;
                return;
            }
            0x80123730 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80123758 } else { 0x8012373C };
                if b_taken { return; }
            }
            0x8012373C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80123748;
                p.pc = 0x80123CD8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123748(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80123748 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80123774;
            }
            0x80123758 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012379C } else { 0x80123768 };
            }
            0x80123768 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123774;
            }
            0x80123774 => {
                p.cycles += 2;
                p.r[31] = 0x8012377C;
                p.pc = 0x801226FC;
                return;
            }
            0x8012377C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80123788;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122630;
                return;
            }
            0x80123788 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x801237C0;
            }
            0x8012379C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801237C0 } else { 0x801237AC };
            }
            0x801237AC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.pc = 0x801237C0;
            }
            0x801237C0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801237D4 => {
                p.cycles += 18;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF484);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF384);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[7]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012381C => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123828 => {
                p.cycles += 18;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF484);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF394);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[7]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123870 => {
                p.cycles += 14;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF484);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF3A4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801238A8 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[31] = 0x801238C4;
                p.pc = 0x80123D8C;
                return;
            }
            0x801238C4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801238D4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x801238E8;
                p.pc = 0x80123CF4;
                return;
            }
            0x801238E8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801238F8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x8012390C;
                p.pc = 0x80123D44;
                return;
            }
            0x8012390C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012391C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80123938;
                p.pc = 0x80123CCC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123938(p: &mut Psx) {
    match p.pc {
            0x80123938 => {
                p.cycles += 2;
                p.r[31] = 0x80123940;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80123F6C;
                return;
            }
            0x80123940 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8012394C;
                p.r[5] = p.r[16].wrapping_add(0x00000010);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012394C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123960 => {
                p.cycles += 27;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF494);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF3F4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x0000001C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[9]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801239CC => {
                p.cycles += 21;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF494);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF404);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123A20 => {
                p.cycles += 21;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF494);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF414);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123A74 => {
                p.cycles += 21;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF494);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF424);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123AC8 => {
                p.cycles += 21;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF494);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF434);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[4]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123B1C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80123B30;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E8C;
                return;
            }
            0x80123B30 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123B40 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80123B54;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E8C;
                return;
            }
            0x80123B54 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123B64 => {
                p.cycles += 22;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4B4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4A4);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF464);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123BBC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80123C58 } else { 0x80123BDC };
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80123bdc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80123BDC => {
                p.cycles += 17;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[8] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = 0u32 | 0x63;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80123C20;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80123C20 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80123C2C;
                p.pc = 0x80160428;
                return;
            }
            0x80123C2C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80123C58;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80123C58 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123C6C => {
                p.cycles += 5;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A8));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123C80 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123C8C => {
                p.cycles += 5;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000064));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123CA0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000060));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123CAC => {
                p.cycles += 5;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000040));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123CC0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123CCC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123CD8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123CF4 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x80123D18 } else { 0x80123D14 };
            }
            0x80123D14 => {
                p.cycles += 1;
                p.on_break(0x80123D14);
                return;
            }
            0x80123D18 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80123D30 } else { 0x80123D24 };
            }
            0x80123D24 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80123D30 } else { 0x80123D2C };
            }
            0x80123D2C => {
                p.cycles += 1;
                p.on_break(0x80123D2C);
                return;
            }
            0x80123D30 => {
                p.cycles += 5;
                p.r[3] = p.hi;
                                p.w32(p.r[4].wrapping_add(0x00000034), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123D44 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80123D60 } else { 0x80123D5C };
                if b_taken { return; }
            }
            0x80123D5C => {
                p.cycles += 1;
                p.on_break(0x80123D5C);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123d60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80123D60 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80123D78 } else { 0x80123D6C };
            }
            0x80123D6C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80123D78 } else { 0x80123D74 };
            }
            0x80123D74 => {
                p.cycles += 1;
                p.on_break(0x80123D74);
                return;
            }
            0x80123D78 => {
                p.cycles += 5;
                p.r[3] = p.hi;
                                p.w32(p.r[4].wrapping_add(0x00000034), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123D8C => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000034), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123D98 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123DA4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123DB0 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000024));
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123DDC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E08 => {
                p.cycles += 5;
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[6]);
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[7]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E1C => {
                p.cycles += 5;
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[6]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[7]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E30 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E3C => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E48 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = j_tgt;
                return;
            }
            0x80123E5C => {
                p.cycles += 3;
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E68 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E74 => {
                p.cycles += 3;
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E80 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000008)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E8C => {
                p.cycles += 3;
                p.w16(p.r[4].wrapping_add(0x00000008), p.r[5] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123E98 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80123EB8;
                p.r[5] = p.r[5] & 0xFFFF;
                p.pc = 0x80123F58;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80123eb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80123EB8 => {
                p.cycles += 31;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF4C4);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[17] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123F34 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123F40 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123F4C => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123F58 => {
                p.cycles += 5;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[5] as u16);
                p.w32(p.r[2].wrapping_add(0x00000004), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123F6C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80123F78 => {
                p.cycles += 4;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFF0);
                p.r[2] = if p.r[2] < 0x00000180 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFA);
                p.pc = if b_taken { 0x80123FC8 } else { 0x80123F88 };
            }
            0x80123F88 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFF9);
                p.pc = if b_taken { 0x80123FA4 } else { 0x80123F94 };
            }
            0x80123F94 => {
                p.cycles += 4;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF5E4);
                p.r[2] = ((p.r[5] as i32) >> 4) as u32;
                p.pc = 0x80123FBC;
            }
            0x80123FA4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2B1;
                p.pc = if b_taken { 0x80123FCC } else { 0x80123FB0 };
            }
            0x80123FB0 => {
                p.cycles += 3;
                p.r[2] = ((p.r[5] as i32) >> 4) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF624);
                p.pc = 0x80123FBC;
            }
            0x80123FBC => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80123FC8;
            }
            0x80123FC8 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x2B1;
                p.pc = 0x80123FCC;
            }
            0x80123FCC => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 690 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012415C } else { 0x80123FD4 };
                if b_taken { return; }
            }
            0x80123FD4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 518 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124054 } else { 0x80123FDC };
                if b_taken { return; }
            }
            0x80123FDC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 516 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012400C } else { 0x80123FE4 };
                if b_taken { return; }
            }
            0x80123FE4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 500 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124134 } else { 0x80123FEC };
                if b_taken { return; }
            }
            0x80123FEC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[5] as i32) < 511 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012437C } else { 0x80123FF4 };
                if b_taken { return; }
            }
            0x80123FF4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x202;
                p.pc = if b_taken { 0x80124234 } else { 0x80123FFC };
                if b_taken { return; }
            }
            0x80123FFC => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x80124134 } else { 0x80124004 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80124004(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80124004 => {
                p.cycles += 2;
                p.pc = 0x8012437C;
                return;
            }
            0x8012400C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x29D;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 670 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124214 } else { 0x80124018 };
                if b_taken { return; }
            }
            0x80124018 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 521 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124038 } else { 0x80124020 };
            }
            0x80124020 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[5] as i32) < 519 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012437C } else { 0x80124028 };
                if b_taken { return; }
            }
            0x80124028 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80124234 } else { 0x80124030 };
                if b_taken { return; }
            }
            0x80124030 => {
                p.cycles += 2;
                p.pc = 0x8012437C;
                return;
            }
            0x80124038 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2AC;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0x2AE;
                p.pc = if b_taken { 0x8012419C } else { 0x80124044 };
                if b_taken { return; }
            }
            0x80124044 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x801241EC } else { 0x8012404C };
                if b_taken { return; }
            }
            0x8012404C => {
                p.cycles += 2;
                p.pc = 0x8012437C;
                return;
            }
            0x80124054 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xBBD;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 3006 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124324 } else { 0x80124060 };
                if b_taken { return; }
            }
            0x80124060 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x915;
                p.pc = if b_taken { 0x801240AC } else { 0x80124068 };
            }
            0x80124068 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2326 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124114 } else { 0x80124070 };
                if b_taken { return; }
            }
            0x80124070 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2B3;
                p.pc = if b_taken { 0x80124090 } else { 0x80124078 };
            }
            0x80124078 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0x914;
                p.pc = if b_taken { 0x801241C4 } else { 0x80124080 };
                if b_taken { return; }
            }
            0x80124080 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x801240F4 } else { 0x80124088 };
                if b_taken { return; }
            }
            0x80124088 => {
                p.cycles += 2;
                p.pc = 0x8012437C;
                return;
            }
            0x80124090 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xBBB;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0xBBC;
                p.pc = if b_taken { 0x801242D0 } else { 0x8012409C };
                if b_taken { return; }
            }
            0x8012409C => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x80124304 } else { 0x801240A4 };
                if b_taken { return; }
            }
            0x801240A4 => {
                p.cycles += 2;
                p.pc = 0x8012437C;
                return;
            }
            0x801240AC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC80;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 3201 { 1 } else { 0 };
                p.pc = if b_taken { 0x80124364 } else { 0x801240B8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

