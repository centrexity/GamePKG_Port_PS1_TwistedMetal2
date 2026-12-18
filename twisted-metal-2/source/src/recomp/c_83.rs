// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80156860 {
        if v_pc >= 0x8015558C && v_pc <= 0x8015580C { f_8015558c(p); return; }
        if v_pc >= 0x80155834 && v_pc <= 0x80155AD4 { f_80155834(p); return; }
        if v_pc >= 0x80155ADC && v_pc <= 0x80155B90 { f_80155adc(p); return; }
        if v_pc >= 0x80155C50 && v_pc <= 0x80155EF8 { f_80155c50(p); return; }
        if v_pc >= 0x80155F18 && v_pc <= 0x801561A8 { f_80155f18(p); return; }
        if v_pc >= 0x801561B8 && v_pc <= 0x80156344 { f_801561b8(p); return; }
        if v_pc >= 0x80156370 && v_pc <= 0x80156578 { f_80156370(p); return; }
        if v_pc >= 0x8015659C && v_pc <= 0x8015683C { f_8015659c(p); return; }
    } else {
        if v_pc >= 0x80156860 && v_pc <= 0x80156974 { f_80156860(p); return; }
        if v_pc >= 0x8015697C && v_pc <= 0x80156ABC { f_8015697c(p); return; }
        if v_pc >= 0x80156AC4 && v_pc <= 0x80156BD0 { f_80156ac4(p); return; }
        if v_pc >= 0x80156BD4 && v_pc <= 0x80156E08 { f_80156bd4(p); return; }
        if v_pc >= 0x80156E20 && v_pc <= 0x80156F30 { f_80156e20(p); return; }
        if v_pc >= 0x80156F40 && v_pc <= 0x80157088 { f_80156f40(p); return; }
        if v_pc >= 0x8015709C && v_pc <= 0x801571D8 { f_8015709c(p); return; }
        if v_pc >= 0x801571E0 && v_pc <= 0x801572C0 { f_801571e0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8015558c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015558C => {
                p.cycles += 4;
                p.r[3] = p.r[4] & 0xFFFF;
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801555B8 } else { 0x8015559C };
            }
            0x8015559C => {
                p.cycles += 7;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFEC10));
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000000), 0u32 as u16);
                p.pc = 0x801555BC;
            }
            0x801555B8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801555BC;
            }
            0x801555BC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801555C4 => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC4C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801555FC => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC4C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80155634 => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC50));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015566C => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC44));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801556A4 => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC44));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801556DC => {
                p.cycles += 14;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC48));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80155714 => {
                p.cycles += 22;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000074C));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC54));
                                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000074C));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC58));
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015576C => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00001120);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00001110);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = 0x80155794;
            }
            0x80155794 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801557DC } else { 0x801557A4 };
            }
            0x801557A4 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801557D0 } else { 0x801557CC };
            }
            0x801557CC => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.pc = 0x801557D0;
            }
            0x801557D0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x801557DC;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80155B30;
                return;
            }
            0x801557DC => {
                p.cycles += 5;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80155794 } else { 0x801557F0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801557F0 => {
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
            0x8015580C => {
                p.cycles += 10;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[8] = 0u32 | 0x1;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000DDC);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00001120);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00001118);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00001110);
                p.pc = 0x80155834;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155834(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80155834 => {
                p.cycles += 11;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[6].wrapping_add(0x00000000), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80155834 } else { 0x80155860 };
                if p.cycles >= p.next_event { return; }
            }
            0x80155860 => {
                p.cycles += 10;
                p.w32(p.r[28].wrapping_add(0x00000738), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB94C), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB948), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB944), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000414), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80155888 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.r[30] = p.r[6].wrapping_add(0u32);
                p.r[2] = if (p.r[30] as i32) < 2 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.pc = if b_taken { 0x801558E0 } else { 0x801558C8 };
            }
            0x801558C8 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000010E0);
                p.r[31] = 0x801558D8;
                p.pc = 0x801388A8;
                return;
            }
            0x801558D8 => {
                p.cycles += 2;
                p.pc = 0x80155AFC;
                return;
            }
            0x801558E0 => {
                p.cycles += 36;
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[3] = p.r[30] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[23]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001118);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[23] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[2] = p.r[2] << 5;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[16]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[20] = p.r32(p.r[1].wrapping_add(0xFFFFEC5C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[21] = p.r32(p.r[1].wrapping_add(0xFFFFEC60));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[1].wrapping_add(0xFFFFEC64));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[19] = p.r32(p.r[1].wrapping_add(0xFFFFEC68));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[17] = p.r32(p.r[1].wrapping_add(0xFFFFEC54));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[22] = p.r32(p.r[1].wrapping_add(0xFFFFEC58));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80155970;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80143DA4;
                return;
            }
            0x80155970 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0x000000EC);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80155988;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80143E64;
                return;
            }
            0x80155988 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x280;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x00000090);
                p.pc = if b_taken { 0x801559BC } else { 0x80155994 };
            }
            0x80155994 => {
                p.cycles += 5;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x801559A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80143DA4;
                return;
            }
            0x801559A8 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000006C);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x280;
                p.pc = 0x801559E0;
            }
            0x801559BC => {
                p.cycles += 5;
                p.r[5] = p.r[18].wrapping_add(p.r[17]);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x801559D0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80143DA4;
                return;
            }
            0x801559D0 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x0000006C);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801559E0;
            }
            0x801559E0 => {
                p.cycles += 2;
                p.r[31] = 0x801559E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80143E64;
                return;
            }
            0x801559E8 => {
                p.cycles += 8;
                p.r[2] = p.r[23] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFEC4C));
                p.r[31] = 0x80155A08;
                p.pc = 0x8014A274;
                return;
            }
            0x80155A08 => {
                p.cycles += 7;
                p.r[4] = p.r[20] >> 31;
                p.r[4] = p.r[20].wrapping_add(p.r[4]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[5] = p.r[21] >> 31;
                p.r[5] = p.r[21].wrapping_add(p.r[5]);
                p.r[31] = 0x80155A24;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.pc = 0x8014A25C;
                return;
            }
            0x80155A24 => {
                p.cycles += 33;
                p.r[2] = 0u32 | 0x1;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFB944);
                p.w8(p.r[16].wrapping_add(0x00000028), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x000000A8), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000026), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x000000A6), 0u32 as u8);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w8(p.r[16].wrapping_add(0x00000029), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB948));
                                p.w8(p.r[16].wrapping_add(0x0000002A), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB94C));
                                p.w8(p.r[16].wrapping_add(0x0000002B), p.r[2] as u8);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w8(p.r[16].wrapping_add(0x000000A9), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB948));
                                p.w8(p.r[16].wrapping_add(0x000000AA), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB94C));
                                p.w8(p.r[16].wrapping_add(0x000000AB), p.r[2] as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000738));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80155AB4 } else { 0x80155AA8 };
            }
            0x80155AA8 => {
                p.cycles += 2;
                p.r[31] = 0x80155AB0;
                p.pc = 0x8014952C;
                return;
            }
            0x80155AB0 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000738), p.r[2]);
                p.pc = 0x80155AB4;
            }
            0x80155AB4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[3] = p.r[30] << 2;
                p.r[16] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80155AE0 } else { 0x80155AD4 };
                if b_taken { return; }
            }
            0x80155AD4 => {
                p.cycles += 2;
                p.r[31] = 0x80155ADC;
                p.pc = 0x8014952C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155adc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80155ADC => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80155AE0;
            }
            0x80155AE0 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000738));
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80155AFC;
                p.pc = 0x80155B30;
                return;
            }
            0x80155AFC => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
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
            0x80155B30 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[4]);
                p.r[16] = p.r[16] << 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFEC44);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[31] = 0x80155B74;
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8014A274;
                return;
            }
            0x80155B74 => {
                p.cycles += 7;
                p.r[2] = p.r[17] >> 31;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[17] as i32) >> 1) as u32;
                p.r[2] = p.r[18] >> 31;
                p.r[18] = p.r[18].wrapping_add(p.r[2]);
                p.r[31] = 0x80155B90;
                p.r[5] = ((p.r[18] as i32) >> 1) as u32;
                p.pc = 0x8014A25C;
                return;
            }
            0x80155B90 => {
                p.cycles += 48;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFEC24);
                p.w16(p.r[3].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002C)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFEC2E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002A)) as u32;
                p.r[19] = p.r[19] << 2;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFEC32), p.r[2] as u16);
                p.r[6] = 0x801A0000;
                p.r[6] = p.r[6].wrapping_add(0x00005188);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[4]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[5]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000014));
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[6].wrapping_add(0x00000010), p.r[4]);
                p.w32(p.r[6].wrapping_add(0x00000014), p.r[5]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000018));
                p.r[4] = p.r32(p.r[3].wrapping_add(0x0000001C));
                p.w32(p.r[6].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[6].wrapping_add(0x0000001C), p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[19] = p.r[19].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000030)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000040), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000032)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000034)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000038)) as u32;
                p.pc = 0x80155C50;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155c50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80155C50 => {
                p.cycles += 87;
                                p.w16(p.r[3].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000003A)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000003C)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000042)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000004A), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000044)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000054), 0u32);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000058), 0u32);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000005C), 0u32);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000060), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004A)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000066), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000004C)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000050)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000062), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000052)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000068), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000054)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000006E), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000058)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000064), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005A)) as u32;
                                p.w16(p.r[3].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005C)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000070), p.r[2] as u16);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000074), 0u32);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000078), 0u32);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000007C), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[28].wrapping_add(0x00000410), p.r[2]);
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
            0x80155DAC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000410));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80155DB8 => {
                p.cycles += 20;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFD8);
                p.op_mult(p.r[2], p.r[3]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x80180000;
                p.r[19] = p.r[19].wrapping_add(0x00001120);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0x00001110);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[28].wrapping_add(0x00000410), p.r[4]);
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 1) as u32;
                p.r[17] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x80155E08;
            }
            0x80155E08 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80155E24 } else { 0x80155E18 };
            }
            0x80155E18 => {
                p.cycles += 2;
                p.r[31] = 0x80155E20;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80155B30;
                return;
            }
            0x80155E20 => {
                p.cycles += 1;
                p.w32(p.r[19].wrapping_add(0x00000000), p.r[17]);
                p.pc = 0x80155E24;
            }
            0x80155E24 => {
                p.cycles += 5;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80155E08 } else { 0x80155E38 };
                if p.cycles >= p.next_event { return; }
            }
            0x80155E38 => {
                p.cycles += 16;
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC44));
                                p.w32(p.r[28].wrapping_add(0x00000410), p.r[2]);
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
            0x80155E78 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80155E80 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF30);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[16]);
                p.r[16] = p.r[22] << 2;
                p.w32(p.r[29].wrapping_add(0x000000C4), p.r[21]);
                p.r[21] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000000CC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[17]);
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80155F68 } else { 0x80155EC8 };
                if b_taken { return; }
            }
            0x80155EC8 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000073C));
                p.r[6] = 0u32 | 0x3;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80155EE0;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.pc = 0x801566C4;
                return;
            }
            0x80155EE0 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000073C));
                p.r[6] = 0u32 | 0x3;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x80155EF8;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x801566C4;
                return;
            }
            0x80155EF8 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000073C));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000010));
                p.r[6] = 0u32 | 0x3;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80155F18;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.pc = 0x801566C4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80155f18(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80155F18 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000073C));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000010));
                p.r[6] = 0u32 | 0x3;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x80155F38;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x801566C4;
                return;
            }
            0x80155F38 => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000740));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000740));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFC8);
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.pc = 0x80155F68;
            }
            0x80155F68 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[16] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x80155F80;
                p.r[20] = p.r[16].wrapping_add(0x00000080);
                p.pc = 0x801495F8;
                return;
            }
            0x80155F80 => {
                p.cycles += 4;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0x000000A0);
                p.r[31] = 0x80155F90;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x801409D4;
                return;
            }
            0x80155F90 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x80155FA4;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x80155FA4 => {
                p.cycles += 35;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFFEC6C)) as u32;
                p.r[17] = 0x801A0000;
                p.r[17] = p.r[17].wrapping_add(0x00005188);
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFFEC70)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005192), p.r[2] as u16);
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0xFFFFEC6E)) as u32;
                p.r[1] = 0x801A0000;
                p.w16(p.r[1].wrapping_add(0x00005196), p.r[2] as u16);
                p.r[31] = 0x80156030;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80140410;
                return;
            }
            0x80156030 => {
                p.cycles += 2;
                p.r[31] = 0x80156038;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801404A0;
                return;
            }
            0x80156038 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80156044;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80149970;
                return;
            }
            0x80156044 => {
                p.cycles += 2;
                p.r[31] = 0x8015604C;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80140410;
                return;
            }
            0x8015604C => {
                p.cycles += 2;
                p.r[31] = 0x80156054;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801404A0;
                return;
            }
            0x80156054 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[18] = p.r[19].wrapping_add(0x00000020);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80156068;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80149970;
                return;
            }
            0x80156068 => {
                p.cycles += 17;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r[29].wrapping_add(0x000000A0);
                p.r[6] = p.r[29].wrapping_add(0x00000090);
                p.r[31] = 0x801560AC;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x801560AC => {
                p.cycles += 23;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000018), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[17] = p.r[19].wrapping_add(0x00000014);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0x00000034);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x0000001C), p.r[2]);
                p.r[31] = 0x80156108;
                p.pc = 0x8015424C;
                return;
            }
            0x80156108 => {
                p.cycles += 9;
                p.r[4] = p.r[22] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[22]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x000051A8);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8015612C;
                p.r[6] = 0u32 | 0x3;
                p.pc = 0x801566C4;
                return;
            }
            0x8015612C => {
                p.cycles += 7;
                p.r[2] = p.r[22] << 5;
                p.r[4] = 0x801A0000;
                p.r[4] = p.r[4].wrapping_add(0x000051C0);
                p.r[4] = p.r[2].wrapping_add(p.r[4]);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80156148;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x801566C4;
                return;
            }
            0x80156148 => {
                p.cycles += 15;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000068), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000006C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000084), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000088), 0u32);
                p.r[31] = 0x80156184;
                p.w32(p.r[29].wrapping_add(0x0000008C), 0u32);
                p.pc = 0x80140984;
                return;
            }
            0x80156184 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[17] = p.r[29].wrapping_add(0x00000030);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80156198;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80140984;
                return;
            }
            0x80156198 => {
                p.cycles += 2;
                p.r[31] = 0x801561A0;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80140410;
                return;
            }
            0x801561A0 => {
                p.cycles += 2;
                p.r[31] = 0x801561A8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801404A0;
                return;
            }
            0x801561A8 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000040);
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.r[31] = 0x801561B8;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80149970;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801561b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801561B8 => {
                p.cycles += 2;
                p.r[31] = 0x801561C0;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80140410;
                return;
            }
            0x801561C0 => {
                p.cycles += 2;
                p.r[31] = 0x801561C8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801404A0;
                return;
            }
            0x801561C8 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.r[16] = p.r[29].wrapping_add(0x00000070);
                p.r[31] = 0x801561D8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80149970;
                return;
            }
            0x801561D8 => {
                p.cycles += 2;
                p.r[31] = 0x801561E0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80140410;
                return;
            }
            0x801561E0 => {
                p.cycles += 2;
                p.r[31] = 0x801561E8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801404A0;
                return;
            }
            0x801561E8 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x801561F4;
                p.r[5] = p.r[19].wrapping_add(0x00000040);
                p.pc = 0x80149970;
                return;
            }
            0x801561F4 => {
                p.cycles += 2;
                p.r[31] = 0x801561FC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80140410;
                return;
            }
            0x801561FC => {
                p.cycles += 2;
                p.r[31] = 0x80156204;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801404A0;
                return;
            }
            0x80156204 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80156210;
                p.r[5] = p.r[19].wrapping_add(0x00000060);
                p.pc = 0x80149970;
                return;
            }
            0x80156210 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFEC4C));
                p.r[31] = 0x80156238;
                p.pc = 0x8014A274;
                return;
            }
            0x80156238 => {
                p.cycles += 21;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFEC5C));
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFFEC60));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[2] = p.r[5] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x8015628C;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.pc = 0x8014A25C;
                return;
            }
            0x8015628C => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000CC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000C4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[29] = p.r[29].wrapping_add(0x000000D0);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801562B8 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801562D4 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[3] = p.r[5] << 2;
                p.pc = if b_taken { 0x8015630C } else { 0x801562DC };
            }
            0x801562DC => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015630C } else { 0x801562F8 };
            }
            0x801562F8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000010), p.r[4]);
                p.pc = 0x8015633C;
            }
            0x8015630C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015633C } else { 0x8015632C };
            }
            0x8015632C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000738));
                                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8015633C;
            }
            0x8015633C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156344 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32 | 0xFFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000408), p.r[16]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[17]);
                p.w32(p.r[28].wrapping_add(0x00000414), p.r[5]);
                p.r[31] = 0x80156370;
                p.pc = 0x8014952C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156370(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80156370 => {
                p.cycles += 6;
                p.w32(p.r[28].wrapping_add(0x0000040C), p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[17]);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000040C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x80156388;
                p.pc = 0x801495A8;
                return;
            }
            0x80156388 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801563A0 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000DDC);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801563BC => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000DDC);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015640C } else { 0x801563DC };
            }
            0x801563DC => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x8015640C;
            }
            0x8015640C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156414 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0x8;
                p.r[31] = 0x8015643C;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.pc = 0x80138878;
                return;
            }
            0x8015643C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015644C => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.pc = j_tgt;
                return;
            }
            0x80156468 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x00000080);
                p.pc = j_tgt;
                return;
            }
            0x80156484 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x801564AC;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x801564AC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801564BC => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.pc = j_tgt;
                return;
            }
            0x801564D8 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[5] = p.r[5] << 2;
                p.r[4] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156518 } else { 0x80156504 };
            }
            0x80156504 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x8;
                p.r[31] = 0x80156518;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.pc = 0x80138878;
                return;
            }
            0x80156518 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156528 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[5] = p.r[5] << 2;
                p.r[4] = p.r[5].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156568 } else { 0x80156554 };
            }
            0x80156554 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x80156568;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x80156568 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156578 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001110);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015659c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015659C => {
                p.cycles += 11;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00001118);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00001110);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB944), p.r[4]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB948), p.r[5]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB94C), p.r[6]);
                p.pc = 0x801565C8;
            }
            0x801565C8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801565F8 } else { 0x801565D8 };
            }
            0x801565D8 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000000));
                                p.w8(p.r[2].wrapping_add(0x00000029), p.r[4] as u8);
                p.w8(p.r[2].wrapping_add(0x0000002A), p.r[5] as u8);
                p.w8(p.r[2].wrapping_add(0x0000002B), p.r[6] as u8);
                p.w8(p.r[2].wrapping_add(0x000000A9), p.r[4] as u8);
                p.w8(p.r[2].wrapping_add(0x000000AA), p.r[5] as u8);
                p.w8(p.r[2].wrapping_add(0x000000AB), p.r[6] as u8);
                p.pc = 0x801565F8;
            }
            0x801565F8 => {
                p.cycles += 5;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801565C8 } else { 0x8015660C };
                if p.cycles >= p.next_event { return; }
            }
            0x8015660C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156614 => {
                p.cycles += 32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC5C));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEC60));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156694 => {
                p.cycles += 7;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x000051A8);
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x801566B0 => {
                p.cycles += 5;
                p.r[4] = p.r[4] << 5;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0x000051C0);
                let j_tgt = p.r[31];
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x801566C4 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[6] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801566EC } else { 0x801566D0 };
            }
            0x801566D0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801566D0 } else { 0x801566EC };
                if p.cycles >= p.next_event { return; }
            }
            0x801566EC => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801566F8 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00001110);
                p.r[2] = p.r[19] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[20] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x80156738;
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.pc = 0x801495F8;
                return;
            }
            0x80156738 => {
                p.cycles += 4;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[17].wrapping_add(0x00000014), 0u32);
                let b_taken = p.r[16] != 0u32;
                p.r[3] = 0u32 | 0x1000;
                p.pc = if b_taken { 0x80156780 } else { 0x80156748 };
            }
            0x80156748 => {
                p.cycles += 14;
                p.r[2] = 0u32.wrapping_add(0xFFFFF000);
                p.w32(p.r[17].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000001C), p.r[18]);
                p.w16(p.r[17].wrapping_add(0x00000020), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000024), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000028), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000002A), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000002C), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000002E), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000030), p.r[3] as u16);
                p.pc = 0x801567B0;
            }
            0x80156780 => {
                p.cycles += 12;
                p.r[2] = 0u32.wrapping_add(0xFFFFF000);
                p.w16(p.r[17].wrapping_add(0x00000020), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000024), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000002C), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000002E), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000030), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[17].wrapping_add(0x0000001C), 0u32);
                p.pc = 0x801567B0;
            }
            0x801567B0 => {
                p.cycles += 2;
                p.r[31] = 0x801567B8;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8014A274;
                return;
            }
            0x801567B8 => {
                p.cycles += 25;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00001120);
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFFEC5C));
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFFEC60));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[2] = p.r[5] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x8015681C;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.pc = 0x8014A25C;
                return;
            }
            0x8015681C => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x00000040);
                p.r[5] = p.r[20].wrapping_add(0x00000040);
                p.r[31] = 0x8015682C;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x801566C4;
                return;
            }
            0x8015682C => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x00000060);
                p.r[5] = p.r[20].wrapping_add(0x00000060);
                p.r[31] = 0x8015683C;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x801566C4;
                return;
            }
            0x8015683C => {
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156860(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80156860 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000414));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8015686C => {
                p.cycles += 2;
                p.pc = 0x80156884;
            }
            0x80156874 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80156884;
            }
            0x80156884 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156874 } else { 0x80156898 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156898 => {
                p.cycles += 2;
                p.pc = 0x801568B0;
            }
            0x801568A0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x801568B0;
            }
            0x801568B0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801568DC } else { 0x801568C4 };
            }
            0x801568C4 => {
                p.cycles += 2;
                p.pc = 0x801568A0;
                if p.cycles >= p.next_event { return; }
            }
            0x801568CC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x801568DC;
            }
            0x801568DC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801568CC } else { 0x801568F0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801568F0 => {
                p.cycles += 2;
                p.pc = 0x80156908;
            }
            0x801568F8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80156908;
            }
            0x80156908 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156934 } else { 0x8015691C };
            }
            0x8015691C => {
                p.cycles += 2;
                p.pc = 0x801568F8;
                if p.cycles >= p.next_event { return; }
            }
            0x80156924 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x80156934;
            }
            0x80156934 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156924 } else { 0x80156948 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156948 => {
                p.cycles += 2;
                p.pc = 0x80156960;
            }
            0x80156950 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x80156960;
            }
            0x80156960 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80156950 } else { 0x80156974 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156974 => {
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

pub fn f_8015697c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015697C => {
                p.cycles += 2;
                p.pc = 0x80156994;
            }
            0x80156984 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x80156994;
            }
            0x80156994 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156984 } else { 0x801569B0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801569B0 => {
                p.cycles += 2;
                p.pc = 0x801569C8;
            }
            0x801569B8 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x801569C8;
            }
            0x801569C8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801569FC } else { 0x801569E4 };
            }
            0x801569E4 => {
                p.cycles += 2;
                p.pc = 0x801569B8;
                if p.cycles >= p.next_event { return; }
            }
            0x801569EC => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[4].wrapping_add(0x00000002), p.r[2] as u16);
                p.pc = 0x801569FC;
            }
            0x801569FC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801569EC } else { 0x80156A18 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156A18 => {
                p.cycles += 2;
                p.pc = 0x80156A30;
            }
            0x80156A20 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[4].wrapping_add(0x00000002), p.r[2] as u16);
                p.pc = 0x80156A30;
            }
            0x80156A30 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156A64 } else { 0x80156A4C };
            }
            0x80156A4C => {
                p.cycles += 2;
                p.pc = 0x80156A20;
                if p.cycles >= p.next_event { return; }
            }
            0x80156A54 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x80156A64;
            }
            0x80156A64 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156A54 } else { 0x80156A80 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156A80 => {
                p.cycles += 2;
                p.pc = 0x80156A98;
            }
            0x80156A88 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[4].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x80156A98;
            }
            0x80156A98 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80156A88 } else { 0x80156AB4 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156AB4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156ABC => {
                p.cycles += 2;
                p.pc = 0x80156AD4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156ac4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80156AC4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80156AD4;
            }
            0x80156AD4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156AC4 } else { 0x80156AE8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156AE8 => {
                p.cycles += 2;
                p.pc = 0x80156B00;
            }
            0x80156AF0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80156B00;
            }
            0x80156B00 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80156AF0 } else { 0x80156B14 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156B14 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156B1C => {
                p.cycles += 2;
                p.pc = 0x80156B34;
            }
            0x80156B24 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF000);
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x80156B34;
            }
            0x80156B34 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156B24 } else { 0x80156B50 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156B50 => {
                p.cycles += 2;
                p.pc = 0x80156B68;
            }
            0x80156B58 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00001000);
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x80156B68;
            }
            0x80156B68 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -2048 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80156B58 } else { 0x80156B84 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156B84 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156B8C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < -1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = if b_taken { 0x80156BB8 } else { 0x80156BA4 };
            }
            0x80156BA4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[16] as i32) < 1025 { 1 } else { 0 };
                p.pc = if b_taken { 0x80156BBC } else { 0x80156BB0 };
            }
            0x80156BB0 => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF000);
                p.pc = 0x80156BD4;
                return;
            }
            0x80156BB8 => {
                p.cycles += 1;
                p.r[2] = if (p.r[16] as i32) < 1025 { 1 } else { 0 };
                p.pc = 0x80156BBC;
            }
            0x80156BBC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[16], p.r[6]);
                p.pc = if b_taken { 0x80156BD8 } else { 0x80156BC4 };
                if b_taken { return; }
            }
            0x80156BC4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < -1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80156BD8 } else { 0x80156BD0 };
                if b_taken { return; }
            }
            0x80156BD0 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00001000);
                p.pc = 0x80156BD4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156bd4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80156BD4 => {
                p.cycles += 1;
                p.op_mult(p.r[16], p.r[6]);
                p.pc = 0x80156BD8;
            }
            0x80156BD8 => {
                p.cycles += 15;
                p.r[3] = p.lo;
                p.r[2] = 0u32 | 0x64;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = 0x51EB0000;
                p.r[8] = p.lo;
                p.r[2] = p.r[2] | 0x851F;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x80156C14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8015532C;
                return;
            }
            0x80156C14 => {
                p.cycles += 17;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[16]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = 0x88880000;
                p.r[2] = p.r[2] | 0x8889;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.hi;
                p.r[2] = p.r[7].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[31] = 0x80156C58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x80156C58 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156C70 => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.op_mult(p.r[17], p.r[6]);
                p.r[4] = p.lo;
                p.r[2] = 0u32 | 0x64;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = 0x51EB0000;
                p.r[8] = p.lo;
                p.r[3] = p.r[3] | 0x851F;
                p.r[2] = p.r[4].wrapping_add(p.r[8]);
                p.op_mult(p.r[2], p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[16] = ((p.r[7] as i32) >> 5) as u32;
                p.r[31] = 0x80156CC0;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.pc = 0x8015532C;
                return;
            }
            0x80156CC0 => {
                p.cycles += 18;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.op_mult(p.r[16], p.r[2]);
                p.r[16] = p.lo;
                p.r[2] = 0x88880000;
                p.r[2] = p.r[2] | 0x8889;
                p.op_mult(p.r[16], p.r[2]);
                p.r[7] = p.hi;
                p.r[2] = p.r[7].wrapping_add(p.r[16]);
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[16] = ((p.r[16] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156D08 => {
                p.cycles += 30;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0u32 | 0x7F;
                p.r[2] = 0u32 | 0x18;
                p.w32(p.r[28].wrapping_add(0x00000470), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000460), p.r[2]);
                p.r[2] = 0u32 | 0x2D;
                p.w32(p.r[28].wrapping_add(0x0000045C), p.r[2]);
                p.r[2] = 0u32 | 0x63;
                p.w32(p.r[28].wrapping_add(0x00000434), p.r[2]);
                p.r[2] = 0u32 | 0x80;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000458), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000454), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000044C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000448), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000440), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x0000043C), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000042C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000428), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000041C), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000418), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000468), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000430), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000424), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000420), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000450), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000444), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000438), p.r[3]);
                p.r[31] = 0x80156D80;
                p.pc = 0x8015700C;
                return;
            }
            0x80156D80 => {
                p.cycles += 3;
                p.r[4] = p.r8(p.r[28].wrapping_add(0x00000460)) as u32;
                p.r[31] = 0x80156D8C;
                p.pc = 0x801583C8;
                return;
            }
            0x80156D8C => {
                p.cycles += 2;
                p.r[31] = 0x80156D94;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D640;
                return;
            }
            0x80156D94 => {
                p.cycles += 2;
                p.r[31] = 0x80156D9C;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80157DD4;
                return;
            }
            0x80156D9C => {
                p.cycles += 2;
                p.r[31] = 0x80156DA4;
                p.pc = 0x80157380;
                return;
            }
            0x80156DA4 => {
                p.cycles += 3;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000458)) as i16 as i32) as u32;
                p.r[31] = 0x80156DB0;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80156EA8;
                return;
            }
            0x80156DB0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000474));
                p.r[31] = 0x80156DBC;
                p.pc = 0x80156E08;
                return;
            }
            0x80156DBC => {
                p.cycles += 2;
                p.r[31] = 0x80156DC4;
                p.pc = 0x801583B8;
                return;
            }
            0x80156DC4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000045C));
                p.r[31] = 0x80156DD0;
                p.pc = 0x8015D5F0;
                return;
            }
            0x80156DD0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156DE0 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80156DF0;
                p.pc = 0x80157F48;
                return;
            }
            0x80156DF0 => {
                p.cycles += 2;
                p.r[31] = 0x80156DF8;
                p.pc = 0x8015704C;
                return;
            }
            0x80156DF8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80156E08 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[31] = 0x80156E20;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8015D7F8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156e20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80156E20 => {
                p.cycles += 5;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.r[3] = 0u32 | 0x81;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80156E38 } else { 0x80156E34 };
            }
            0x80156E34 => {
                p.cycles += 1;
                p.on_break(0x80156E34);
                return;
            }
            0x80156E38 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80156E50 } else { 0x80156E44 };
            }
            0x80156E44 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80156E50 } else { 0x80156E4C };
            }
            0x80156E4C => {
                p.cycles += 1;
                p.on_break(0x80156E4C);
                return;
            }
            0x80156E50 => {
                p.cycles += 8;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80156E74 } else { 0x80156E70 };
            }
            0x80156E70 => {
                p.cycles += 1;
                p.on_break(0x80156E70);
                return;
            }
            0x80156E74 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80156E8C } else { 0x80156E80 };
            }
            0x80156E80 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80156E8C } else { 0x80156E88 };
            }
            0x80156E88 => {
                p.cycles += 1;
                p.on_break(0x80156E88);
                return;
            }
            0x80156E8C => {
                p.cycles += 7;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.pc = j_tgt;
                return;
            }
            0x80156EA8 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.r[2] = 0u32 | 0x3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 7;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x80156EE8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801482CC;
                return;
            }
            0x80156EE8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                p.pc = j_tgt;
                return;
            }
            0x80156EF8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[31] = 0x80156F0C;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801452F0;
                return;
            }
            0x80156F0C => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x80156F24 } else { 0x80156F14 };
            }
            0x80156F14 => {
                p.cycles += 2;
                p.r[31] = 0x80156F1C;
                p.pc = 0x8015D408;
                return;
            }
            0x80156F1C => {
                p.cycles += 2;
                p.r[6] = 0x1F800000;
                p.pc = 0x80156F30;
            }
            0x80156F24 => {
                p.cycles += 2;
                p.r[31] = 0x80156F2C;
                p.pc = 0x8015D4A4;
                return;
            }
            0x80156F2C => {
                p.cycles += 1;
                p.r[6] = 0x1F800000;
                p.pc = 0x80156F30;
            }
            0x80156F30 => {
                p.cycles += 4;
                p.r[6] = p.r[6] | 0x1C00;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF004);
                p.pc = 0x80156F40;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80156f40(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80156F40 => {
                p.cycles += 2;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80156F48;
            }
            0x80156F48 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = if (p.r[5] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80156F48 } else { 0x80156F64 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156F64 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80156F40 } else { 0x80156F74 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156F74 => {
                p.cycles += 5;
                p.r[6] = 0x1F800000;
                p.r[6] = p.r[6] | 0x1D80;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF014);
                p.pc = 0x80156F88;
            }
            0x80156F88 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.w16(p.r[6].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = if (p.r[4] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80156F88 } else { 0x80156FA4 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156FA4 => {
                p.cycles += 2;
                p.r[31] = 0x80156FAC;
                p.r[4] = 0u32 | 0x18;
                p.pc = 0x8015A560;
                return;
            }
            0x80156FAC => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80200000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFA444);
                p.pc = 0x80156FB8;
            }
            0x80156FB8 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0xF;
                p.r[2] = p.r[3].wrapping_add(0x0000003C);
                p.pc = 0x80156FC0;
            }
            0x80156FC0 => {
                p.cycles += 4;
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.pc = if b_taken { 0x80156FC0 } else { 0x80156FD0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156FD0 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 32 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000040);
                p.pc = if b_taken { 0x80156FB8 } else { 0x80156FE0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80156FE0 => {
                p.cycles += 11;
                p.r[2] = 0u32 | 0x3C;
                p.r[1] = 0x80200000;
                p.w32(p.r[1].wrapping_add(0xFFFF8AA0), p.r[2]);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0x00002D48), 0u32);
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015700C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015701C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80156EF8;
                return;
            }
            0x8015701C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015702C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015703C;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80156EF8;
                return;
            }
            0x8015703C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015704C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8015705C;
                p.pc = 0x8015D428;
                return;
            }
            0x8015705C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x8015706C => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF040));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80157088 } else { 0x80157080 };
            }
            0x80157080 => {
                p.cycles += 2;
                let j_tgt = p.r[2];
                p.r[31] = 0x80157088;
                p.pc = j_tgt;
                return;
            }
            0x80157088 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF03C));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8015709C;
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015709c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8015709C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801570AC => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF048));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x801570D4 } else { 0x801570C0 };
            }
            0x801570C0 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF048), p.r[2]);
                p.pc = 0x801570EC;
            }
            0x801570D4 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFF03C));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF048), 0u32);
                let j_tgt = p.r[2];
                p.r[31] = 0x801570EC;
                p.pc = j_tgt;
                return;
            }
            0x801570EC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801570FC => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = 0x80157114;
            }
            0x80157114 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 3000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = if b_taken { 0x80157114 } else { 0x80157120 };
                if p.cycles >= p.next_event { return; }
            }
            0x80157120 => {
                p.cycles += 16;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF044);
                p.w8(p.r[5].wrapping_add(0x00000000), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0xFFFFF045), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF040), 0u32);
                p.r[2] = 0u32 | 0x6;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0xFFFFF046), p.r[2] as u8);
                p.r[17] = 0xF2000000;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFF034));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[17] = p.r[17] | 0x2;
                p.pc = if b_taken { 0x801571D8 } else { 0x80157160 };
            }
            0x80157160 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8015717C } else { 0x8015716C };
            }
            0x8015716C => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0xFF;
                p.pc = if b_taken { 0x80157198 } else { 0x80157174 };
            }
            0x80157174 => {
                p.cycles += 2;
                p.pc = 0x801571E0;
                return;
            }
            0x8015717C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x801571D0 } else { 0x80157188 };
            }
            0x80157188 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x801571A8 } else { 0x80157190 };
            }
            0x80157190 => {
                p.cycles += 2;
                p.pc = 0x801571E0;
                return;
            }
            0x80157198 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0xFFFFF046), p.r[2] as u8);
                p.pc = 0x8015736C;
                return;
            }
            0x801571A8 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w8(p.r[1].wrapping_add(0xFFFFF046), 0u32 as u8);
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801571C0 } else { 0x801571B8 };
            }
            0x801571B8 => {
                p.cycles += 2;
                p.w8(p.r[5].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x8015728C;
                return;
            }
            0x801571C0 => {
                p.cycles += 4;
                p.r[17] = 0xF2000000;
                p.r[17] = p.r[17] | 0x3;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8015728C;
                return;
            }
            0x801571D0 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x89D0;
                p.pc = 0x8015728C;
                return;
            }
            0x801571D8 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x44E8;
                p.pc = 0x8015728C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801571e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801571E0 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF038);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8015736C } else { 0x801571F8 };
                if b_taken { return; }
            }
            0x801571F8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[4].wrapping_add(0xFFFFFFFC));
                                p.r[2] = if (p.r[3] as i32) < 70 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00200000;
                p.pc = if b_taken { 0x80157250 } else { 0x8015720C };
            }
            0x8015720C => {
                p.cycles += 4;
                p.r[2] = p.r[2] | 0x4CC0;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80157220 } else { 0x8015721C };
            }
            0x8015721C => {
                p.cycles += 1;
                p.on_break(0x8015721C);
                return;
            }
            0x80157220 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80157238 } else { 0x8015722C };
            }
            0x8015722C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80157238 } else { 0x80157234 };
            }
            0x80157234 => {
                p.cycles += 1;
                p.on_break(0x80157234);
                return;
            }
            0x80157238 => {
                p.cycles += 6;
                p.r[2] = p.lo;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x0000000D)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[3] as u8);
                p.pc = 0x80157284;
            }
            0x80157250 => {
                p.cycles += 5;
                p.r[2] = 0x00400000;
                p.r[2] = p.r[2] | 0x9980;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80157268 } else { 0x80157264 };
            }
            0x80157264 => {
                p.cycles += 1;
                p.on_break(0x80157264);
                return;
            }
            0x80157268 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80157280 } else { 0x80157274 };
            }
            0x80157274 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80157280 } else { 0x8015727C };
            }
            0x8015727C => {
                p.cycles += 1;
                p.on_break(0x8015727C);
                return;
            }
            0x80157280 => {
                p.cycles += 1;
                p.r[2] = p.lo;
                p.pc = 0x80157284;
            }
            0x80157284 => {
                p.cycles += 2;
                                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015728C;
            }
            0x8015728C => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFF044)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801572C0 } else { 0x801572A0 };
            }
            0x801572A0 => {
                p.cycles += 2;
                p.r[31] = 0x801572A8;
                p.pc = 0x80145E80;
                return;
            }
            0x801572A8 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFF03C));
                p.r[31] = 0x801572B8;
                p.pc = 0x80145380;
                return;
            }
            0x801572B8 => {
                p.cycles += 2;
                p.pc = 0x80157364;
                return;
            }
            0x801572C0 => {
                p.cycles += 2;
                p.r[31] = 0x801572C8;
                p.pc = 0x80145E80;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

