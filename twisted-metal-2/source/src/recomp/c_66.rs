// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80137EA8 {
        if v_pc >= 0x80136F28 && v_pc <= 0x8013709C { f_80136f28(p); return; }
        if v_pc >= 0x801370B8 && v_pc <= 0x80137288 { f_801370b8(p); return; }
        if v_pc >= 0x801372C4 && v_pc <= 0x801374D0 { f_801372c4(p); return; }
        if v_pc >= 0x801374EC && v_pc <= 0x80137798 { f_801374ec(p); return; }
        if v_pc >= 0x801377AC && v_pc <= 0x801378B4 { f_801377ac(p); return; }
        if v_pc >= 0x801378BC && v_pc <= 0x801379FC { f_801378bc(p); return; }
        if v_pc >= 0x80137A00 && v_pc <= 0x80137C48 { f_80137a00(p); return; }
        if v_pc >= 0x80137C60 && v_pc <= 0x80137E9C { f_80137c60(p); return; }
    } else {
        if v_pc >= 0x80137EA8 && v_pc <= 0x80138050 { f_80137ea8(p); return; }
        if v_pc >= 0x80138068 && v_pc <= 0x80138240 { f_80138068(p); return; }
        if v_pc >= 0x8013826C && v_pc <= 0x801383B0 { f_8013826c(p); return; }
        if v_pc >= 0x801383CC && v_pc <= 0x80138570 { f_801383cc(p); return; }
        if v_pc >= 0x801385CC && v_pc <= 0x801386F8 { f_801385cc(p); return; }
        if v_pc >= 0x80138708 && v_pc <= 0x80138878 { f_80138708(p); return; }
        if v_pc >= 0x80138888 && v_pc <= 0x80138A14 { f_80138888(p); return; }
        if v_pc >= 0x80138A1C && v_pc <= 0x80138B40 { f_80138a1c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80136f28(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80136F28 => {
                p.cycles += 5;
                p.r[16] = 0x80130000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFDF84);
                p.r[4] = p.r[16].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[17] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80136F54 } else { 0x80136F3C };
            }
            0x80136F3C => {
                p.cycles += 2;
                let j_tgt = p.r[16];
                p.r[31] = 0x80136F44;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80136F44 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x80136F3C } else { 0x80136F54 };
                if p.cycles >= p.next_event { return; }
            }
            0x80136F54 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80136F6C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x80136F88;
                p.pc = 0x801220B0;
                return;
            }
            0x80136F88 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let j_tgt = p.r[3];
                p.r[31] = 0x80136F98;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80136F98 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x80136FA4;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137388;
                return;
            }
            0x80136FA4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80136FB8 => {
                p.cycles += 16;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000038C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000025C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[7]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80136FF8 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801370D0 } else { 0x80137018 };
                if b_taken { return; }
            }
            0x80137018 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80137024;
                p.pc = 0x80137620;
                return;
            }
            0x80137024 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E14));
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[2] << 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80137058 } else { 0x80137040 };
            }
            0x80137040 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x8013704C;
                p.pc = 0x80137620;
                return;
            }
            0x8013704C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[4] = p.r[2] << 3;
                p.pc = 0x8013705C;
            }
            0x80137058 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8013705C;
            }
            0x8013705C => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80137078 } else { 0x80137074 };
            }
            0x80137074 => {
                p.cycles += 1;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80137078;
            }
            0x80137078 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013709C } else { 0x80137098 };
            }
            0x80137098 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013709C;
            }
            0x8013709C => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[3] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                p.r[31] = 0x801370B8;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801370b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801370B8 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E0C));
                p.r[31] = 0x801370C8;
                p.pc = 0x800D3620;
                return;
            }
            0x801370C8 => {
                p.cycles += 2;
                p.pc = 0x801371EC;
            }
            0x801370D0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x801370DC;
                p.pc = 0x80137620;
                return;
            }
            0x801370DC => {
                p.cycles += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E20));
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80137118 } else { 0x801370FC };
            }
            0x801370FC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80137108;
                p.pc = 0x80137620;
                return;
            }
            0x80137108 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8013711C;
            }
            0x80137118 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8013711C;
            }
            0x8013711C => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80137138 } else { 0x80137134 };
            }
            0x80137134 => {
                p.cycles += 1;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80137138;
            }
            0x80137138 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[5]);
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013715C } else { 0x80137158 };
            }
            0x80137158 => {
                p.cycles += 1;
                p.r[8] = p.r[3].wrapping_add(0u32);
                p.pc = 0x8013715C;
            }
            0x8013715C => {
                p.cycles += 21;
                p.r[7] = 0x80180000;
                p.r[7] = p.r32(p.r[7].wrapping_add(0x00000BC8));
                                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[5] = 0u32 | 0x18;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x63;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                let j_tgt = p.r[2];
                p.r[31] = 0x801371B0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801371B0 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[31] = 0x801371C0;
                p.pc = 0x80160428;
                return;
            }
            0x801371C0 => {
                p.cycles += 11;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000BC8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801371EC;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x801371EC => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137200 => {
                p.cycles += 19;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000038C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000026C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[6] as u16);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013724C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x80137268;
                p.pc = 0x801220B0;
                return;
            }
            0x80137268 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x80137274;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80122078;
                return;
            }
            0x80137274 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137288 => {
                p.cycles += 15;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000038C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000027C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801372c4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801372C4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80137370 } else { 0x801372E8 };
            }
            0x801372E8 => {
                p.cycles += 2;
                p.r[31] = 0x801372F0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x801372F0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013733C } else { 0x80137300 };
            }
            0x80137300 => {
                p.cycles += 13;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000003E)) as u32;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00001260);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[7] = 0x80190000;
                p.r[7] = p.r[7].wrapping_add(0x00001254);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[31] = 0x80137334;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80113A14;
                return;
            }
            0x80137334 => {
                p.cycles += 2;
                p.pc = 0x80137370;
            }
            0x8013733C => {
                p.cycles += 13;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000003E)) as u32;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00001260);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[7] = 0x80190000;
                p.r[7] = p.r[7].wrapping_add(0x00001254);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[31] = 0x80137370;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801139D8;
                return;
            }
            0x80137370 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137388 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137394 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x0000028C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                p.r[31] = 0x801373C0;
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801142B0;
                return;
            }
            0x801373C0 => {
                p.cycles += 3;
                p.r[16] = p.r[16] & 0x1;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x801373D4 } else { 0x801373CC };
            }
            0x801373CC => {
                p.cycles += 2;
                p.r[31] = 0x801373D4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80145EC4;
                return;
            }
            0x801373D4 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801373EC => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000048)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r16(p.r[29].wrapping_add(0x00000040)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r16(p.r[29].wrapping_add(0x00000044)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x80137430;
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80123E98;
                return;
            }
            0x80137430 => {
                p.cycles += 13;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x0000028C);
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000034), p.r[20] as u8);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[21]);
                p.w8(p.r[16].wrapping_add(0x0000003C), p.r[17] as u8);
                p.w16(p.r[16].wrapping_add(0x0000003E), p.r[18] as u16);
                p.w16(p.r[16].wrapping_add(0x00000040), p.r[19] as u16);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xA1;
                p.r[31] = 0x80137464;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80114284;
                return;
            }
            0x80137464 => {
                p.cycles += 11;
                p.r[2] = p.r[16].wrapping_add(0u32);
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
            0x80137490 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = j_tgt;
                return;
            }
            0x801374A4 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000030), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801374B0 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801374C0;
                p.pc = 0x8012381C;
                return;
            }
            0x801374C0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801374D0 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x801374EC;
                p.pc = 0x80137620;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801374ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801374EC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80137514 } else { 0x801374F8 };
            }
            0x801374F8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80137504;
                p.pc = 0x80137620;
                return;
            }
            0x80137504 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80137514;
                p.r[5] = p.r[2] & 0xFFFF;
                p.pc = 0x80137614;
                return;
            }
            0x80137514 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137528 => {
                p.cycles += 18;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000038C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000002AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137570 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x8013758C;
                p.pc = 0x80137620;
                return;
            }
            0x8013758C => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801375B8 } else { 0x8013759C };
            }
            0x8013759C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x801375A8;
                p.pc = 0x80137620;
                return;
            }
            0x801375A8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[31] = 0x801375B8;
                p.r[5] = p.r[2] & 0xFFFF;
                p.pc = 0x80137614;
                return;
            }
            0x801375B8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801375CC => {
                p.cycles += 18;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000038C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000002BC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137614 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000210), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137620 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000210)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013762C => {
                p.cycles += 25;
                p.r[2] = 0x2AAA0000;
                p.r[2] = p.r[2] | 0xAAAB;
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = ((p.r[5] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_sub(p.r[3]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000094));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000098));
                                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000009C));
                                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137690 => {
                p.cycles += 45;
                p.r[5] = p.r16(p.r[4].wrapping_add(0x0000012A)) as u32;
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000128)) as u32;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r[2] << 6;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 5;
                p.r[6] = p.r[6] & 0xFFFF;
                p.r[3] = p.r[6] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000126)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000124)) as u32;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[3] = p.r[5] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r[6] & 0xFFFF;
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 3;
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000122)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000120)) as u32;
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.pc = j_tgt;
                return;
            }
            0x80137744 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000014)) as u32;
                                p.w8(p.r[3].wrapping_add(0x00000000), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013775C => {
                p.cycles += 15;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000037C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000002FC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w8(p.r[2].wrapping_add(0x00000014), p.r[7] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137798 => {
                p.cycles += 5;
                p.r[5] = p.r[5] & 0xFF;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000026)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801377ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801377AC => {
                p.cycles += 5;
                p.r[5] = p.r[5] & 0xFF;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.w8(p.r[4].wrapping_add(0x00000026), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801377C0 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000025)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801377CC => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000025), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801377D8 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000024)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801377E4 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000024), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801377F0 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000001D)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801377FC => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x0000001D), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137808 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137814 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137820 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.pc = if b_taken { 0x80137830 } else { 0x8013782C };
            }
            0x8013782C => {
                p.cycles += 1;
                p.r[6] = 0u32 | 0x6;
                p.pc = 0x80137830;
            }
            0x80137830 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000014), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013783C => {
                p.cycles += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = j_tgt;
                return;
            }
            0x80137854 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.w8(p.r[4].wrapping_add(0x0000000A), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137864 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8013786C;
            }
            0x8013786C => {
                p.cycles += 6;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.w8(p.r[2].wrapping_add(0x0000000A), p.r[5] as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 13 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8013786C } else { 0x80137884 };
                if p.cycles >= p.next_event { return; }
            }
            0x80137884 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013788C => {
                p.cycles += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = j_tgt;
                return;
            }
            0x801378A4 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.w8(p.r[4].wrapping_add(0x00000008), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801378B4 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801378BC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801378bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801378BC => {
                p.cycles += 6;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.w8(p.r[2].wrapping_add(0x00000008), p.r[5] as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 13 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801378BC } else { 0x801378D4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801378D4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801378DC => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801378E8 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801378F4 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137900 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000006), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013790C => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000005)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137918 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000005), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137924 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000004)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137930 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000004), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013793C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137948 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137954 => {
                p.cycles += 16;
                p.r[9] = p.r[4].wrapping_add(0u32);
                p.r[10] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000000));
                p.r[3] = p.r8(p.r[10].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[10].wrapping_add(0x00000005)) as u32;
                p.r[5] = p.r8(p.r[10].wrapping_add(0x00000006)) as u32;
                p.r[6] = p.r8(p.r[10].wrapping_add(0x00000007)) as u32;
                p.w32(p.r[9].wrapping_add(0x00000000), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[9].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[9].wrapping_add(0x00000006), p.r[5] as u8);
                p.w8(p.r[9].wrapping_add(0x00000007), p.r[6] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801379B8 } else { 0x80137994 };
            }
            0x80137994 => {
                p.cycles += 1;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                p.pc = 0x80137998;
            }
            0x80137998 => {
                p.cycles += 8;
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r[9].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000008), p.r[3] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                p.pc = if b_taken { 0x80137998 } else { 0x801379B8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801379B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000005)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801379EC } else { 0x801379C8 };
            }
            0x801379C8 => {
                p.cycles += 1;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                p.pc = 0x801379CC;
            }
            0x801379CC => {
                p.cycles += 8;
                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[9].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x0000000A), p.r[3] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000005)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                p.pc = if b_taken { 0x801379CC } else { 0x801379EC };
                if p.cycles >= p.next_event { return; }
            }
            0x801379EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80137A20 } else { 0x801379FC };
                if b_taken { return; }
            }
            0x801379FC => {
                p.cycles += 1;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                p.pc = 0x80137A00;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80137a00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80137A00 => {
                p.cycles += 8;
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[9].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000014), p.r[3] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                p.pc = if b_taken { 0x80137A00 } else { 0x80137A20 };
                if p.cycles >= p.next_event { return; }
            }
            0x80137A20 => {
                p.cycles += 18;
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000018));
                p.r[3] = p.r8(p.r[10].wrapping_add(0x0000001C)) as u32;
                p.r[4] = p.r8(p.r[10].wrapping_add(0x0000001D)) as u32;
                p.r[5] = p.r8(p.r[10].wrapping_add(0x0000001E)) as u32;
                p.r[6] = p.r32(p.r[10].wrapping_add(0x00000020));
                p.r[7] = p.r8(p.r[10].wrapping_add(0x00000024)) as u32;
                p.r[8] = p.r8(p.r[10].wrapping_add(0x00000025)) as u32;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x0000001C), p.r[3] as u8);
                p.w8(p.r[9].wrapping_add(0x0000001D), p.r[4] as u8);
                p.w8(p.r[9].wrapping_add(0x0000001E), p.r[5] as u8);
                p.w32(p.r[9].wrapping_add(0x00000020), p.r[6]);
                p.w8(p.r[9].wrapping_add(0x00000024), p.r[7] as u8);
                p.w8(p.r[9].wrapping_add(0x00000025), p.r[8] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80137A8C } else { 0x80137A68 };
            }
            0x80137A68 => {
                p.cycles += 1;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                p.pc = 0x80137A6C;
            }
            0x80137A6C => {
                p.cycles += 8;
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000026)) as u32;
                p.r[2] = p.r[9].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000026), p.r[3] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                p.pc = if b_taken { 0x80137A6C } else { 0x80137A8C };
                if p.cycles >= p.next_event { return; }
            }
            0x80137A8C => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[10].wrapping_add(0x00000028)) as u32;
                p.r[3] = p.r8(p.r[10].wrapping_add(0x00000029)) as u32;
                p.w8(p.r[9].wrapping_add(0x00000028), p.r[2] as u8);
                p.r[2] = p.r[9].wrapping_add(0u32);
                p.w8(p.r[9].wrapping_add(0x00000029), p.r[3] as u8);
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137AAC => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[31] = 0x80137AC8;
                p.pc = 0x80137F10;
                return;
            }
            0x80137AC8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137AD8 => {
                p.cycles += 14;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000037C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000030C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137B10 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80137B24;
                p.pc = 0x80137E78;
                return;
            }
            0x80137B24 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137B34 => {
                p.cycles += 13;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000037C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000031C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137B68 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80137B7C;
                p.pc = 0x80137EC8;
                return;
            }
            0x80137B7C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137B8C => {
                p.cycles += 13;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000037C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000032C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137BC0 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80137BDC;
                p.pc = 0x80137E44;
                return;
            }
            0x80137BDC => {
                p.cycles += 2;
                p.r[31] = 0x80137BE4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137FC4;
                return;
            }
            0x80137BE4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80137BF0;
                p.r[5] = p.r[16].wrapping_add(0x00000010);
                p.pc = 0x8014DA30;
                return;
            }
            0x80137BF0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137C04 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x000003AC);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x0000037C);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0x0000033C);
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[5]);
                p.r[31] = 0x80137C48;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x80138868;
                return;
            }
            0x80137C48 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80137c60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80137C60 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80137C74;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E8C;
                return;
            }
            0x80137C74 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137C84 => {
                p.cycles += 18;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000038C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000034C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137CCC => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80137CE0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E8C;
                return;
            }
            0x80137CE0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137CF0 => {
                p.cycles += 18;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000038C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000035C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137D38 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80137DD4 } else { 0x80137D58 };
            }
            0x80137D58 => {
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
                p.r[31] = 0x80137D9C;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80137D9C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80137DA8;
                p.pc = 0x80160428;
                return;
            }
            0x80137DA8 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80137DD4;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80137DD4 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137DE8 => {
                p.cycles += 17;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x000003AC);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000039C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0x0000036C);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000001C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137E2C => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000958), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137E38 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x0000092C), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137E44 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137E50 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137E5C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137E78 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                p.pc = if b_taken { 0x80137E9C } else { 0x80137E98 };
            }
            0x80137E98 => {
                p.cycles += 1;
                p.on_break(0x80137E98);
                return;
            }
            0x80137E9C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80137EB4 } else { 0x80137EA8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80137ea8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80137EA8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80137EB4 } else { 0x80137EB0 };
            }
            0x80137EB0 => {
                p.cycles += 1;
                p.on_break(0x80137EB0);
                return;
            }
            0x80137EB4 => {
                p.cycles += 5;
                p.r[3] = p.hi;
                                p.w32(p.r[4].wrapping_add(0x00000034), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137EC8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80137EE4 } else { 0x80137EE0 };
            }
            0x80137EE0 => {
                p.cycles += 1;
                p.on_break(0x80137EE0);
                return;
            }
            0x80137EE4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80137EFC } else { 0x80137EF0 };
            }
            0x80137EF0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80137EFC } else { 0x80137EF8 };
            }
            0x80137EF8 => {
                p.cycles += 1;
                p.on_break(0x80137EF8);
                return;
            }
            0x80137EFC => {
                p.cycles += 5;
                p.r[3] = p.hi;
                                p.w32(p.r[4].wrapping_add(0x00000034), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137F10 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000034), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137F1C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137F28 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137F34 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[6]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[7]);
                p.w16(p.r[4].wrapping_add(0x0000001C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000001E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000020), p.r[8] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137F60 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.r[5] = p.r[5] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80137F84;
                p.r[6] = p.r[6] & 0xFFFF;
                p.pc = 0x80123E98;
                return;
            }
            0x80137F84 => {
                p.cycles += 11;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4C4);
                p.w32(p.r[2].wrapping_add(0x00000030), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000034), p.r[17]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137FB0 => {
                p.cycles += 5;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w16(p.r[2].wrapping_add(0x00000000), p.r[5] as u16);
                p.w32(p.r[2].wrapping_add(0x00000004), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137FC4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80137FD0 => {
                p.cycles += 31;
                p.r[12] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x00010000;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[13] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000D58));
                p.r[9] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                p.r[4] = p.r[4] | 0x2C00;
                p.r[3] = 0x00010000;
                p.r[5] = p.r[5] ^ 0x1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[12].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[12].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[12].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[12].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[12].wrapping_add(0x00000020), p.r[5]);
                p.w32(p.r[12].wrapping_add(0x0000002C), 0u32);
                p.w16(p.r[12].wrapping_add(0x00000010), p.r[6] as u16);
                p.w16(p.r[12].wrapping_add(0x00000012), p.r[7] as u16);
                p.w16(p.r[12].wrapping_add(0x00000014), p.r[8] as u16);
                p.w16(p.r[12].wrapping_add(0x00000016), p.r[13] as u16);
                p.w16(p.r[12].wrapping_add(0x00000018), p.r[10] as u16);
                p.w16(p.r[12].wrapping_add(0x0000001A), p.r[11] as u16);
                p.w16(p.r[12].wrapping_add(0x0000001C), p.r[8] as u16);
                p.w16(p.r[12].wrapping_add(0x0000001E), p.r[13] as u16);
                let b_taken = p.r[9] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x80138050 } else { 0x8013804C };
            }
            0x8013804C => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x18;
                p.pc = 0x80138050;
            }
            0x80138050 => {
                p.cycles += 6;
                p.w16(p.r[12].wrapping_add(0x00000024), p.r[6] as u16);
                p.w16(p.r[12].wrapping_add(0x00000026), p.r[7] as u16);
                p.w16(p.r[12].wrapping_add(0x00000028), p.r[2] as u16);
                p.w16(p.r[12].wrapping_add(0x0000002A), p.r[13] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138068(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80138068 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80138088;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80139498;
                return;
            }
            0x80138088 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000006E0), 0u32);
                p.r[31] = 0x80138094;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801396C8;
                return;
            }
            0x80138094 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006E4));
                p.r[31] = 0x801380A0;
                p.r[5] = 0u32 | 0x20;
                p.pc = 0x8013A540;
                return;
            }
            0x801380A0 => {
                p.cycles += 6;
                p.r[4] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801380B8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x8013DB10;
                return;
            }
            0x801380B8 => {
                p.cycles += 2;
                p.r[31] = 0x801380C0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80138478;
                return;
            }
            0x801380C0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801380D8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80138110 } else { 0x801380EC };
            }
            0x801380EC => {
                p.cycles += 5;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFB888));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80138110 } else { 0x80138100 };
            }
            0x80138100 => {
                p.cycles += 2;
                p.r[31] = 0x80138108;
                p.pc = 0x8013DD78;
                return;
            }
            0x80138108 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFB888), 0u32);
                p.pc = 0x80138110;
            }
            0x80138110 => {
                p.cycles += 6;
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x000014C4));
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x000014DC);
                p.r[31] = 0x80138128;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801416F4;
                return;
            }
            0x80138128 => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0x80190000;
                p.r[5] = p.r16(p.r[5].wrapping_add(0x000014E0)) as u32;
                p.r[6] = 0x80190000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x000014D8));
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[4] = p.r[6] << 3;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x000014C8)) as i16 as i32) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x000014CC)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[5] << 16;
                p.pc = if b_taken { 0x801381AC } else { 0x80138178 };
            }
            0x80138178 => {
                p.cycles += 11;
                p.r[2] = 0x80190000;
                p.r[2] = (p.r16(p.r[2].wrapping_add(0x000014E2)) as i16 as i32) as u32;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[2]);
                p.r[4] = 0x80190000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x000014C4));
                p.r[5] = p.lo;
                p.r[2] = p.r[5] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x801381A4;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.pc = 0x80139644;
                return;
            }
            0x801381A4 => {
                p.cycles += 2;
                p.pc = 0x801381F0;
            }
            0x801381AC => {
                p.cycles += 17;
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x000014E4), p.r[2]);
                p.r[2] = if p.r[6] < 0x00000001 { 1 } else { 0 };
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x000014D8), p.r[2]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[1].wrapping_add(0x000014C8)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000000), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000014CA)) as u32;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x000014DE), p.r[2] as u16);
                p.pc = 0x801381F0;
            }
            0x801381F0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80138204 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00800000;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013822C;
            }
            0x8013822C => {
                p.cycles += 2;
                p.r[31] = 0x80138234;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801382A8;
                return;
            }
            0x80138234 => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[17] == 0u32;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8013827C } else { 0x80138240 };
                if b_taken { return; }
            }
            0x80138240 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x8013826C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80139B9C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013826c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013826C => {
                p.cycles += 2;
                p.r[31] = 0x80138274;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013DB98;
                return;
            }
            0x80138274 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80138288;
            }
            0x8013827C => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013822C } else { 0x80138284 };
                if b_taken { return; }
            }
            0x80138284 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80138288;
            }
            0x80138288 => {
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
            0x801382A8 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x00800000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x801382CC;
            }
            0x801382CC => {
                p.cycles += 2;
                p.r[31] = 0x801382D4;
                p.r[5] = p.r[29].wrapping_add(0x00000014);
                p.pc = 0x8013DC94;
                return;
            }
            0x801382D4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801382EC } else { 0x801382DC };
            }
            0x801382DC => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801382CC } else { 0x801382E4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801382E4 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801383B0;
            }
            0x801382EC => {
                p.cycles += 9;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = if p.r[2] < p.r[18] { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x0000034C), p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80138314 } else { 0x80138310 };
            }
            0x80138310 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x000006E0), p.r[2]);
                p.pc = 0x80138314;
            }
            0x80138314 => {
                p.cycles += 5;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000350));
                                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8013833C } else { 0x80138328 };
            }
            0x80138328 => {
                p.cycles += 5;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000354));
                                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8013834C } else { 0x8013833C };
            }
            0x8013833C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000012)) as u32;
                p.w32(p.r[28].wrapping_add(0x00000350), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000354), p.r[3]);
                p.pc = 0x8013834C;
            }
            0x8013834C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013837C } else { 0x8013835C };
            }
            0x8013835C => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000350));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x80138380;
            }
            0x8013837C => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000350));
                p.pc = 0x80138380;
            }
            0x80138380 => {
                p.cycles += 12;
                                p.w16(p.r[17].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000354));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w16(p.r[17].wrapping_add(0x0000001E), p.r[4] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000001E)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000016), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[4] as u16);
                p.pc = 0x801383B0;
            }
            0x801383B0 => {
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801383cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801383CC => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[2] = 0x00800000;
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80138468 } else { 0x801383E8 };
            }
            0x801383E8 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x801383EC;
            }
            0x801383EC => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80138458 } else { 0x8013840C };
            }
            0x8013840C => {
                p.cycles += 19;
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000026), p.r[2] as u16);
                p.pc = 0x80138458;
            }
            0x80138458 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000002C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801383EC } else { 0x80138468 };
                if p.cycles >= p.next_event { return; }
            }
            0x80138468 => {
                p.cycles += 4;
                p.w32(p.r[4].wrapping_add(0x0000002C), 0u32);
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80138478 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = 0u32 | 0x15;
                p.pc = 0x8013848C;
            }
            0x8013848C => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80138498;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A72C;
                return;
            }
            0x80138498 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x15;
                p.pc = if b_taken { 0x8013848C } else { 0x801384A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801384A0 => {
                p.cycles += 2;
                p.r[31] = 0x801384A8;
                p.r[4] = 0u32 | 0x1C0;
                p.pc = 0x8013D9B4;
                return;
            }
            0x801384A8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801384A0 } else { 0x801384B0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801384B0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801384C4 => {
                p.cycles += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.r[22] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[17] = p.r[7] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.w8(p.r[28].wrapping_add(0x000006D8), p.r[7] as u8);
                let b_taken = p.r[17] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000038), p.r[6] as u8);
                p.pc = if b_taken { 0x80138520 } else { 0x8013851C };
            }
            0x8013851C => {
                p.cycles += 1;
                p.r[22] = 0u32 | 0x3;
                p.pc = 0x80138520;
            }
            0x80138520 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x8013852C;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013CF8C;
                return;
            }
            0x8013852C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8013853C } else { 0x80138534 };
            }
            0x80138534 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80138750;
                return;
            }
            0x8013853C => {
                p.cycles += 9;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000D58));
                p.r[6] = 0u32 | 0x1;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x000014B8);
                p.w32(p.r[28].wrapping_add(0x000006E4), p.r[2]);
                p.r[31] = 0x80138560;
                p.r[19] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80145EF8;
                return;
            }
            0x80138560 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7F;
                p.r[31] = 0x80138570;
                p.r[6] = 0u32 | 0x7F;
                p.pc = 0x80145F8C;
                return;
            }
            0x80138570 => {
                p.cycles += 23;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000021)) as u32;
                p.r[4] = p.r8(p.r[29].wrapping_add(0x00000022)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.w8(p.r[28].wrapping_add(0x000006DC), p.r[2] as u8);
                p.w8(p.r[28].wrapping_add(0x000006DD), p.r[3] as u8);
                p.w8(p.r[28].wrapping_add(0x000006DE), p.r[4] as u8);
                p.r[5] = p.r8(p.r[8].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000084));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000088));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x0000008C));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801385CC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[8]);
                p.pc = 0x80137FD0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801385cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801385CC => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x000010B0);
                p.r[5] = 0x80140000;
                p.r[5] = p.r[5].wrapping_add(0xFFFF80D8);
                p.r[31] = 0x801385E4;
                p.pc = 0x80138068;
                return;
            }
            0x801385E4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801385F0;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80138204;
                return;
            }
            0x801385F0 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80138718 } else { 0x801385F8 };
                if b_taken { return; }
            }
            0x801385F8 => {
                p.cycles += 8;
                p.r[2] = 0x80190000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000014C0));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x80138618;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801395C8;
                return;
            }
            0x80138618 => {
                p.cycles += 10;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000028)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[16].wrapping_add(0x0000002A)) as i16 as i32) as u32;
                                p.op_mult(p.r[5], p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[5] = p.lo;
                p.r[2] = p.r[5] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x80138640;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.pc = 0x80139644;
                return;
            }
            0x80138640 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013864C;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80138204;
                return;
            }
            0x8013864C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80138658;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801383CC;
                return;
            }
            0x80138658 => {
                p.cycles += 2;
                p.r[31] = 0x80138660;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80138660 => {
                p.cycles += 8;
                p.r[2] = 0x80190000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000014D8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[5] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w8(p.r[8].wrapping_add(0x00000000), p.r[5] as u8);
                let b_taken = p.r[19] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80138694 } else { 0x80138680 };
            }
            0x80138680 => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[30]);
                p.w8(p.r[2].wrapping_add(0x00000011), p.r[3] as u8);
                p.pc = 0x80138694;
            }
            0x80138694 => {
                p.cycles += 5;
                p.r[4] = p.r[5] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[4] = p.r[4] << 2;
                p.r[31] = 0x801386A8;
                p.r[4] = p.r[30].wrapping_add(p.r[4]);
                p.pc = 0x80141BA0;
                return;
            }
            0x801386A8 => {
                p.cycles += 2;
                p.r[31] = 0x801386B0;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80141430;
                return;
            }
            0x801386B0 => {
                p.cycles += 2;
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x801386C0 } else { 0x801386B8 };
            }
            0x801386B8 => {
                p.cycles += 2;
                p.r[31] = 0x801386C0;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80144258;
                return;
            }
            0x801386C0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000006E0));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x801386F0 } else { 0x801386D0 };
            }
            0x801386D0 => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x801385F0 } else { 0x801386D8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801386D8 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000034C));
                p.r[5] = p.r[21].wrapping_add(0u32);
                let j_tgt = p.r[20];
                p.r[31] = 0x801386E8;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801386E8 => {
                p.cycles += 2;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801385F0;
                if p.cycles >= p.next_event { return; }
            }
            0x801386F0 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80138718 } else { 0x801386F8 };
                if b_taken { return; }
            }
            0x801386F8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000006E0));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80138718 } else { 0x80138708 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138708(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80138708 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x80138720 } else { 0x80138718 };
            }
            0x80138718 => {
                p.cycles += 2;
                p.r[23] = 0u32 | 0x1;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = 0x80138720;
            }
            0x80138720 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80138570 } else { 0x80138728 };
                if b_taken { return; }
            }
            0x80138728 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80138734;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x80138734 => {
                p.cycles += 2;
                p.r[31] = 0x8013873C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801396C8;
                return;
            }
            0x8013873C => {
                p.cycles += 2;
                p.r[31] = 0x80138744;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013AB4C;
                return;
            }
            0x80138744 => {
                p.cycles += 2;
                p.r[31] = 0x8013874C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8013A6FC;
                return;
            }
            0x8013874C => {
                p.cycles += 1;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80138750;
            }
            0x80138750 => {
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
            0x80138784 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013878C => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000EE4);
                p.r[3] = 0x80200000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFAD48);
                p.pc = 0x8013879C;
            }
            0x8013879C => {
                p.cycles += 5;
                p.w32(p.r[2].wrapping_add(0x00000000), 0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000004);
                p.r[1] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.pc = if b_taken { 0x8013879C } else { 0x801387B0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801387B0 => {
                p.cycles += 28;
                p.r[2] = 0u32.wrapping_add(0x00000004);
                                                                                p.r[4] = 0x80140000;
                p.r[4] = p.r[4].wrapping_add(0xFFFF8838);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[8] = 0x80000000;
                p.r[29] = p.r[2] | p.r[8];
                p.r[4] = 0x80200000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFAD48);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4] >> 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0CC));
                                p.r[5] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_sub(p.r[4]);
                p.r[4] = p.r[4] | p.r[8];
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000010BC), p.r[31]);
                p.r[28] = 0x80180000;
                p.r[28] = p.r[28].wrapping_add(0x000009D4);
                p.r[30] = p.r[29].wrapping_add(0u32);
                p.r[31] = 0x80138820;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x80145E10;
                return;
            }
            0x80138820 => {
                p.cycles += 5;
                p.r[31] = 0x80180000;
                p.r[31] = p.r32(p.r[31].wrapping_add(0x000010BC));
                                p.r[31] = 0x80138834;
                p.pc = 0x8012C8DC;
                return;
            }
            0x80138834 => {
                p.cycles += 1;
                p.on_break(0x80138834);
                return;
            }
            0x80138838 => {
                p.cycles += 4;
                                                                                p.pc = 0x80138848;
            }
            0x80138848 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000B0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000038);
                p.pc = j_tgt;
                return;
            }
            0x80138858 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000000E);
                p.pc = j_tgt;
                return;
            }
            0x80138868 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000019);
                p.pc = j_tgt;
                return;
            }
            0x80138878 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000002A);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138888(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80138888 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000002F);
                p.pc = j_tgt;
                return;
            }
            0x80138898 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x00000030);
                p.pc = j_tgt;
                return;
            }
            0x801388A8 => {
                p.cycles += 3;
                p.r[10] = 0u32.wrapping_add(0x000000A0);
                let j_tgt = p.r[10];
                p.r[9] = 0u32.wrapping_add(0x0000003F);
                p.pc = j_tgt;
                return;
            }
            0x801388B8 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFD80);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000280), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000288), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x0000028C), p.r[7]);
                p.r[8] = p.r[5].wrapping_add(0u32);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000000)) as i8 as i32) as u32;
                p.r[10] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[2] == 0u32;
                p.r[12] = p.r[29].wrapping_add(0x00000288);
                p.pc = if b_taken { 0x801393D4 } else { 0x801388E0 };
                if b_taken { return; }
            }
            0x801388E0 => {
                p.cycles += 22;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[30]);
                p.r[30] = 0u32.wrapping_add(0x00000064);
                p.r[23] = 0u32.wrapping_add(0x0000006E);
                p.r[22] = 0u32.wrapping_add(0xFFFFFFFB);
                p.r[21] = 0u32.wrapping_add(0x00000023);
                p.r[20] = 0u32.wrapping_add(0xFFFFFFFD);
                p.r[19] = 0u32.wrapping_add(0x0000002B);
                p.r[18] = 0u32.wrapping_add(0x0000002D);
                p.r[17] = 0u32.wrapping_add(0xFFFFFFBF);
                p.r[16] = 0u32.wrapping_add(0xFFFFFFF7);
                p.r[11] = 0u32.wrapping_add(0x00000030);
                p.r[13] = 0u32.wrapping_add(0x00000020);
                p.r[31] = 0u32.wrapping_add(0xFFFFFFFE);
                p.r[1] = 0u32.wrapping_add(0x00000025);
                p.pc = 0x80138938;
            }
            0x80138938 => {
                p.cycles += 2;
                let b_taken = p.r[2] == p.r[1];
                p.pc = if b_taken { 0x8013894C } else { 0x80138940 };
            }
            0x80138940 => {
                p.cycles += 3;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000280));
                let b_taken = 0u32 == 0u32;
                p.r[9] = p.r[14].wrapping_add(p.r[10]);
                p.pc = if b_taken { 0x801391EC } else { 0x8013894C };
                if b_taken { return; }
            }
            0x8013894C => {
                p.cycles += 11;
                p.r[24] = 0x80160000;
                p.r[24] = p.r[24].wrapping_add(0x0000496C);
                p.r[1] = p.r32(p.r[24].wrapping_add(0x00000000));
                p.r[15] = p.r[29].wrapping_add(0x00000054);
                p.w32(p.r[15].wrapping_add(0x00000000), p.r[1]);
                p.r[25] = p.r32(p.r[24].wrapping_add(0x00000004));
                p.r[7] = p.r[29].wrapping_add(0x00000268);
                p.w32(p.r[15].wrapping_add(0x00000004), p.r[25]);
                p.r[1] = p.r32(p.r[24].wrapping_add(0x00000008));
                                p.w32(p.r[15].wrapping_add(0x00000008), p.r[1]);
                p.pc = 0x80138978;
            }
            0x80138978 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                let b_taken = p.r[2] != p.r[18];
                p.pc = if b_taken { 0x801389A0 } else { 0x80138988 };
            }
            0x80138988 => {
                p.cycles += 6;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[15] = p.r[14] & p.r[31];
                p.r[24] = p.r[15] | 0x1;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[24]);
                p.pc = if b_taken { 0x80138978 } else { 0x801389A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801389A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[19];
                p.pc = if b_taken { 0x801389C0 } else { 0x801389A8 };
            }
            0x801389A8 => {
                p.cycles += 6;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[14] = p.r[25] & p.r[20];
                p.r[15] = p.r[14] | 0x2;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[15]);
                p.pc = if b_taken { 0x80138978 } else { 0x801389C0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801389C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[13];
                p.pc = if b_taken { 0x801389D0 } else { 0x801389C8 };
            }
            0x801389C8 => {
                p.cycles += 2;
                let b_taken = 0u32 == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000055), p.r[13] as u8);
                p.pc = if b_taken { 0x80138978 } else { 0x801389D0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801389D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[21];
                p.pc = if b_taken { 0x801389F0 } else { 0x801389D8 };
            }
            0x801389D8 => {
                p.cycles += 6;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[25] = p.r[24] & p.r[22];
                p.r[14] = p.r[25] | 0x4;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[14]);
                p.pc = if b_taken { 0x80138978 } else { 0x801389F0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801389F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[11];
                p.r[1] = 0u32.wrapping_add(0x0000002A);
                p.pc = if b_taken { 0x80138A14 } else { 0x801389F8 };
            }
            0x801389F8 => {
                p.cycles += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[24] = p.r[15] & p.r[16];
                p.r[25] = p.r[24] | 0x8;
                let b_taken = 0u32 == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[25]);
                p.pc = if b_taken { 0x80138978 } else { 0x80138A10 };
                if p.cycles >= p.next_event { return; }
            }
            0x80138A10 => {
                p.cycles += 1;
                p.r[1] = 0u32.wrapping_add(0x0000002A);
                p.pc = 0x80138A14;
            }
            0x80138A14 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138A64 } else { 0x80138A1C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80138a1c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80138A1C => {
                p.cycles += 7;
                p.r[14] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[14]);
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000058));
                                let b_taken = (p.r[15] as i32) >= 0;
                p.pc = if b_taken { 0x80138A54 } else { 0x80138A38 };
            }
            0x80138A38 => {
                p.cycles += 7;
                p.r[24] = p.r32(p.r[29].wrapping_add(0x00000054));
                                p.r[25] = p.r[24] & p.r[31];
                p.r[14] = p.r[25] | 0x1;
                p.r[24] = 0u32.wrapping_sub(p.r[15]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[14]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[24]);
                p.pc = 0x80138A54;
            }
            0x80138A54 => {
                p.cycles += 3;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80138AAC } else { 0x80138A60 };
            }
            0x80138A60 => {
                p.cycles += 1;
                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                p.pc = 0x80138A64;
            }
            0x80138A64 => {
                p.cycles += 2;
                let b_taken = p.r[1] != 0u32;
                p.r[1] = if (p.r[2] as i32) < 58 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138AAC } else { 0x80138A6C };
            }
            0x80138A6C => {
                p.cycles += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[1] = 0u32.wrapping_add(0x0000002E);
                p.pc = if b_taken { 0x80138AB0 } else { 0x80138A74 };
            }
            0x80138A74 => {
                p.cycles += 13;
                p.r[25] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[14] = p.r[25] << 2;
                p.r[14] = p.r[14].wrapping_add(p.r[25]);
                p.r[14] = p.r[14] << 1;
                p.r[15] = p.r[14].wrapping_add(p.r[2]);
                p.r[24] = p.r[15].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[24]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[1] = if (p.r[2] as i32) < 58 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138AAC } else { 0x80138AA8 };
            }
            0x80138AA8 => {
                p.cycles += 2;
                let b_taken = p.r[1] != 0u32;
                p.r[1] = 0u32.wrapping_add(0x0000002E);
                p.pc = if b_taken { 0x80138A74 } else { 0x80138AB0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80138AAC => {
                p.cycles += 1;
                p.r[1] = 0u32.wrapping_add(0x0000002E);
                p.pc = 0x80138AB0;
            }
            0x80138AB0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138B58 } else { 0x80138AB8 };
                if b_taken { return; }
            }
            0x80138AB8 => {
                p.cycles += 4;
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                p.r[1] = 0u32.wrapping_add(0x0000002A);
                let b_taken = p.r[2] != p.r[1];
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80138AE0 } else { 0x80138AC8 };
            }
            0x80138AC8 => {
                p.cycles += 6;
                p.r[25] = p.r32(p.r[12].wrapping_add(0x00000000));
                p.r[12] = p.r[12].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[25]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000001)) as i8 as i32) as u32;
                let b_taken = 0u32 == 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80138B30 } else { 0x80138AE0 };
            }
            0x80138AE0 => {
                p.cycles += 3;
                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[1] = if (p.r[2] as i32) < 58 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138B30 } else { 0x80138AEC };
            }
            0x80138AEC => {
                p.cycles += 2;
                let b_taken = p.r[1] == 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138B34 } else { 0x80138AF4 };
            }
            0x80138AF4 => {
                p.cycles += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = 0x80138AF8;
            }
            0x80138AF8 => {
                p.cycles += 12;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[15] = p.r[14] << 2;
                p.r[15] = p.r[15].wrapping_add(p.r[14]);
                p.r[15] = p.r[15] << 1;
                p.r[24] = p.r[15].wrapping_add(p.r[2]);
                p.r[25] = p.r[24].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[25]);
                p.r[2] = (p.r8(p.r[8].wrapping_add(0x00000000)) as i8 as i32) as u32;
                                p.r[1] = if (p.r[2] as i32) < 48 { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[1] = if (p.r[2] as i32) < 58 { 1 } else { 0 };
                p.pc = if b_taken { 0x80138B30 } else { 0x80138B28 };
            }
            0x80138B28 => {
                p.cycles += 2;
                let b_taken = p.r[1] != 0u32;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = if b_taken { 0x80138AF8 } else { 0x80138B30 };
                if p.cycles >= p.next_event { return; }
            }
            0x80138B30 => {
                p.cycles += 1;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.pc = 0x80138B34;
            }
            0x80138B34 => {
                p.cycles += 3;
                                let b_taken = (p.r[14] as i32) < 0;
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = if b_taken { 0x80138B58 } else { 0x80138B40 };
                if b_taken { return; }
            }
            0x80138B40 => {
                p.cycles += 6;
                p.r[15] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[1] = 0u32.wrapping_add(0xFFFFFFEF);
                p.r[24] = p.r[15] & p.r[1];
                p.r[25] = p.r[24] | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[25]);
                p.r[14] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.pc = 0x80138B58;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

