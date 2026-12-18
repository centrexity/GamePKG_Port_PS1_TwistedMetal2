// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80142C70 {
        if v_pc >= 0x80141DF4 && v_pc <= 0x80141F2C { f_80141df4(p); return; }
        if v_pc >= 0x80141F34 && v_pc <= 0x801420D4 { f_80141f34(p); return; }
        if v_pc >= 0x801420F0 && v_pc <= 0x8014230C { f_801420f0(p); return; }
        if v_pc >= 0x80142318 && v_pc <= 0x801424F4 { f_80142318(p); return; }
        if v_pc >= 0x80142508 && v_pc <= 0x8014266C { f_80142508(p); return; }
        if v_pc >= 0x8014267C && v_pc <= 0x80142868 { f_8014267c(p); return; }
        if v_pc >= 0x80142888 && v_pc <= 0x80142A74 { f_80142888(p); return; }
        if v_pc >= 0x80142AC8 && v_pc <= 0x80142C40 { f_80142ac8(p); return; }
    } else {
        if v_pc >= 0x80142C70 && v_pc <= 0x80142E28 { f_80142c70(p); return; }
        if v_pc >= 0x80142E30 && v_pc <= 0x80143028 { f_80142e30(p); return; }
        if v_pc >= 0x80143048 && v_pc <= 0x8014320C { f_80143048(p); return; }
        if v_pc >= 0x80143224 && v_pc <= 0x8014345C { f_80143224(p); return; }
        if v_pc >= 0x8014347C && v_pc <= 0x80143720 { f_8014347c(p); return; }
        if v_pc >= 0x80143738 && v_pc <= 0x801438B8 { f_80143738(p); return; }
        if v_pc >= 0x801438C0 && v_pc <= 0x80143AA4 { f_801438c0(p); return; }
        if v_pc >= 0x80143AAC && v_pc <= 0x80143C98 { f_80143aac(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80141df4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80141DF4 => {
                p.cycles += 2;
                p.r[3] = 0u32 | 0x138;
                p.pc = 0x80141E00;
            }
            0x80141DFC => {
                p.cycles += 1;
                p.r[3] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80141E00;
            }
            0x80141E00 => {
                p.cycles += 12;
                p.r[19] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r[6] & 0xFFF;
                p.r[2] = p.r[2] << 12;
                p.r[4] = p.r[5] & 0xFFF;
                p.r[3] = 0x06000000;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFC314));
                p.r[4] = p.r[4] | p.r[3];
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000010));
                                let j_tgt = p.r[3];
                p.r[31] = 0x80141E30;
                p.r[4] = p.r[2] | p.r[4];
                p.pc = j_tgt;
                return;
            }
            0x80141E30 => {
                p.cycles += 11;
                p.r[2] = p.r[19] & 0x3FF;
                p.r[2] = p.r[2] << 10;
                p.r[4] = p.r[17] & 0x3FF;
                p.r[3] = 0x07000000;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFC314));
                p.r[4] = p.r[4] | p.r[3];
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000010));
                                let j_tgt = p.r[3];
                p.r[31] = 0x80141E5C;
                p.r[4] = p.r[2] | p.r[4];
                p.pc = j_tgt;
                return;
            }
            0x80141E5C => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC398));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80141EA4 } else { 0x80141E74 };
            }
            0x80141E74 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC388));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80141EA4 } else { 0x80141E8C };
            }
            0x80141E8C => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC38C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80141F8C } else { 0x80141EA4 };
                if b_taken { return; }
            }
            0x80141EA4 => {
                p.cycles += 2;
                p.r[31] = 0x80141EAC;
                p.pc = 0x80145E00;
                return;
            }
            0x80141EAC => {
                p.cycles += 5;
                p.w8(p.r[16].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80141EC4 } else { 0x80141EC0 };
            }
            0x80141EC0 => {
                p.cycles += 1;
                p.r[18] = p.r[18] | 0x8;
                p.pc = 0x80141EC4;
            }
            0x80141EC4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000011)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80141ED8 } else { 0x80141ED4 };
            }
            0x80141ED4 => {
                p.cycles += 1;
                p.r[18] = p.r[18] | 0x10;
                p.pc = 0x80141ED8;
            }
            0x80141ED8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80141EEC } else { 0x80141EE8 };
            }
            0x80141EE8 => {
                p.cycles += 1;
                p.r[18] = p.r[18] | 0x20;
                p.pc = 0x80141EEC;
            }
            0x80141EEC => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC31F);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80141F08 } else { 0x80141F04 };
            }
            0x80141F04 => {
                p.cycles += 1;
                p.r[18] = p.r[18] | 0x80;
                p.pc = 0x80141F08;
            }
            0x80141F08 => {
                p.cycles += 5;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[3] as i32) < 281 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 353 { 1 } else { 0 };
                p.pc = if b_taken { 0x80141F50 } else { 0x80141F1C };
                if b_taken { return; }
            }
            0x80141F1C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 401 { 1 } else { 0 };
                p.pc = if b_taken { 0x80141F2C } else { 0x80141F24 };
            }
            0x80141F24 => {
                p.cycles += 2;
                p.r[18] = p.r[18] | 0x1;
                p.pc = 0x80141F50;
                return;
            }
            0x80141F2C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 561 { 1 } else { 0 };
                p.pc = if b_taken { 0x80141F3C } else { 0x80141F34 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80141f34(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80141F34 => {
                p.cycles += 2;
                p.r[18] = p.r[18] | 0x40;
                p.pc = 0x80141F50;
            }
            0x80141F3C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80141F4C } else { 0x80141F44 };
            }
            0x80141F44 => {
                p.cycles += 2;
                p.r[18] = p.r[18] | 0x2;
                p.pc = 0x80141F50;
            }
            0x80141F4C => {
                p.cycles += 1;
                p.r[18] = p.r[18] | 0x3;
                p.pc = 0x80141F50;
            }
            0x80141F50 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = (p.r16(p.r[16].wrapping_add(0x00000006)) as i16 as i32) as u32;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 289 { 1 } else { 0 };
                p.pc = if b_taken { 0x80141F64 } else { 0x80141F60 };
            }
            0x80141F60 => {
                p.cycles += 1;
                p.r[2] = if (p.r[3] as i32) < 257 { 1 } else { 0 };
                p.pc = 0x80141F64;
            }
            0x80141F64 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80141F70 } else { 0x80141F6C };
            }
            0x80141F6C => {
                p.cycles += 1;
                p.r[18] = p.r[18] | 0x24;
                p.pc = 0x80141F70;
            }
            0x80141F70 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80141F8C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80141F8C => {
                p.cycles += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFC388);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80141FA0;
                p.r[6] = 0u32 | 0x14;
                p.pc = 0x80138878;
                return;
            }
            0x80141FA0 => {
                p.cycles += 9;
                p.r[2] = p.r[16].wrapping_add(0u32);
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
            0x80141FC4 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFC388);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80141FE4;
                p.r[6] = 0u32 | 0x14;
                p.pc = 0x80138878;
                return;
            }
            0x80141FE4 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80141FFC => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC314));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000038));
                                let j_tgt = p.r[2];
                p.r[31] = 0x8014201C;
                p.pc = j_tgt;
                return;
            }
            0x8014201C => {
                p.cycles += 5;
                p.r[2] = p.r[2] >> 31;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80142030 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x2;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80142050;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.pc = 0x80142694;
                return;
            }
            0x80142050 => {
                p.cycles += 7;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014206C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8014209C;
                p.pc = 0x801424B4;
                return;
            }
            0x8014209C => {
                p.cycles += 14;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[4] << 16;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801420D4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80142580;
                return;
            }
            0x801420D4 => {
                p.cycles += 7;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801420f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801420F0 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[4] = (p.r16(p.r[5].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x80142118;
                p.pc = 0x8014264C;
                return;
            }
            0x80142118 => {
                p.cycles += 7;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80142134 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0xE6000000;
                p.pc = if b_taken { 0x80142148 } else { 0x80142144 };
            }
            0x80142144 => {
                p.cycles += 1;
                p.r[3] = p.r[3] | 0x2;
                p.pc = 0x80142148;
            }
            0x80142148 => {
                p.cycles += 5;
                p.r[2] = if 0u32 < p.r[6] { 1 } else { 0 };
                p.r[2] = p.r[3] | p.r[2];
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                p.pc = j_tgt;
                return;
            }
            0x8014215C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x2;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[6] = p.r[7] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8014218C;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.pc = 0x80142458;
                return;
            }
            0x8014218C => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[31] = 0x80142198;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80142694;
                return;
            }
            0x80142198 => {
                p.cycles += 7;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801421B4 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x801421DC;
                p.pc = 0x801424B4;
                return;
            }
            0x801421DC => {
                p.cycles += 14;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.r[4] = p.r[4] << 16;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80142214;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80142580;
                return;
            }
            0x80142214 => {
                p.cycles += 5;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[31] = 0x80142228;
                p.pc = 0x8014264C;
                return;
            }
            0x80142228 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000017)) as u32;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[31] = 0x80142240;
                p.pc = 0x80142458;
                return;
            }
            0x80142240 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0x0000000C);
                p.r[31] = 0x8014224C;
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80142694;
                return;
            }
            0x8014224C => {
                p.cycles += 7;
                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0xE6000000;
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0u32 | 0x7;
                p.pc = if b_taken { 0x80142438 } else { 0x80142268 };
                if b_taken { return; }
            }
            0x80142268 => {
                p.cycles += 15;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r[2] << 16;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[3] as u16);
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801422D4 } else { 0x801422A4 };
            }
            0x801422A4 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC320);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x801422D4 } else { 0x801422CC };
            }
            0x801422CC => {
                p.cycles += 2;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = 0x801422D4;
            }
            0x801422D4 => {
                p.cycles += 4;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                                let b_taken = (p.r[3] as i32) < 0;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = if b_taken { 0x80142318 } else { 0x801422E4 };
                if b_taken { return; }
            }
            0x801422E4 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC322);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014231C } else { 0x8014230C };
                if b_taken { return; }
            }
            0x8014230C => {
                p.cycles += 3;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8014231C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142318(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80142318 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014231C;
            }
            0x8014231C => {
                p.cycles += 5;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r[3] & 0x3F;
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[8] << 2;
                p.pc = if b_taken { 0x80142344 } else { 0x80142330 };
            }
            0x80142330 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[8] << 2;
                p.pc = if b_taken { 0x801423E0 } else { 0x80142344 };
            }
            0x80142344 => {
                p.cycles += 39;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[5] = p.r[8] << 2;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[6] = p.r[6].wrapping_add(p.r[17]);
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[4] = 0x60000000;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001B)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] << 8;
                p.r[3] = p.r[3] | p.r[4];
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000019)) as u32;
                p.r[2] = p.r[2] | p.r[3];
                p.r[2] = p.r[2] | p.r[4];
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r[8] << 2;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                p.pc = 0x80142438;
            }
            0x801423E0 => {
                p.cycles += 22;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[6] = p.r[8] << 2;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[7] = p.r[8] << 2;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.r[4] = 0x02000000;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001B)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] << 8;
                p.r[3] = p.r[3] | p.r[4];
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000019)) as u32;
                p.r[2] = p.r[2] | p.r[3];
                p.r[2] = p.r[2] | p.r[4];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[6] = p.r[6].wrapping_add(p.r[17]);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[7] = p.r[7].wrapping_add(p.r[17]);
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80142438;
            }
            0x80142438 => {
                p.cycles += 8;
                p.r[2] = p.r[8].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80142458 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC31C);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80142494 } else { 0x80142478 };
            }
            0x80142478 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0xE1000000;
                p.pc = if b_taken { 0x80142484 } else { 0x80142480 };
            }
            0x80142480 => {
                p.cycles += 1;
                p.r[3] = p.r[3] | 0x800;
                p.pc = 0x80142484;
            }
            0x80142484 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[6] & 0x27FF;
                p.pc = if b_taken { 0x801424AC } else { 0x8014248C };
            }
            0x8014248C => {
                p.cycles += 2;
                p.r[2] = p.r[2] | 0x1000;
                p.pc = 0x801424AC;
            }
            0x80142494 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0xE1000000;
                p.pc = if b_taken { 0x801424A0 } else { 0x8014249C };
            }
            0x8014249C => {
                p.cycles += 1;
                p.r[3] = p.r[3] | 0x200;
                p.pc = 0x801424A0;
            }
            0x801424A0 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[6] & 0x9FF;
                p.pc = if b_taken { 0x801424AC } else { 0x801424A8 };
            }
            0x801424A8 => {
                p.cycles += 1;
                p.r[2] = p.r[2] | 0x400;
                p.pc = 0x801424AC;
            }
            0x801424AC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] | p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x801424B4 => {
                p.cycles += 4;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801424F4 } else { 0x801424C4 };
            }
            0x801424C4 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC320);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[6] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x801424F4 } else { 0x801424EC };
            }
            0x801424EC => {
                p.cycles += 2;
                p.r[4] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801424F4;
            }
            0x801424F4 => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[5] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80142538 } else { 0x80142508 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142508(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80142508 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC322);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80142534 } else { 0x80142530 };
            }
            0x80142530 => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80142534;
            }
            0x80142534 => {
                p.cycles += 1;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80142538;
            }
            0x80142538 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC31C);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] & 0xFFF;
                p.pc = if b_taken { 0x80142568 } else { 0x80142558 };
            }
            0x80142558 => {
                p.cycles += 4;
                p.r[3] = p.r[5] & 0x3FF;
                p.r[3] = p.r[3] << 10;
                p.r[2] = p.r[4] & 0x3FF;
                p.pc = 0x80142570;
            }
            0x80142568 => {
                p.cycles += 2;
                p.r[3] = p.r[3] << 12;
                p.r[2] = p.r[4] & 0xFFF;
                p.pc = 0x80142570;
            }
            0x80142570 => {
                p.cycles += 4;
                p.r[4] = 0xE3000000;
                p.r[2] = p.r[2] | p.r[4];
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] | p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80142580 => {
                p.cycles += 4;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801425C0 } else { 0x80142590 };
            }
            0x80142590 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC320);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[6] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x801425C0 } else { 0x801425B8 };
            }
            0x801425B8 => {
                p.cycles += 2;
                p.r[4] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801425C0;
            }
            0x801425C0 => {
                p.cycles += 5;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[5] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80142604 } else { 0x801425D4 };
            }
            0x801425D4 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC322);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80142600 } else { 0x801425FC };
            }
            0x801425FC => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80142600;
            }
            0x80142600 => {
                p.cycles += 1;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80142604;
            }
            0x80142604 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC31C);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] & 0xFFF;
                p.pc = if b_taken { 0x80142634 } else { 0x80142624 };
            }
            0x80142624 => {
                p.cycles += 4;
                p.r[3] = p.r[5] & 0x3FF;
                p.r[3] = p.r[3] << 10;
                p.r[2] = p.r[4] & 0x3FF;
                p.pc = 0x8014263C;
            }
            0x80142634 => {
                p.cycles += 2;
                p.r[3] = p.r[3] << 12;
                p.r[2] = p.r[4] & 0xFFF;
                p.pc = 0x8014263C;
            }
            0x8014263C => {
                p.cycles += 4;
                p.r[4] = 0xE4000000;
                p.r[2] = p.r[2] | p.r[4];
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] | p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8014264C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC31C);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] & 0xFFF;
                p.pc = if b_taken { 0x8014267C } else { 0x8014266C };
                if b_taken { return; }
            }
            0x8014266C => {
                p.cycles += 4;
                p.r[3] = p.r[5] & 0x7FF;
                p.r[3] = p.r[3] << 11;
                p.r[2] = p.r[4] & 0x7FF;
                p.pc = 0x80142684;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014267c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014267C => {
                p.cycles += 2;
                p.r[3] = p.r[3] << 12;
                p.r[2] = p.r[4] & 0xFFF;
                p.pc = 0x80142684;
            }
            0x80142684 => {
                p.cycles += 4;
                p.r[4] = 0xE5000000;
                p.r[2] = p.r[2] | p.r[4];
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] | p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80142694 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.pc = if b_taken { 0x801426A4 } else { 0x8014269C };
            }
            0x8014269C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014270C;
            }
            0x801426A4 => {
                p.cycles += 26;
                p.r[5] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[5] = p.r[5] >> 3;
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[5]);
                p.r[6] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                p.r[6] = p.r[6] & 0xFF;
                p.r[6] = ((p.r[6] as i32) >> 3) as u32;
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[6]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.r[5] << 10;
                p.r[2] = p.r[2] >> 3;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[2] << 15;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[4] = 0xE2000000;
                p.r[5] = p.r[5] | p.r[4];
                p.r[2] = p.r[2] | p.r[5];
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[3] = p.r[3] & 0xFF;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[4] = p.r[3] << 5;
                p.r[2] = p.r[2] | p.r[4];
                p.r[2] = p.r[2] | p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[3]);
                p.pc = 0x8014270C;
            }
            0x8014270C => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80142718 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC31C);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80142748 } else { 0x80142738 };
            }
            0x80142738 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80142770 } else { 0x80142740 };
            }
            0x80142740 => {
                p.cycles += 2;
                p.pc = 0x801427C8;
            }
            0x80142748 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x400;
                p.pc = if b_taken { 0x801427C8 } else { 0x8014275C };
            }
            0x8014275C => {
                p.cycles += 2;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.pc = 0x80142764;
            }
            0x80142764 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x801427CC;
            }
            0x80142770 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0xFFFFC31F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801427A8 } else { 0x80142784 };
            }
            0x80142784 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[4] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[2] = 0u32 | 0x400;
                p.pc = 0x80142764;
                if p.cycles >= p.next_event { return; }
            }
            0x801427A8 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[3] as i32) >> 1) as u32;
                p.pc = 0x801427CC;
            }
            0x801427C8 => {
                p.cycles += 1;
                p.r[2] = (p.r16(p.r[4].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.pc = 0x801427CC;
            }
            0x801427CC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801427D4 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801427EC => {
                p.cycles += 31;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFC40C));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = 0x08000000;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC408));
                                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[16] << 2;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC400));
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC404));
                p.r[3] = 0x11000000;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[16]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC408));
                p.r[3] = p.r[3] | 0x2;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[31] = 0x80142868;
                p.pc = 0x801439A4;
                return;
            }
            0x80142868 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC408));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801428BC } else { 0x80142888 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142888(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80142888 => {
                p.cycles += 1;
                p.r[17] = 0x01000000;
                p.pc = 0x8014288C;
            }
            0x8014288C => {
                p.cycles += 2;
                p.r[31] = 0x80142894;
                p.pc = 0x801439D8;
                return;
            }
            0x80142894 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801428BC } else { 0x8014289C };
            }
            0x8014289C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC408));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[17];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014288C } else { 0x801428BC };
                if p.cycles >= p.next_event { return; }
            }
            0x801428BC => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801428D4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = (p.r16(p.r[8].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                let b_taken = (p.r[3] as i32) < 0;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014292C } else { 0x801428F8 };
            }
            0x801428F8 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC320);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80142930 } else { 0x80142920 };
            }
            0x80142920 => {
                p.cycles += 3;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80142930;
            }
            0x8014292C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80142930;
            }
            0x80142930 => {
                p.cycles += 4;
                p.r[3] = (p.r16(p.r[8].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                let b_taken = (p.r[3] as i32) < 0;
                p.w16(p.r[8].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = if b_taken { 0x80142970 } else { 0x80142940 };
            }
            0x80142940 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC322);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80142974 } else { 0x80142968 };
            }
            0x80142968 => {
                p.cycles += 2;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80142974;
            }
            0x80142970 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80142974;
            }
            0x80142974 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] != 0u32;
                p.w16(p.r[8].wrapping_add(0x00000006), p.r[3] as u16);
                p.pc = if b_taken { 0x8014299C } else { 0x80142988 };
            }
            0x80142988 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x04FF0000;
                p.pc = if b_taken { 0x80142A74 } else { 0x8014299C };
            }
            0x8014299C => {
                p.cycles += 38;
                p.r[4] = 0x00FF0000;
                p.r[4] = p.r[4] | 0xFFFF;
                p.r[5] = 0xE4FF0000;
                p.r[5] = p.r[5] | 0xFFFF;
                p.r[7] = 0x03FF0000;
                p.r[6] = 0x80190000;
                p.r[6] = p.r[6].wrapping_add(0x00003930);
                p.r[2] = p.r[6] & p.r[4];
                p.r[3] = 0x07000000;
                p.r[2] = p.r[2] | p.r[3];
                p.r[16] = 0xE3000000;
                p.r[17] = 0xE5000000;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003910), p.r[2]);
                p.r[2] = 0xE6000000;
                p.r[4] = p.r[9] & p.r[4];
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003920), p.r[2]);
                p.r[2] = 0x60000000;
                p.r[4] = p.r[4] | p.r[2];
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003914), p.r[16]);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003918), p.r[5]);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x0000391C), p.r[17]);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003924), p.r[4]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000000));
                p.r[7] = p.r[7] | 0xFFFF;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003928), p.r[2]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[7]);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x0000392C), p.r[2]);
                p.r[31] = 0x80142A34;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x801430C4;
                return;
            }
            0x80142A34 => {
                p.cycles += 5;
                p.r[2] = p.r[2] | p.r[16];
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003934), p.r[2]);
                p.r[31] = 0x80142A48;
                p.r[4] = 0u32 | 0x4;
                p.pc = 0x801430C4;
                return;
            }
            0x80142A48 => {
                p.cycles += 6;
                p.r[3] = 0xE4000000;
                p.r[2] = p.r[2] | p.r[3];
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003938), p.r[2]);
                p.r[31] = 0x80142A60;
                p.r[4] = 0u32 | 0x5;
                p.pc = 0x801430C4;
                return;
            }
            0x80142A60 => {
                p.cycles += 5;
                p.r[2] = p.r[2] | p.r[17];
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x0000393C), p.r[2]);
                p.pc = 0x80142AC8;
                return;
            }
            0x80142A74 => {
                p.cycles += 21;
                p.r[2] = p.r[2] | 0xFFFF;
                p.r[3] = 0x00FF0000;
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003910), p.r[2]);
                p.r[2] = 0xE6000000;
                p.r[3] = p.r[9] & p.r[3];
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003914), p.r[2]);
                p.r[2] = 0x02000000;
                p.r[3] = p.r[3] | p.r[2];
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003918), p.r[3]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000000));
                                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x0000391C), p.r[2]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000004));
                                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00003920), p.r[2]);
                p.pc = 0x80142AC8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142ac8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80142AC8 => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00003910);
                p.r[31] = 0x80142AD8;
                p.pc = 0x80143078;
                return;
            }
            0x80142AD8 => {
                p.cycles += 7;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80142AF4 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[31] = 0x80142B20;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x801439A4;
                return;
            }
            0x80142B20 => {
                p.cycles += 4;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[21] = 0u32.wrapping_add(0u32);
                let b_taken = (p.r[4] as i32) < 0;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80142B60 } else { 0x80142B30 };
            }
            0x80142B30 => {
                p.cycles += 9;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFC320);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80142B64 } else { 0x80142B54 };
            }
            0x80142B54 => {
                p.cycles += 3;
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.pc = 0x80142B64;
            }
            0x80142B60 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80142B64;
            }
            0x80142B64 => {
                p.cycles += 4;
                p.r[5] = (p.r16(p.r[17].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[3] as u16);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80142BA4 } else { 0x80142B74 };
            }
            0x80142B74 => {
                p.cycles += 9;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFC322);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80142BA8 } else { 0x80142B98 };
            }
            0x80142B98 => {
                p.cycles += 3;
                p.r[4] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[4] << 16;
                p.pc = 0x80142BAC;
            }
            0x80142BA4 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80142BA8;
            }
            0x80142BA8 => {
                p.cycles += 1;
                p.r[2] = p.r[4] << 16;
                p.pc = 0x80142BAC;
            }
            0x80142BAC => {
                p.cycles += 11;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[4] as u16);
                p.r[2] = p.lo;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 1) as u32;
                let b_taken = (p.r[4] as i32) > 0;
                p.r[16] = ((p.r[2] as i32) >> 5) as u32;
                p.pc = if b_taken { 0x80142BE0 } else { 0x80142BD8 };
            }
            0x80142BD8 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80142D20;
                return;
            }
            0x80142BE0 => {
                p.cycles += 11;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[3] << 4;
                p.r[16] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                p.r[20] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0xA0000000;
                p.pc = if b_taken { 0x80142C40 } else { 0x80142C0C };
            }
            0x80142C0C => {
                p.cycles += 1;
                p.r[19] = 0x04000000;
                p.pc = 0x80142C10;
            }
            0x80142C10 => {
                p.cycles += 2;
                p.r[31] = 0x80142C18;
                p.pc = 0x801439D8;
                return;
            }
            0x80142C18 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80142D20 } else { 0x80142C20 };
                if b_taken { return; }
            }
            0x80142C20 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[19];
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0xA0000000;
                p.pc = if b_taken { 0x80142C10 } else { 0x80142C40 };
                if p.cycles >= p.next_event { return; }
            }
            0x80142C40 => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = 0x04000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3EC));
                p.r[2] = 0x01000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3EC));
                let b_taken = p.r[21] == 0u32;
                p.pc = if b_taken { 0x80142C74 } else { 0x80142C70 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142c70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80142C70 => {
                p.cycles += 1;
                p.r[4] = 0xB0000000;
                p.pc = 0x80142C74;
            }
            0x80142C74 => {
                p.cycles += 14;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3EC));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3EC));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x80142CD0 } else { 0x80142CAC };
            }
            0x80142CAC => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80142CB0;
            }
            0x80142CB0 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3EC));
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let b_taken = p.r[16] != p.r[4];
                p.pc = if b_taken { 0x80142CB0 } else { 0x80142CD0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80142CD0 => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[3] = 0x04000000;
                p.pc = if b_taken { 0x80142D1C } else { 0x80142CD8 };
            }
            0x80142CD8 => {
                p.cycles += 17;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                p.r[3] = p.r[3] | 0x2;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F4));
                p.r[4] = 0x01000000;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[18]);
                p.r[2] = p.r[20] << 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F8));
                p.r[2] = p.r[2] | 0x10;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                p.r[4] = p.r[4] | 0x201;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80142D1C;
            }
            0x80142D1C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80142D20;
            }
            0x80142D20 => {
                p.cycles += 10;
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
            0x80142D48 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[31] = 0x80142D70;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x801439A4;
                return;
            }
            0x80142D70 => {
                p.cycles += 4;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                let b_taken = (p.r[4] as i32) < 0;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80142DB0 } else { 0x80142D80 };
            }
            0x80142D80 => {
                p.cycles += 9;
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFC320);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80142DB4 } else { 0x80142DA4 };
            }
            0x80142DA4 => {
                p.cycles += 3;
                p.r[3] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.pc = 0x80142DB4;
            }
            0x80142DB0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80142DB4;
            }
            0x80142DB4 => {
                p.cycles += 4;
                p.r[5] = (p.r16(p.r[17].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[3] as u16);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80142DF4 } else { 0x80142DC4 };
            }
            0x80142DC4 => {
                p.cycles += 9;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFC322);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80142DF8 } else { 0x80142DE8 };
            }
            0x80142DE8 => {
                p.cycles += 3;
                p.r[4] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[4] << 16;
                p.pc = 0x80142DFC;
            }
            0x80142DF4 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80142DF8;
            }
            0x80142DF8 => {
                p.cycles += 1;
                p.r[2] = p.r[4] << 16;
                p.pc = 0x80142DFC;
            }
            0x80142DFC => {
                p.cycles += 11;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[4] as u16);
                p.r[2] = p.lo;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 1) as u32;
                let b_taken = (p.r[4] as i32) > 0;
                p.r[16] = ((p.r[2] as i32) >> 5) as u32;
                p.pc = if b_taken { 0x80142E30 } else { 0x80142E28 };
                if b_taken { return; }
            }
            0x80142E28 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80142FC0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142e30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80142E30 => {
                p.cycles += 11;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[3] << 4;
                p.r[16] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                p.r[20] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80142E90 } else { 0x80142E5C };
            }
            0x80142E5C => {
                p.cycles += 1;
                p.r[19] = 0x04000000;
                p.pc = 0x80142E60;
            }
            0x80142E60 => {
                p.cycles += 2;
                p.r[31] = 0x80142E68;
                p.pc = 0x801439D8;
                return;
            }
            0x80142E68 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80142FC0 } else { 0x80142E70 };
            }
            0x80142E70 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[19];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80142E60 } else { 0x80142E90 };
                if p.cycles >= p.next_event { return; }
            }
            0x80142E90 => {
                p.cycles += 30;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = 0x04000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3EC));
                p.r[2] = 0x01000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3EC));
                p.r[2] = 0xC0000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3EC));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3EC));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x08000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80142F3C } else { 0x80142F08 };
            }
            0x80142F08 => {
                p.cycles += 1;
                p.r[17] = 0x08000000;
                p.pc = 0x80142F0C;
            }
            0x80142F0C => {
                p.cycles += 2;
                p.r[31] = 0x80142F14;
                p.pc = 0x801439D8;
                return;
            }
            0x80142F14 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80142FC0 } else { 0x80142F1C };
            }
            0x80142F1C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[17];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80142F0C } else { 0x80142F3C };
                if p.cycles >= p.next_event { return; }
            }
            0x80142F3C => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] == p.r[2];
                p.pc = if b_taken { 0x80142F70 } else { 0x80142F4C };
            }
            0x80142F4C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80142F50;
            }
            0x80142F50 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3EC));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[16] != p.r[3];
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80142F50 } else { 0x80142F70 };
                if p.cycles >= p.next_event { return; }
            }
            0x80142F70 => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[3] = 0x04000000;
                p.pc = if b_taken { 0x80142FBC } else { 0x80142F78 };
            }
            0x80142F78 => {
                p.cycles += 17;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                p.r[3] = p.r[3] | 0x3;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F4));
                p.r[4] = 0x01000000;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[18]);
                p.r[2] = p.r[20] << 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F8));
                p.r[2] = p.r[2] | 0x10;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                p.r[4] = p.r[4] | 0x200;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80142FBC;
            }
            0x80142FBC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80142FC0;
            }
            0x80142FC0 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80142FE4 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.r[2] = p.r[4] >> 24;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00003950);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x00000000), p.r[4] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143010 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(0x00003950);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143028 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[6] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = 0x04000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014306C } else { 0x80143048 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143048(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80143048 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014304C;
            }
            0x8014304C => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3EC));
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let b_taken = p.r[6] != p.r[5];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014304C } else { 0x8014306C };
                if p.cycles >= p.next_event { return; }
            }
            0x8014306C => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143078 => {
                p.cycles += 19;
                p.r[3] = 0x04000000;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                p.r[3] = p.r[3] | 0x2;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F4));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F8));
                p.r[3] = 0x01000000;
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                p.r[3] = p.r[3] | 0x401;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801430C4 => {
                p.cycles += 12;
                p.r[2] = 0x10000000;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3EC));
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2] & p.r[3];
                p.pc = j_tgt;
                return;
            }
            0x801430F4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.r[31] = 0x80143108;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80143118;
                return;
            }
            0x80143108 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143118 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80143144;
                p.r[18] = p.r[7].wrapping_add(0u32);
                p.pc = 0x801439A4;
                return;
            }
            0x80143144 => {
                p.cycles += 2;
                p.pc = 0x80143164;
            }
            0x8014314C => {
                p.cycles += 2;
                p.r[31] = 0x80143154;
                p.pc = 0x801439D8;
                return;
            }
            0x80143154 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801433EC } else { 0x8014315C };
                if b_taken { return; }
            }
            0x8014315C => {
                p.cycles += 2;
                p.r[31] = 0x80143164;
                p.pc = 0x8014340C;
                return;
            }
            0x80143164 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC420));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8014314C } else { 0x80143184 };
                if p.cycles >= p.next_event { return; }
            }
            0x80143184 => {
                p.cycles += 2;
                p.r[31] = 0x8014318C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014546C;
                return;
            }
            0x8014318C => {
                p.cycles += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFC324);
                p.r[4] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0xFFFFC31D)) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC428), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.r[4] = 0x04000000;
                p.pc = if b_taken { 0x80143204 } else { 0x801431B4 };
            }
            0x801431B4 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC424));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80143264 } else { 0x801431D0 };
                if b_taken { return; }
            }
            0x801431D0 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80143264 } else { 0x801431F0 };
                if b_taken { return; }
            }
            0x801431F0 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC328));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80143264 } else { 0x80143204 };
                if b_taken { return; }
            }
            0x80143204 => {
                p.cycles += 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.pc = 0x8014320C;
            }
            0x8014320C => {
                p.cycles += 6;
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014320C } else { 0x80143224 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143224(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80143224 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                let j_tgt = p.r[19];
                p.r[31] = 0x80143230;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80143230 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC428));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC410);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[19]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC414), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC418), p.r[18]);
                p.r[31] = 0x8014325C;
                p.pc = 0x8014546C;
                return;
            }
            0x8014325C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801433EC;
            }
            0x80143264 => {
                p.cycles += 4;
                p.r[5] = 0x80140000;
                p.r[5] = p.r[5].wrapping_add(0x0000340C);
                p.r[31] = 0x80143274;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x80145350;
                return;
            }
            0x80143274 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80143328 } else { 0x8014327C };
            }
            0x8014327C => {
                p.cycles += 4;
                p.r[8] = 0x801F0000;
                p.r[8] = p.r[8].wrapping_add(0x000072AC);
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014328C;
            }
            0x8014328C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80143298 } else { 0x80143294 };
            }
            0x80143294 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x80143298;
            }
            0x80143298 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[6] << 2;
                p.pc = if b_taken { 0x801432DC } else { 0x801432A8 };
            }
            0x801432A8 => {
                p.cycles += 13;
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000000));
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[5]);
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014328C;
                if p.cycles >= p.next_event { return; }
            }
            0x801432DC => {
                p.cycles += 19;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC420));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 5;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[3] = 0x801F0000;
                p.r[3] = p.r[3].wrapping_add(0x000072AC);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A4);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80143350;
            }
            0x80143328 => {
                p.cycles += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[16]);
                p.pc = 0x80143350;
            }
            0x80143350 => {
                p.cycles += 30;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[18]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00000000), p.r[19]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC420));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC428));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3F;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC420), p.r[2]);
                p.r[31] = 0x801433C8;
                p.pc = 0x8014546C;
                return;
            }
            0x801433C8 => {
                p.cycles += 2;
                p.r[31] = 0x801433D0;
                p.pc = 0x8014340C;
                return;
            }
            0x801433D0 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC420));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] & 0x3F;
                p.pc = 0x801433EC;
            }
            0x801433EC => {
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
            0x8014340C => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[16] = 0x01000000;
                p.r[2] = p.r[2] & p.r[16];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014370C } else { 0x80143434 };
                if b_taken { return; }
            }
            0x80143434 => {
                p.cycles += 2;
                p.r[31] = 0x8014343C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014546C;
                return;
            }
            0x8014343C => {
                p.cycles += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC420));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC42C), p.r[2]);
                let b_taken = p.r[4] == p.r[3];
                p.pc = if b_taken { 0x80143660 } else { 0x8014345C };
                if b_taken { return; }
            }
            0x8014345C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[16];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80143660 } else { 0x8014347C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014347c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014347C => {
                p.cycles += 2;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFC410);
                p.pc = 0x80143484;
            }
            0x80143484 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC424));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801434C4 } else { 0x801434A4 };
            }
            0x801434A4 => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC328);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x801434C4 } else { 0x801434BC };
            }
            0x801434BC => {
                p.cycles += 2;
                p.r[31] = 0x801434C4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145350;
                return;
            }
            0x801434C4 => {
                p.cycles += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x801434FC } else { 0x801434E4 };
            }
            0x801434E4 => {
                p.cycles += 1;
                p.r[4] = 0x04000000;
                p.pc = 0x801434E8;
            }
            0x801434E8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801434E8 } else { 0x801434FC };
                if p.cycles >= p.next_event { return; }
            }
            0x801434FC => {
                p.cycles += 31;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFC424));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFC424));
                p.r[3] = p.r[3] << 5;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00000000));
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A0);
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.r[31] = 0x80143578;
                p.pc = j_tgt;
                return;
            }
            0x80143578 => {
                p.cycles += 48;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A0);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A4);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = p.r[1].wrapping_add(0x000072A8);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC424));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3F;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC424), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC424));
                                p.pc = 0x80143638;
            }
            0x80143638 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80143660 } else { 0x80143640 };
            }
            0x80143640 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80143484 } else { 0x80143660 };
                if p.cycles >= p.next_event { return; }
            }
            0x80143660 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC42C));
                p.r[31] = 0x80143670;
                p.pc = 0x8014546C;
                return;
            }
            0x80143670 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC424));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801436F0 } else { 0x8014368C };
            }
            0x8014368C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801436F0 } else { 0x801436AC };
            }
            0x801436AC => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFC324);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801436F0 } else { 0x801436C4 };
            }
            0x801436C4 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC328));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801436F0 } else { 0x801436D8 };
            }
            0x801436D8 => {
                p.cycles += 6;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC328));
                                let j_tgt = p.r[2];
                p.r[31] = 0x801436F0;
                p.pc = j_tgt;
                return;
            }
            0x801436F0 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC420));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] & 0x3F;
                p.pc = 0x8014370C;
            }
            0x8014370C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143720 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80143738;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014546C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143738(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80143738 => {
                p.cycles += 11;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC424), 0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC430), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC420), p.r[3]);
                p.r[3] = p.r[16] & 0x7;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80143774 } else { 0x80143764 };
            }
            0x80143764 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x401;
                p.pc = if b_taken { 0x801437D8 } else { 0x8014376C };
            }
            0x8014376C => {
                p.cycles += 2;
                p.pc = 0x80143824;
            }
            0x80143774 => {
                p.cycles += 18;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3FC));
                p.r[2] = 0u32 | 0x401;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC40C));
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00003950);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2] | 0x800;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                p.r[6] = 0u32 | 0x100;
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[31] = 0x801437BC;
                p.pc = 0x80143C24;
                return;
            }
            0x801437BC => {
                p.cycles += 5;
                p.r[4] = 0x801F0000;
                p.r[4] = p.r[4].wrapping_add(0x000072A0);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801437D0;
                p.r[6] = 0u32 | 0x1800;
                p.pc = 0x80143C24;
                return;
            }
            0x801437D0 => {
                p.cycles += 2;
                p.pc = 0x80143824;
            }
            0x801437D8 => {
                p.cycles += 19;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3FC));
                                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC40C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] | 0x800;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = 0x02000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = 0x01000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x80143824;
            }
            0x80143824 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC430));
                p.r[31] = 0x80143834;
                p.pc = 0x8014546C;
                return;
            }
            0x80143834 => {
                p.cycles += 3;
                p.r[2] = p.r[16] & 0x7;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80143848 } else { 0x80143840 };
            }
            0x80143840 => {
                p.cycles += 2;
                p.r[31] = 0x80143848;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80143B44;
                return;
            }
            0x80143848 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014385C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80143910 } else { 0x8014386C };
                if b_taken { return; }
            }
            0x8014386C => {
                p.cycles += 2;
                p.r[31] = 0x80143874;
                p.pc = 0x801439A4;
                return;
            }
            0x80143874 => {
                p.cycles += 2;
                p.pc = 0x80143894;
            }
            0x8014387C => {
                p.cycles += 2;
                p.r[31] = 0x80143884;
                p.pc = 0x8014340C;
                return;
            }
            0x80143884 => {
                p.cycles += 2;
                p.r[31] = 0x8014388C;
                p.pc = 0x801439D8;
                return;
            }
            0x8014388C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80143990 } else { 0x80143894 };
                if b_taken { return; }
            }
            0x80143894 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC420));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC424));
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x801438C8 } else { 0x801438B0 };
                if b_taken { return; }
            }
            0x801438B0 => {
                p.cycles += 2;
                p.pc = 0x8014387C;
                if p.cycles >= p.next_event { return; }
            }
            0x801438B8 => {
                p.cycles += 2;
                p.r[31] = 0x801438C0;
                p.pc = 0x801439D8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801438c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801438C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80143990 } else { 0x801438C8 };
            }
            0x801438C8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801438B8 } else { 0x801438E8 };
                if b_taken { return; }
            }
            0x801438E8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801438B8 } else { 0x80143908 };
                if b_taken { return; }
            }
            0x80143908 => {
                p.cycles += 2;
                p.pc = 0x80143990;
            }
            0x80143910 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC420));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[16] = p.r[2] & 0x3F;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8014393C } else { 0x80143934 };
            }
            0x80143934 => {
                p.cycles += 2;
                p.r[31] = 0x8014393C;
                p.pc = 0x8014340C;
                return;
            }
            0x8014393C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014397C } else { 0x8014395C };
            }
            0x8014395C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8014398C } else { 0x8014397C };
            }
            0x8014397C => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80143990 } else { 0x80143984 };
            }
            0x80143984 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80143990;
            }
            0x8014398C => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80143990;
            }
            0x80143990 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801439A4 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801439B4;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x801439B4 => {
                p.cycles += 9;
                p.r[2] = p.r[2].wrapping_add(0x000000F0);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC434), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC438), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801439D8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x801439E8;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014510C;
                return;
            }
            0x801439E8 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC434));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80143A28 } else { 0x80143A00 };
            }
            0x80143A00 => {
                p.cycles += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC438));
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC438), p.r[2]);
                p.r[2] = 0x000F0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80143B30 } else { 0x80143A28 };
                if b_taken { return; }
            }
            0x80143A28 => {
                p.cycles += 20;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000B38);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFC420));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F4));
                p.r[8] = 0x80180000;
                p.r[8] = p.r32(p.r[8].wrapping_add(0xFFFFC424));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[5] = p.r[5].wrapping_sub(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3FC));
                p.r[6] = p.r32(p.r[3].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x80143A78;
                p.r[5] = p.r[5] & 0x3F;
                p.pc = 0x801388A8;
                return;
            }
            0x80143A78 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFC410);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0xFFFFC414));
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0xFFFFC418));
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000B6C);
                p.r[31] = 0x80143AA4;
                p.pc = 0x801388A8;
                return;
            }
            0x80143AA4 => {
                p.cycles += 2;
                p.r[31] = 0x80143AAC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014546C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143aac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80143AAC => {
                p.cycles += 31;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC424), 0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC424));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC430), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFC420), p.r[3]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3FC));
                p.r[2] = 0u32 | 0x401;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC40C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] | 0x800;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = 0x02000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = 0x01000000;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFC430));
                p.r[31] = 0x80143B28;
                p.pc = 0x8014546C;
                return;
            }
            0x80143B28 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80143B34;
            }
            0x80143B30 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80143B34;
            }
            0x80143B34 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143B44 => {
                p.cycles += 14;
                p.r[3] = 0x10000000;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                p.r[3] = p.r[3] | 0x7;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFC3EC));
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0xFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] == p.r[3];
                p.r[3] = 0xE1000000;
                p.pc = if b_taken { 0x80143BF0 } else { 0x80143B7C };
            }
            0x80143B7C => {
                p.cycles += 19;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3F0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = p.r[3] | 0x1000;
                p.r[2] = p.r[2] & 0x3FFF;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFC3EC));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] & 0x1000;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] & 0x8;
                p.pc = if b_taken { 0x80143BD0 } else { 0x80143BC8 };
            }
            0x80143BC8 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80143C1C;
            }
            0x80143BD0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x20000000;
                p.pc = if b_taken { 0x80143BE0 } else { 0x80143BD8 };
            }
            0x80143BD8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80143C1C;
            }
            0x80143BE0 => {
                p.cycles += 4;
                p.r[2] = p.r[2] | 0x504;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x80143C1C;
            }
            0x80143BF0 => {
                p.cycles += 3;
                p.r[2] = p.r[4] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x09000000;
                p.pc = if b_taken { 0x80143C18 } else { 0x80143BFC };
            }
            0x80143BFC => {
                p.cycles += 7;
                p.r[4] = p.r[4] | 0x1;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFC3F0));
                p.r[2] = 0u32 | 0x4;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80143C1C;
            }
            0x80143C18 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x3;
                p.pc = 0x80143C1C;
            }
            0x80143C1C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143C24 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[6] == 0u32;
                p.r[2] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80143C44 } else { 0x80143C30 };
            }
            0x80143C30 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80143C34;
            }
            0x80143C34 => {
                p.cycles += 4;
                p.w8(p.r[4].wrapping_add(0x00000000), p.r[5] as u8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80143C34 } else { 0x80143C44 };
                if p.cycles >= p.next_event { return; }
            }
            0x80143C44 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80143C50 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[16] == p.r[2];
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[19] as u16);
                p.pc = if b_taken { 0x80143CE0 } else { 0x80143C98 };
                if b_taken { return; }
            }
            0x80143C98 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80143CB4 } else { 0x80143CA4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

