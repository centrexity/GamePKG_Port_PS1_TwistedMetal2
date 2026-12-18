// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F1048 {
        if v_pc >= 0x800F0448 && v_pc <= 0x800F057C { f_800f0448(p); return; }
        if v_pc >= 0x800F0580 && v_pc <= 0x800F06B8 { f_800f0580(p); return; }
        if v_pc >= 0x800F06C0 && v_pc <= 0x800F0794 { f_800f06c0(p); return; }
        if v_pc >= 0x800F07A0 && v_pc <= 0x800F089C { f_800f07a0(p); return; }
        if v_pc >= 0x800F08A4 && v_pc <= 0x800F0B3C { f_800f08a4(p); return; }
        if v_pc >= 0x800F0B54 && v_pc <= 0x800F0CBC { f_800f0b54(p); return; }
        if v_pc >= 0x800F0CD0 && v_pc <= 0x800F0E58 { f_800f0cd0(p); return; }
        if v_pc >= 0x800F0E68 && v_pc <= 0x800F1038 { f_800f0e68(p); return; }
    } else {
        if v_pc >= 0x800F1048 && v_pc <= 0x800F1178 { f_800f1048(p); return; }
        if v_pc >= 0x800F1190 && v_pc <= 0x800F1284 { f_800f1190(p); return; }
        if v_pc >= 0x800F129C && v_pc <= 0x800F1430 { f_800f129c(p); return; }
        if v_pc >= 0x800F143C && v_pc <= 0x800F1548 { f_800f143c(p); return; }
        if v_pc >= 0x800F155C && v_pc <= 0x800F17CC { f_800f155c(p); return; }
        if v_pc >= 0x800F17DC && v_pc <= 0x800F198C { f_800f17dc(p); return; }
        if v_pc >= 0x800F1994 && v_pc <= 0x800F1B04 { f_800f1994(p); return; }
        if v_pc >= 0x800F1B0C && v_pc <= 0x800F1C80 { f_800f1b0c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800f0448(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F0448 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[7].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x800F0450 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x800F0478;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80129AF8;
                return;
            }
            0x800F0478 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x800F07E0 } else { 0x800F0484 };
                if b_taken { return; }
            }
            0x800F0484 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[17].wrapping_add(0x000005A4);
                p.pc = if b_taken { 0x800F0494 } else { 0x800F048C };
            }
            0x800F048C => {
                p.cycles += 2;
                p.r[19] = p.r[17].wrapping_add(0x000006DC);
                p.pc = 0x800F049C;
            }
            0x800F0494 => {
                p.cycles += 2;
                p.r[16] = p.r[17].wrapping_add(0x000005E4);
                p.r[19] = p.r[17].wrapping_add(0x0000071C);
                p.pc = 0x800F049C;
            }
            0x800F049C => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[18].wrapping_add(0xFFFFFFEF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                p.pc = if b_taken { 0x800F06A8 } else { 0x800F04BC };
                if b_taken { return; }
            }
            0x800F04BC => {
                p.cycles += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[17] = p.r[2] << 2;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000020));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000024));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[3].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F04F0;
                p.r[5] = p.r[2].wrapping_sub(p.r[5]);
                p.pc = 0x800F0804;
                return;
            }
            0x800F04F0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F051C } else { 0x800F04FC };
            }
            0x800F04FC => {
                p.cycles += 2;
                p.r[31] = 0x800F0504;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.pc = 0x800F08A4;
                return;
            }
            0x800F0504 => {
                p.cycles += 2;
                p.r[31] = 0x800F050C;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.pc = 0x800F08A4;
                return;
            }
            0x800F050C => {
                p.cycles += 2;
                p.r[31] = 0x800F0514;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.pc = 0x800F08A4;
                return;
            }
            0x800F0514 => {
                p.cycles += 2;
                p.pc = 0x800F0698;
                return;
            }
            0x800F051C => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000058));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[3].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F0548;
                p.r[5] = p.r[2].wrapping_sub(p.r[5]);
                p.pc = 0x800F0804;
                return;
            }
            0x800F0548 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0564 } else { 0x800F0554 };
            }
            0x800F0554 => {
                p.cycles += 2;
                p.r[31] = 0x800F055C;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.pc = 0x800F08A4;
                return;
            }
            0x800F055C => {
                p.cycles += 2;
                p.r[2] = p.r[18] << 1;
                p.pc = 0x800F0580;
                return;
            }
            0x800F0564 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                p.pc = if b_taken { 0x800F0580 } else { 0x800F0574 };
                if b_taken { return; }
            }
            0x800F0574 => {
                p.cycles += 2;
                p.r[31] = 0x800F057C;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.pc = 0x800F08EC;
                return;
            }
            0x800F057C => {
                p.cycles += 1;
                p.r[2] = p.r[18] << 1;
                p.pc = 0x800F0580;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0580(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F0580 => {
                p.cycles += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000009C));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A0));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F05B4;
                p.r[5] = p.r[3].wrapping_sub(p.r[5]);
                p.pc = 0x800F0804;
                return;
            }
            0x800F05B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F05D0 } else { 0x800F05C0 };
            }
            0x800F05C0 => {
                p.cycles += 2;
                p.r[31] = 0x800F05C8;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.pc = 0x800F08A4;
                return;
            }
            0x800F05C8 => {
                p.cycles += 2;
                p.r[2] = p.r[18] << 1;
                p.pc = 0x800F05EC;
            }
            0x800F05D0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000069)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                p.pc = if b_taken { 0x800F05EC } else { 0x800F05E0 };
            }
            0x800F05E0 => {
                p.cycles += 2;
                p.r[31] = 0x800F05E8;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.pc = 0x800F08EC;
                return;
            }
            0x800F05E8 => {
                p.cycles += 1;
                p.r[2] = p.r[18] << 1;
                p.pc = 0x800F05EC;
            }
            0x800F05EC => {
                p.cycles += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000E4));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000E8));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F0620;
                p.r[5] = p.r[3].wrapping_sub(p.r[5]);
                p.pc = 0x800F0804;
                return;
            }
            0x800F0620 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F063C } else { 0x800F062C };
            }
            0x800F062C => {
                p.cycles += 2;
                p.r[31] = 0x800F0634;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.pc = 0x800F08A4;
                return;
            }
            0x800F0634 => {
                p.cycles += 2;
                p.r[2] = p.r[18] << 1;
                p.pc = 0x800F0658;
            }
            0x800F063C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] << 1;
                p.pc = if b_taken { 0x800F0658 } else { 0x800F064C };
            }
            0x800F064C => {
                p.cycles += 2;
                p.r[31] = 0x800F0654;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.pc = 0x800F08EC;
                return;
            }
            0x800F0654 => {
                p.cycles += 1;
                p.r[2] = p.r[18] << 1;
                p.pc = 0x800F0658;
            }
            0x800F0658 => {
                p.cycles += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 2;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000012C));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000130));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.r[31] = 0x800F068C;
                p.r[5] = p.r[3].wrapping_sub(p.r[5]);
                p.pc = 0x800F0804;
                return;
            }
            0x800F068C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F06F0 } else { 0x800F0698 };
                if b_taken { return; }
            }
            0x800F0698 => {
                p.cycles += 2;
                p.r[31] = 0x800F06A0;
                p.r[4] = p.r[16].wrapping_add(0x000000F0);
                p.pc = 0x800F08A4;
                return;
            }
            0x800F06A0 => {
                p.cycles += 2;
                p.pc = 0x800F0708;
                return;
            }
            0x800F06A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F06C0 } else { 0x800F06B8 };
                if b_taken { return; }
            }
            0x800F06B8 => {
                p.cycles += 2;
                p.r[31] = 0x800F06C0;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.pc = 0x800F08EC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f06c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F06C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000069)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F06D8 } else { 0x800F06D0 };
            }
            0x800F06D0 => {
                p.cycles += 2;
                p.r[31] = 0x800F06D8;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.pc = 0x800F08EC;
                return;
            }
            0x800F06D8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F06F0 } else { 0x800F06E8 };
            }
            0x800F06E8 => {
                p.cycles += 2;
                p.r[31] = 0x800F06F0;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.pc = 0x800F08EC;
                return;
            }
            0x800F06F0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0708 } else { 0x800F0700 };
            }
            0x800F0700 => {
                p.cycles += 2;
                p.r[31] = 0x800F0708;
                p.r[4] = p.r[16].wrapping_add(0x000000F0);
                p.pc = 0x800F08EC;
                return;
            }
            0x800F0708 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0748 } else { 0x800F0718 };
            }
            0x800F0718 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000069)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0748 } else { 0x800F0728 };
            }
            0x800F0728 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0748 } else { 0x800F0738 };
            }
            0x800F0738 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F07E0 } else { 0x800F0748 };
                if b_taken { return; }
            }
            0x800F0748 => {
                p.cycles += 2;
                p.r[31] = 0x800F0750;
                p.pc = 0x800D1C18;
                return;
            }
            0x800F0750 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800F0768 } else { 0x800F0758 };
            }
            0x800F0758 => {
                p.cycles += 2;
                p.r[31] = 0x800F0760;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x800F0760 => {
                p.cycles += 2;
                p.pc = 0x800F0770;
            }
            0x800F0768 => {
                p.cycles += 2;
                p.r[31] = 0x800F0770;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800F0770 => {
                p.cycles += 2;
                p.r[31] = 0x800F0778;
                p.pc = 0x80155370;
                return;
            }
            0x800F0778 => {
                p.cycles += 2;
                p.r[31] = 0x800F0780;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D3B34;
                return;
            }
            0x800F0780 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x800F07A0 } else { 0x800F078C };
                if b_taken { return; }
            }
            0x800F078C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x23;
                p.pc = if b_taken { 0x800F07A0 } else { 0x800F0794 };
                if b_taken { return; }
            }
            0x800F0794 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800F07D8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f07a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F07A0 => {
                p.cycles += 2;
                p.r[31] = 0x800F07A8;
                p.pc = 0x80155370;
                return;
            }
            0x800F07A8 => {
                p.cycles += 2;
                p.r[31] = 0x800F07B0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D3B34;
                return;
            }
            0x800F07B0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F07E0 } else { 0x800F07BC };
            }
            0x800F07BC => {
                p.cycles += 2;
                p.r[31] = 0x800F07C4;
                p.pc = 0x800D3590;
                return;
            }
            0x800F07C4 => {
                p.cycles += 2;
                p.r[31] = 0x800F07CC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800F07CC => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x23;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800F07D8;
            }
            0x800F07D8 => {
                p.cycles += 2;
                p.r[31] = 0x800F07E0;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800F07E0 => {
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
            0x800F0804 => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFF0F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F0824 } else { 0x800F0814 };
            }
            0x800F0814 => {
                p.cycles += 4;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFF0F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0898 } else { 0x800F0824 };
            }
            0x800F0824 => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFCF);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFCF);
                p.pc = if b_taken { 0x800F0840 } else { 0x800F0834 };
            }
            0x800F0834 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0898 } else { 0x800F0840 };
            }
            0x800F0840 => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFE4F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFCF);
                p.pc = if b_taken { 0x800F085C } else { 0x800F0850 };
            }
            0x800F0850 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0898 } else { 0x800F085C };
            }
            0x800F085C => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFCF);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFE4F);
                p.pc = if b_taken { 0x800F0878 } else { 0x800F086C };
            }
            0x800F086C => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0898 } else { 0x800F0878 };
            }
            0x800F0878 => {
                p.cycles += 4;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFE4F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F089C } else { 0x800F0888 };
            }
            0x800F0888 => {
                p.cycles += 4;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFE4F);
                p.r[2] = if p.r[2] < 0x0000005F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F089C } else { 0x800F0898 };
            }
            0x800F0898 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800F089C;
            }
            0x800F089C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f08a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F08A4 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0x140;
                p.r[6] = 0u32 | 0x5C;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F08CC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80156C70;
                return;
            }
            0x800F08CC => {
                p.cycles += 8;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000009), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F08EC => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x800F0900;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800F0900 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F0930 } else { 0x800F0928 };
            }
            0x800F0928 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x00000018), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000009), 0u32 as u8);
                p.pc = 0x800F0930;
            }
            0x800F0930 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F0944 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF80);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[30]);
                p.r[30] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.pc = if b_taken { 0x800F099C } else { 0x800F0980 };
            }
            0x800F0980 => {
                p.cycles += 7;
                p.r[18] = p.r[22].wrapping_add(0x000006DC);
                p.r[19] = p.r[22].wrapping_add(0x0000014C);
                p.r[17] = p.r[22].wrapping_add(0x000005A4);
                p.r[21] = p.r[22].wrapping_add(0x0000009C);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000090));
                p.pc = 0x800F09B4;
            }
            0x800F099C => {
                p.cycles += 6;
                p.r[18] = p.r[22].wrapping_add(0x0000071C);
                p.r[19] = p.r[22].wrapping_add(0x000004FC);
                p.r[17] = p.r[22].wrapping_add(0x000005E4);
                p.r[21] = p.r[22].wrapping_add(0x0000006C);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000030));
                p.pc = 0x800F09B4;
            }
            0x800F09B4 => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000002E)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000003A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0A1C } else { 0x800F0A04 };
            }
            0x800F0A04 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000003E)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[3]);
                p.pc = 0x800F0A1C;
            }
            0x800F0A1C => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000076)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000007A)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000082)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000078)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0A84 } else { 0x800F0A6C };
            }
            0x800F0A6C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000086)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[3]);
                p.pc = 0x800F0A84;
            }
            0x800F0A84 => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BE)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C2)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x000000CA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C0)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0AEC } else { 0x800F0AD4 };
            }
            0x800F0AD4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000CE)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[3]);
                p.pc = 0x800F0AEC;
            }
            0x800F0AEC => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000106)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000010A)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000112)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000108)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0B54 } else { 0x800F0B3C };
                if b_taken { return; }
            }
            0x800F0B3C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000116)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[3]);
                p.pc = 0x800F0B54;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0b54(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F0B54 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0B78 } else { 0x800F0B6C };
            }
            0x800F0B6C => {
                p.cycles += 3;
                p.r[20] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.pc = 0x800F0B7C;
            }
            0x800F0B78 => {
                p.cycles += 1;
                p.r[20] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.pc = 0x800F0B7C;
            }
            0x800F0B7C => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F0BA0 } else { 0x800F0B9C };
            }
            0x800F0B9C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                p.pc = 0x800F0BA0;
            }
            0x800F0BA0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[16] = p.r[20].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F0C10 } else { 0x800F0BB8 };
            }
            0x800F0BB8 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x0000001F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0C24 } else { 0x800F0BD0 };
            }
            0x800F0BD0 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000003A)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000030)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000002E), p.r[4] as u16);
                p.r[31] = 0x800F0BF8;
                p.pc = 0x8015531C;
                return;
            }
            0x800F0BF8 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000002A)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[3] as u16);
                p.pc = 0x800F0C24;
            }
            0x800F0C10 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0C24 } else { 0x800F0C20 };
            }
            0x800F0C20 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000001F), 0u32 as u8);
                p.pc = 0x800F0C24;
            }
            0x800F0C24 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A4));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F0C90 } else { 0x800F0C38 };
            }
            0x800F0C38 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x00000067), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0CA4 } else { 0x800F0C50 };
            }
            0x800F0C50 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000007A)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000082)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000078)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000076), p.r[4] as u16);
                p.r[31] = 0x800F0C78;
                p.pc = 0x8015531C;
                return;
            }
            0x800F0C78 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000072)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000072), p.r[3] as u16);
                p.pc = 0x800F0CA4;
            }
            0x800F0C90 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0CA4 } else { 0x800F0CA0 };
            }
            0x800F0CA0 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000067), 0u32 as u8);
                p.pc = 0x800F0CA4;
            }
            0x800F0CA4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F0CBC } else { 0x800F0CB8 };
            }
            0x800F0CB8 => {
                p.cycles += 1;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.pc = 0x800F0CBC;
            }
            0x800F0CBC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F0CD4 } else { 0x800F0CD0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0cd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F0CD0 => {
                p.cycles += 1;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.pc = 0x800F0CD4;
            }
            0x800F0CD4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F0CF8 } else { 0x800F0CF4 };
            }
            0x800F0CF4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000007);
                p.pc = 0x800F0CF8;
            }
            0x800F0CF8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[16] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F0D68 } else { 0x800F0D10 };
            }
            0x800F0D10 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x000000AF), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0D7C } else { 0x800F0D28 };
            }
            0x800F0D28 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000C2)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x000000CA)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000C0)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000000BE), p.r[4] as u16);
                p.r[31] = 0x800F0D50;
                p.pc = 0x8015531C;
                return;
            }
            0x800F0D50 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000000BA)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000000BA), p.r[3] as u16);
                p.pc = 0x800F0D7C;
            }
            0x800F0D68 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0D7C } else { 0x800F0D78 };
            }
            0x800F0D78 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x000000AF), 0u32 as u8);
                p.pc = 0x800F0D7C;
            }
            0x800F0D7C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F0DE8 } else { 0x800F0D90 };
            }
            0x800F0D90 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x000000F7), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0DFC } else { 0x800F0DA8 };
            }
            0x800F0DA8 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000010A)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000112)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000108)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000106), p.r[4] as u16);
                p.r[31] = 0x800F0DD0;
                p.pc = 0x8015531C;
                return;
            }
            0x800F0DD0 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000102)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000102), p.r[3] as u16);
                p.pc = 0x800F0DFC;
            }
            0x800F0DE8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0DFC } else { 0x800F0DF8 };
            }
            0x800F0DF8 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x000000F7), 0u32 as u8);
                p.pc = 0x800F0DFC;
            }
            0x800F0DFC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0F80 } else { 0x800F0E0C };
                if b_taken { return; }
            }
            0x800F0E0C => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x800F0E4C } else { 0x800F0E28 };
            }
            0x800F0E28 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFE);
                p.pc = if b_taken { 0x800F0E58 } else { 0x800F0E4C };
            }
            0x800F0E4C => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x800F0E58;
            }
            0x800F0E58 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000067)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0E8C } else { 0x800F0E68 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f0e68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F0E68 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F0EA4 } else { 0x800F0E8C };
            }
            0x800F0E8C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r[2].wrapping_add(0x00000002);
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.pc = 0x800F0EA4;
            }
            0x800F0EA4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000AF)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0ECC } else { 0x800F0EB4 };
            }
            0x800F0EB4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFE);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.pc = 0x800F0ECC;
            }
            0x800F0ECC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0EF4 } else { 0x800F0EDC };
            }
            0x800F0EDC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r[2].wrapping_add(0x00000002);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFE);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.pc = 0x800F0EF4;
            }
            0x800F0EF4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F0F14 } else { 0x800F0F04 };
            }
            0x800F0F04 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F0F80 } else { 0x800F0F14 };
            }
            0x800F0F14 => {
                p.cycles += 8;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800F0F34;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x800F0F34 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800F0F44;
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.pc = 0x80154118;
                return;
            }
            0x800F0F44 => {
                p.cycles += 15;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x800F0F80;
            }
            0x800F0F80 => {
                p.cycles += 22;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[4].wrapping_sub(p.r[7]);
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r[4] >> 31;
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[4] as i32) >> 1) as u32;
                p.op_mult(p.r[16], p.r[16]);
                p.r[7] = p.lo;
                p.r[31] = 0x800F0FD8;
                p.r[4] = p.r[3].wrapping_sub(p.r[7]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800F0FD8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800F0FE4;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800F0FE4 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F1004 } else { 0x800F1000 };
            }
            0x800F1000 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F1004;
            }
            0x800F1004 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F101C } else { 0x800F1010 };
            }
            0x800F1010 => {
                p.cycles += 3;
                p.r[23] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.pc = 0x800F1038;
            }
            0x800F101C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F1038 } else { 0x800F1034 };
            }
            0x800F1034 => {
                p.cycles += 1;
                p.r[23] = 0u32.wrapping_sub(p.r[23]);
                p.pc = 0x800F1038;
            }
            0x800F1038 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800F1120 } else { 0x800F1048 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1048(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F1048 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000015)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1120 } else { 0x800F1058 };
            }
            0x800F1058 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1120 } else { 0x800F1074 };
            }
            0x800F1074 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000088)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1120 } else { 0x800F1090 };
            }
            0x800F1090 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000D0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1120 } else { 0x800F10AC };
            }
            0x800F10AC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000118)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1120 } else { 0x800F10C8 };
            }
            0x800F10C8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000BC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F10E4 } else { 0x800F10E0 };
            }
            0x800F10E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F10E4;
            }
            0x800F10E4 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800F1120 } else { 0x800F10F0 };
            }
            0x800F10F0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F110C } else { 0x800F1108 };
            }
            0x800F1108 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F110C;
            }
            0x800F110C => {
                p.cycles += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F1124 } else { 0x800F1120 };
            }
            0x800F1120 => {
                p.cycles += 1;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x800F1124;
            }
            0x800F1124 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F1144 } else { 0x800F1134 };
            }
            0x800F1134 => {
                p.cycles += 2;
                p.r[31] = 0x800F113C;
                p.r[5] = p.r[30] & 0xFF;
                p.pc = 0x800F2778;
                return;
            }
            0x800F113C => {
                p.cycles += 2;
                p.pc = 0x800F1360;
                return;
            }
            0x800F1144 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1360 } else { 0x800F1154 };
                if b_taken { return; }
            }
            0x800F1154 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x800F1360 } else { 0x800F1164 };
                if b_taken { return; }
            }
            0x800F1164 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1178 } else { 0x800F116C };
            }
            0x800F116C => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x00000030), p.r[5]);
                p.pc = 0x800F11F0;
                return;
            }
            0x800F1178 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F1194 } else { 0x800F1190 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1190(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F1190 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F1194;
            }
            0x800F1194 => {
                p.cycles += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800F11DC } else { 0x800F11A8 };
            }
            0x800F11A8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F11C4 } else { 0x800F11C0 };
            }
            0x800F11C0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F11C4;
            }
            0x800F11C4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F11DC } else { 0x800F11D0 };
            }
            0x800F11D0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x800F11E4;
            }
            0x800F11DC => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x800F11E4;
            }
            0x800F11E4 => {
                p.cycles += 2;
                p.r[31] = 0x800F11EC;
                p.pc = 0x80156B8C;
                return;
            }
            0x800F11EC => {
                p.cycles += 1;
                p.w32(p.r[18].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x800F11F0;
            }
            0x800F11F0 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F120C } else { 0x800F1208 };
            }
            0x800F1208 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F120C;
            }
            0x800F120C => {
                p.cycles += 10;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_div(p.r[3], p.r[23]);
                let b_taken = p.r[23] != 0u32;
                p.pc = if b_taken { 0x800F1238 } else { 0x800F1234 };
            }
            0x800F1234 => {
                p.cycles += 1;
                p.on_break(0x800F1234);
                return;
            }
            0x800F1238 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[23] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F1250 } else { 0x800F1244 };
            }
            0x800F1244 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F1250 } else { 0x800F124C };
            }
            0x800F124C => {
                p.cycles += 1;
                p.on_break(0x800F124C);
                return;
            }
            0x800F1250 => {
                p.cycles += 7;
                p.r[3] = p.lo;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[4] = 0u32 | 0x355;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1280 } else { 0x800F126C };
            }
            0x800F126C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1284 } else { 0x800F1280 };
            }
            0x800F1280 => {
                p.cycles += 1;
                p.w32(p.r[18].wrapping_add(0x00000030), p.r[4]);
                p.pc = 0x800F1284;
            }
            0x800F1284 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000D0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F12A0 } else { 0x800F129C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f129c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F129C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F12A0;
            }
            0x800F12A0 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F1360 } else { 0x800F12AC };
            }
            0x800F12AC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1360 } else { 0x800F12BC };
            }
            0x800F12BC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1360 } else { 0x800F12CC };
            }
            0x800F12CC => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = 0u32.wrapping_sub(p.r[2]);
                p.pc = if b_taken { 0x800F1318 } else { 0x800F12F0 };
            }
            0x800F12F0 => {
                p.cycles += 10;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[21].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800F1358;
            }
            0x800F1318 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F1360 } else { 0x800F1334 };
            }
            0x800F1334 => {
                p.cycles += 9;
                p.w8(p.r[21].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800F1358;
            }
            0x800F1358 => {
                p.cycles += 2;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.w16(p.r[19].wrapping_add(0x00000020), 0u32 as u16);
                p.pc = 0x800F1360;
            }
            0x800F1360 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F1380 } else { 0x800F1370 };
            }
            0x800F1370 => {
                p.cycles += 2;
                p.r[31] = 0x800F1378;
                p.r[5] = p.r[30] & 0xFF;
                p.pc = 0x800F2DF4;
                return;
            }
            0x800F1378 => {
                p.cycles += 2;
                p.pc = 0x800F1560;
                return;
            }
            0x800F1380 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F13BC } else { 0x800F1390 };
            }
            0x800F1390 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F13BC } else { 0x800F13A0 };
            }
            0x800F13A0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x800F13B0;
                p.r[6] = 0u32 | 0x62;
                p.pc = 0x80156B8C;
                return;
            }
            0x800F13B0 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x800F1560;
                return;
            }
            0x800F13BC => {
                p.cycles += 22;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[4].wrapping_sub(p.r[7]);
                p.r[5] = p.r[5].wrapping_sub(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r[4] >> 31;
                p.r[3] = p.lo;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[4] as i32) >> 1) as u32;
                p.op_mult(p.r[16], p.r[16]);
                p.r[7] = p.lo;
                p.r[31] = 0x800F1414;
                p.r[4] = p.r[3].wrapping_sub(p.r[7]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800F1414 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800F1420;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800F1420 => {
                p.cycles += 4;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F143C } else { 0x800F1430 };
                if b_taken { return; }
            }
            0x800F1430 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[5]);
                p.pc = 0x800F14B4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f143c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F143C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F1458 } else { 0x800F1454 };
            }
            0x800F1454 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F1458;
            }
            0x800F1458 => {
                p.cycles += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800F14A0 } else { 0x800F146C };
            }
            0x800F146C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F1488 } else { 0x800F1484 };
            }
            0x800F1484 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800F1488;
            }
            0x800F1488 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F14A0 } else { 0x800F1494 };
            }
            0x800F1494 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x800F14A8;
            }
            0x800F14A0 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x800F14A8;
            }
            0x800F14A8 => {
                p.cycles += 2;
                p.r[31] = 0x800F14B0;
                p.pc = 0x80156B8C;
                return;
            }
            0x800F14B0 => {
                p.cycles += 1;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x800F14B4;
            }
            0x800F14B4 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800F14D0 } else { 0x800F14CC };
            }
            0x800F14CC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800F14D0;
            }
            0x800F14D0 => {
                p.cycles += 10;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_div(p.r[3], p.r[23]);
                let b_taken = p.r[23] != 0u32;
                p.pc = if b_taken { 0x800F14FC } else { 0x800F14F8 };
            }
            0x800F14F8 => {
                p.cycles += 1;
                p.on_break(0x800F14F8);
                return;
            }
            0x800F14FC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[23] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F1514 } else { 0x800F1508 };
            }
            0x800F1508 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800F1514 } else { 0x800F1510 };
            }
            0x800F1510 => {
                p.cycles += 1;
                p.on_break(0x800F1510);
                return;
            }
            0x800F1514 => {
                p.cycles += 10;
                p.r[3] = p.lo;
                p.r[2] = 0u32 | 0x355;
                p.r[4] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[2] = p.r[4] >> 31;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800F1548 } else { 0x800F153C };
            }
            0x800F153C => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[2]);
                p.pc = 0x800F1560;
                return;
            }
            0x800F1548 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1560 } else { 0x800F155C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f155c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F155C => {
                p.cycles += 1;
                p.w32(p.r[18].wrapping_add(0x0000002C), p.r[4]);
                p.pc = 0x800F1560;
            }
            0x800F1560 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800F1588 } else { 0x800F1584 };
            }
            0x800F1584 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x800F1588;
            }
            0x800F1588 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x800F159C;
                p.r[5] = p.r[30] & 0xFF;
                p.pc = 0x800F15D0;
                return;
            }
            0x800F159C => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000080);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800F15D0 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.pc = if b_taken { 0x800F1634 } else { 0x800F1608 };
            }
            0x800F1608 => {
                p.cycles += 11;
                p.r[21] = p.r[22].wrapping_add(0x000005A4);
                p.r[8] = p.r[22].wrapping_add(0x00000114);
                p.r[30] = p.r[22].wrapping_add(0x0000014C);
                p.r[23] = p.r[22].wrapping_add(0x000006DC);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[8] = p.r[22].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000090));
                p.r[2] = p.r[5] & 0xFF;
                p.pc = 0x800F165C;
            }
            0x800F1634 => {
                p.cycles += 10;
                p.r[21] = p.r[22].wrapping_add(0x000005E4);
                p.r[8] = p.r[22].wrapping_add(0x0000009C);
                p.r[30] = p.r[22].wrapping_add(0x000004FC);
                p.r[23] = p.r[22].wrapping_add(0x0000071C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[8] = p.r[22].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000030));
                p.r[2] = p.r[5] & 0xFF;
                p.pc = 0x800F165C;
            }
            0x800F165C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F16B4 } else { 0x800F1664 };
            }
            0x800F1664 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x00000018);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F1678;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F1BEC;
                return;
            }
            0x800F1678 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x00000060);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F168C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F1BEC;
                return;
            }
            0x800F168C => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x000000A8);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F16A0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F1BEC;
                return;
            }
            0x800F16A0 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x000000F0);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F16B4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F1BEC;
                return;
            }
            0x800F16B4 => {
                p.cycles += 30;
                p.r[19] = p.r16(p.r[21].wrapping_add(0x0000003A)) as u32;
                p.r[16] = p.r16(p.r[21].wrapping_add(0x00000082)) as u32;
                p.r[18] = p.r16(p.r[21].wrapping_add(0x000000CA)) as u32;
                p.r[17] = p.r16(p.r[21].wrapping_add(0x00000112)) as u32;
                p.r[3] = p.r16(p.r[30].wrapping_add(0x0000004A)) as u32;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x0000004A)) as u32;
                p.r[19] = p.r[19] << 16;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[19] = ((p.r[19] as i32) >> 16) as u32;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[18] = p.r[18] << 16;
                p.r[18] = ((p.r[18] as i32) >> 16) as u32;
                p.r[17] = p.r[17] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[2] = p.r[18].wrapping_sub(p.r[19]);
                p.r[3] = p.r[17].wrapping_sub(p.r[16]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[20] = ((p.r[2] as i32) >> 1) as u32;
                p.op_mult(p.r[20], p.r[20]);
                p.r[3] = p.lo;
                p.r[31] = 0x800F172C;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800F172C => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x800F1738;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800F1738 => {
                p.cycles += 21;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.w16(p.r[8].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[3] = p.r16(p.r[30].wrapping_add(0x00000048)) as u32;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000048)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[16] = p.r[16].wrapping_sub(p.r[19]);
                p.r[17] = p.r[17].wrapping_sub(p.r[18]);
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[2] = p.r[16] >> 31;
                p.r[3] = p.lo;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[20] = ((p.r[16] as i32) >> 1) as u32;
                p.op_mult(p.r[20], p.r[20]);
                p.r[9] = p.lo;
                p.r[31] = 0x800F178C;
                p.r[4] = p.r[3].wrapping_sub(p.r[9]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800F178C => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x800F1798;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800F1798 => {
                p.cycles += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.w16(p.r[8].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1850 } else { 0x800F17BC };
                if b_taken { return; }
            }
            0x800F17BC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1850 } else { 0x800F17CC };
                if b_taken { return; }
            }
            0x800F17CC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000069)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1850 } else { 0x800F17DC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f17dc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F17DC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x000000B1)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1850 } else { 0x800F17EC };
            }
            0x800F17EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x000000F9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1850 } else { 0x800F17FC };
            }
            0x800F17FC => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x00000018);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F1810;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F1FA8;
                return;
            }
            0x800F1810 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x00000060);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F1824;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F1FA8;
                return;
            }
            0x800F1824 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x000000A8);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F1838;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F1FA8;
                return;
            }
            0x800F1838 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[30].wrapping_add(0x00000034)) as u32;
                p.r[4] = p.r[21].wrapping_add(0x000000F0);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F184C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800F1FA8;
                return;
            }
            0x800F184C => {
                p.cycles += 1;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.pc = 0x800F1850;
            }
            0x800F1850 => {
                p.cycles += 5;
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000001B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1BB8 } else { 0x800F1864 };
                if b_taken { return; }
            }
            0x800F1864 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1BB8 } else { 0x800F1874 };
                if b_taken { return; }
            }
            0x800F1874 => {
                p.cycles += 14;
                p.w8(p.r[8].wrapping_add(0x0000001B), 0u32 as u8);
                p.r[3] = p.r16(p.r[21].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r32(p.r[21].wrapping_add(0x0000005C));
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000008A)) as u32;
                p.r[5] = p.r32(p.r[21].wrapping_add(0x000000A4));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[17] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F18C0 } else { 0x800F18AC };
            }
            0x800F18AC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000008A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F18C0;
            }
            0x800F18C0 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x000000D2)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000EC));
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F18F8 } else { 0x800F18E4 };
            }
            0x800F18E4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x000000D2)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F18F8;
            }
            0x800F18F8 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000011A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000134));
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F1930 } else { 0x800F191C };
            }
            0x800F191C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000011A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000134));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x800F1930;
            }
            0x800F1930 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000005C));
                                p.w16(p.r[21].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                p.w16(p.r[21].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000EC));
                                p.w16(p.r[21].wrapping_add(0x000000D2), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000134));
                p.r[17] = p.r[3].wrapping_add(0u32);
                p.w16(p.r[21].wrapping_add(0x0000011A), p.r[2] as u16);
                let b_taken = (p.r[17] as i32) <= 0;
                p.pc = if b_taken { 0x800F1B2C } else { 0x800F1968 };
                if b_taken { return; }
            }
            0x800F1968 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001C)) as u32;
                p.r[31] = 0x800F197C;
                p.pc = 0x800D1C18;
                return;
            }
            0x800F197C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[22].wrapping_add(0x000006FC);
                p.pc = if b_taken { 0x800F1994 } else { 0x800F1984 };
                if b_taken { return; }
            }
            0x800F1984 => {
                p.cycles += 2;
                p.r[31] = 0x800F198C;
                p.r[4] = p.r[22].wrapping_add(0x000006FC);
                p.pc = 0x800D3550;
                return;
            }
            0x800F198C => {
                p.cycles += 2;
                p.pc = 0x800F199C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1994(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F1994 => {
                p.cycles += 2;
                p.r[31] = 0x800F199C;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800F199C => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800F1B2C } else { 0x800F19C8 };
                if b_taken { return; }
            }
            0x800F19C8 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                p.r[3] = 0u32 | 0x3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800F1B2C } else { 0x800F19F4 };
                if b_taken { return; }
            }
            0x800F19F4 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFE3E);
                p.pc = if b_taken { 0x800F1B2C } else { 0x800F1A0C };
                if b_taken { return; }
            }
            0x800F1A0C => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000226 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 1000 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F1A68 } else { 0x800F1A18 };
            }
            0x800F1A18 => {
                p.cycles += 2;
                p.r[31] = 0x800F1A20;
                p.pc = 0x800D3590;
                return;
            }
            0x800F1A20 => {
                p.cycles += 2;
                p.r[31] = 0x800F1A28;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800F1A28 => {
                p.cycles += 16;
                p.r[4] = 0x775F0000;
                p.r[4] = p.r[4] | 0x978D;
                p.r[3] = p.r[17] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[17]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0u32 | 0x5;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 8) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000005);
                p.pc = 0x800F1A90;
            }
            0x800F1A68 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFA6);
                p.pc = if b_taken { 0x800F1A9C } else { 0x800F1A70 };
            }
            0x800F1A70 => {
                p.cycles += 2;
                p.r[31] = 0x800F1A78;
                p.pc = 0x800D3590;
                return;
            }
            0x800F1A78 => {
                p.cycles += 2;
                p.r[31] = 0x800F1A80;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800F1A80 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800F1A90;
            }
            0x800F1A90 => {
                p.cycles += 2;
                p.r[31] = 0x800F1A98;
                p.pc = 0x800D3334;
                return;
            }
            0x800F1A98 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFA6);
                p.pc = 0x800F1A9C;
            }
            0x800F1A9C => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000168 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 450 { 1 } else { 0 };
                p.pc = if b_taken { 0x800F1AFC } else { 0x800F1AA8 };
            }
            0x800F1AA8 => {
                p.cycles += 2;
                p.r[31] = 0x800F1AB0;
                p.pc = 0x800D3590;
                return;
            }
            0x800F1AB0 => {
                p.cycles += 2;
                p.r[31] = 0x800F1AB8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800F1AB8 => {
                p.cycles += 17;
                p.r[4] = 0xB68D0000;
                p.r[4] = p.r[4] | 0x3135;
                p.r[3] = p.r[17] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[17]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[8] = p.hi;
                p.r[7] = p.r[8].wrapping_add(p.r[3]);
                p.r[7] = ((p.r[7] as i32) >> 8) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x0000002B);
                p.pc = 0x800F1B24;
                return;
            }
            0x800F1AFC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1B2C } else { 0x800F1B04 };
                if b_taken { return; }
            }
            0x800F1B04 => {
                p.cycles += 2;
                p.r[31] = 0x800F1B0C;
                p.pc = 0x800D3590;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f1b0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800F1B0C => {
                p.cycles += 2;
                p.r[31] = 0x800F1B14;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800F1B14 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800F1B24;
            }
            0x800F1B24 => {
                p.cycles += 2;
                p.r[31] = 0x800F1B2C;
                p.pc = 0x800D3334;
                return;
            }
            0x800F1B2C => {
                p.cycles += 7;
                p.w16(p.r[21].wrapping_add(0x00000002), 0u32 as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F1BB8 } else { 0x800F1B48 };
            }
            0x800F1B48 => {
                p.cycles += 10;
                p.w8(p.r[8].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                                p.w16(p.r[23].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F1B70;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800F1B70 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800F1B90 } else { 0x800F1B80 };
            }
            0x800F1B80 => {
                p.cycles += 4;
                p.w16(p.r[23].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800F1BA4;
            }
            0x800F1B90 => {
                p.cycles += 5;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[23].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[23].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800F1BA4;
            }
            0x800F1BA4 => {
                p.cycles += 5;
                p.w16(p.r[23].wrapping_add(0x00000004), p.r[2] as u16);
                p.w16(p.r[30].wrapping_add(0x00000020), 0u32 as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.w8(p.r[8].wrapping_add(0x0000001E), 0u32 as u8);
                p.pc = 0x800F1BB8;
            }
            0x800F1BB8 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x800F1BEC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x800F1C0C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.pc = 0x8015531C;
                return;
            }
            0x800F1C0C => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800F1C38 } else { 0x800F1C34 };
            }
            0x800F1C34 => {
                p.cycles += 1;
                p.on_break(0x800F1C34);
                return;
            }
            0x800F1C38 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800F1C50 } else { 0x800F1C44 };
            }
            0x800F1C44 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x800F1C50 } else { 0x800F1C4C };
            }
            0x800F1C4C => {
                p.cycles += 1;
                p.on_break(0x800F1C4C);
                return;
            }
            0x800F1C50 => {
                p.cycles += 4;
                p.r[4] = p.lo;
                p.r[18] = p.r[17].wrapping_add(0u32);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800F1C64 } else { 0x800F1C60 };
            }
            0x800F1C60 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0x00000007);
                p.pc = 0x800F1C64;
            }
            0x800F1C64 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[4] = ((p.r[3] as i32) >> 3) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 16;
                p.pc = if b_taken { 0x800F1CB4 } else { 0x800F1C80 };
                if b_taken { return; }
            }
            0x800F1C80 => {
                p.cycles += 4;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800F1C94 } else { 0x800F1C90 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

