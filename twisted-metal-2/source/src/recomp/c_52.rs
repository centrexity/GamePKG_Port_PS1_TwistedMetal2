// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80121D38 {
        if v_pc >= 0x80120EA4 && v_pc <= 0x80121078 { f_80120ea4(p); return; }
        if v_pc >= 0x801210B0 && v_pc <= 0x80121264 { f_801210b0(p); return; }
        if v_pc >= 0x80121274 && v_pc <= 0x8012140C { f_80121274(p); return; }
        if v_pc >= 0x80121430 && v_pc <= 0x801215C4 { f_80121430(p); return; }
        if v_pc >= 0x801215D8 && v_pc <= 0x80121764 { f_801215d8(p); return; }
        if v_pc >= 0x8012179C && v_pc <= 0x80121990 { f_8012179c(p); return; }
        if v_pc >= 0x801219A8 && v_pc <= 0x80121B30 { f_801219a8(p); return; }
        if v_pc >= 0x80121B64 && v_pc <= 0x80121D18 { f_80121b64(p); return; }
    } else {
        if v_pc >= 0x80121D38 && v_pc <= 0x80121EA0 { f_80121d38(p); return; }
        if v_pc >= 0x80121EAC && v_pc <= 0x80121F58 { f_80121eac(p); return; }
        if v_pc >= 0x80121F60 && v_pc <= 0x801220EC { f_80121f60(p); return; }
        if v_pc >= 0x801220F4 && v_pc <= 0x8012228C { f_801220f4(p); return; }
        if v_pc >= 0x80122298 && v_pc <= 0x80122404 { f_80122298(p); return; }
        if v_pc >= 0x80122418 && v_pc <= 0x80122644 { f_80122418(p); return; }
        if v_pc >= 0x80122654 && v_pc <= 0x801227B8 { f_80122654(p); return; }
        if v_pc >= 0x801227BC && v_pc <= 0x801228FC { f_801227bc(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80120ea4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80120EA4 => {
                p.cycles += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000100);
                p.r[2] = if (p.r[23] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80120EBC } else { 0x80120EB4 };
            }
            0x80120EB4 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x80120DA4 } else { 0x80120EBC };
                if b_taken { return; }
            }
            0x80120EBC => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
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
            0x80120EF4 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.r[6] = 0x7FFE0000;
                p.r[6] = p.r[6] | 0x63C0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x0000067C), p.r[5]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = 0x50530000;
                p.r[2] = p.r[2] | 0x5844;
                let b_taken = p.r[3] == p.r[2];
                p.r[20] = p.r[17].wrapping_add(p.r[6]);
                p.pc = if b_taken { 0x80120F3C } else { 0x80120F34 };
            }
            0x80120F34 => {
                p.cycles += 2;
                p.r[31] = 0x80120F3C;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80138848;
                return;
            }
            0x80120F3C => {
                p.cycles += 5;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x43;
                let b_taken = p.r[3] == p.r[2];
                p.r[17] = p.r[17].wrapping_add(0x0000000C);
                p.pc = if b_taken { 0x80120F5C } else { 0x80120F50 };
            }
            0x80120F50 => {
                p.cycles += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFF4);
                p.r[31] = 0x80120F5C;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80138848;
                return;
            }
            0x80120F5C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[31] = 0x80120F68;
                p.pc = 0x8015166C;
                return;
            }
            0x80120F68 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000008);
                p.w32(p.r[28].wrapping_add(0x00000678), p.r[2]);
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[18] = 0u32.wrapping_add(0u32);
                let b_taken = p.r[19] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80120FC8 } else { 0x80120F84 };
            }
            0x80120F84 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.r[16] = p.r[2].wrapping_add(p.r[20]);
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80120FC8 } else { 0x80120F98 };
            }
            0x80120F98 => {
                p.cycles += 2;
                p.r[31] = 0x80120FA0;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80120FEC;
                return;
            }
            0x80120FA0 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000678));
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0x00001DB0);
                p.r[31] = 0x80120FBC;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8014ABF8;
                return;
            }
            0x80120FBC => {
                p.cycles += 3;
                p.r[2] = if p.r[18] < p.r[19] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80120F84 } else { 0x80120FC8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80120FC8 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80120FEC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.r[17] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.r[19] = 0u32 | 0xB1;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80121018;
            }
            0x80121018 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[16] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x801214D4 } else { 0x80121038 };
                if b_taken { return; }
            }
            0x80121038 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = if p.r[3] < 0x0000000D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x801214D4 } else { 0x80121050 };
                if b_taken { return; }
            }
            0x80121050 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF350));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80121068 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.pc = if b_taken { 0x8012134C } else { 0x80121078 };
                if b_taken { return; }
            }
            0x80121078 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x801210B0;
                p.pc = 0x80120744;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801210b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801210B0 => {
                p.cycles += 2;
                p.pc = 0x8012134C;
                return;
            }
            0x801210B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x801210C8 };
                if b_taken { return; }
            }
            0x801210C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000014)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x801210D8 };
                if b_taken { return; }
            }
            0x801210D8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x801210E8;
            }
            0x801210E8 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000014)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801210E8 } else { 0x8012111C };
                if p.cycles >= p.next_event { return; }
            }
            0x8012111C => {
                p.cycles += 2;
                p.pc = 0x801213BC;
                return;
            }
            0x80121124 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801211AC } else { 0x80121134 };
            }
            0x80121134 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801211AC } else { 0x80121144 };
            }
            0x80121144 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[17] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80121154;
            }
            0x80121154 => {
                p.cycles += 22;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000010));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80121154 } else { 0x801211AC };
                if p.cycles >= p.next_event { return; }
            }
            0x801211AC => {
                p.cycles += 3;
                p.w8(p.r[7].wrapping_add(0x00000001), p.r[19] as u8);
                p.pc = 0x801214D4;
                return;
            }
            0x801211B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x801211C8 };
                if b_taken { return; }
            }
            0x801211C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012121C } else { 0x801211D8 };
            }
            0x801211D8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x801211E8;
            }
            0x801211E8 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x0000000B)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801211E8 } else { 0x8012121C };
                if p.cycles >= p.next_event { return; }
            }
            0x8012121C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801213BC } else { 0x8012122C };
                if b_taken { return; }
            }
            0x8012122C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[6].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x801213BC;
                return;
            }
            0x80121244 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x80121254 };
                if b_taken { return; }
            }
            0x80121254 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x80121264 };
                if b_taken { return; }
            }
            0x80121264 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80121274;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121274(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80121274 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000012)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80121274 } else { 0x801212A8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801212A8 => {
                p.cycles += 2;
                p.pc = 0x801213BC;
            }
            0x801212B0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x801212C0 };
            }
            0x801212C0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000026)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x801212D0 };
            }
            0x801212D0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x801212E0;
            }
            0x801212E0 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000026)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801212E0 } else { 0x80121314 };
                if p.cycles >= p.next_event { return; }
            }
            0x80121314 => {
                p.cycles += 2;
                p.pc = 0x801213BC;
            }
            0x8012131C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.pc = if b_taken { 0x801214D4 } else { 0x8012132C };
                if b_taken { return; }
            }
            0x8012132C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801214D4 } else { 0x8012133C };
                if b_taken { return; }
            }
            0x8012133C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.pc = 0x8012134C;
            }
            0x8012134C => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[19] as u8);
                p.pc = 0x801214D4;
                return;
            }
            0x80121358 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x80121368 };
            }
            0x80121368 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801213BC } else { 0x80121378 };
            }
            0x80121378 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80121388;
            }
            0x80121388 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000006)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80121388 } else { 0x801213BC };
                if p.cycles >= p.next_event { return; }
            }
            0x801213BC => {
                p.cycles += 3;
                p.w8(p.r[6].wrapping_add(0x00000001), p.r[19] as u8);
                p.pc = 0x801214D4;
                return;
            }
            0x801213C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012145C } else { 0x801213D8 };
                if b_taken { return; }
            }
            0x801213D8 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80121430 } else { 0x80121408 };
                if b_taken { return; }
            }
            0x80121408 => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012140C;
            }
            0x8012140C => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8012140C } else { 0x80121430 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121430(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80121430 => {
                p.cycles += 11;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[2] = p.r[17] << 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[2] = p.r[17] << 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.pc = 0x8012145C;
            }
            0x8012145C => {
                p.cycles += 3;
                p.w8(p.r[5].wrapping_add(0x00000001), p.r[19] as u8);
                p.pc = 0x801214D4;
            }
            0x80121468 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.pc = if b_taken { 0x801214D0 } else { 0x8012147C };
            }
            0x8012147C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801214D0 } else { 0x8012148C };
            }
            0x8012148C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x8012149C;
            }
            0x8012149C => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8012149C } else { 0x801214D0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801214D0 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x00000001), p.r[19] as u8);
                p.pc = 0x801214D4;
            }
            0x801214D4 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) > 0;
                p.pc = if b_taken { 0x80121018 } else { 0x801214DC };
                if b_taken { return; }
            }
            0x801214DC => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801214FC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8012150C;
                p.pc = 0x80151608;
                return;
            }
            0x8012150C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[31] = 0x80121520;
                p.pc = 0x800D1A64;
                return;
            }
            0x80121520 => {
                p.cycles += 7;
                p.r[3] = 0x00010000;
                p.r[3] = p.r[3] | 0x4;
                p.w32(p.r[28].wrapping_add(0x00000664), p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000660), p.r[2]);
                p.r[31] = 0x8012153C;
                p.pc = 0x800D1A74;
                return;
            }
            0x8012153C => {
                p.cycles += 5;
                p.w32(p.r[28].wrapping_add(0x0000066C), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121550 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80121560;
                p.pc = 0x801214FC;
                return;
            }
            0x80121560 => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000664));
                p.pc = 0x80121568;
            }
            0x80121568 => {
                p.cycles += 6;
                                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80121568 } else { 0x80121580 };
                if p.cycles >= p.next_event { return; }
            }
            0x80121580 => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x280;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x000001D4), p.r[2]);
                p.r[31] = 0x8012159C;
                p.r[7] = 0u32 | 0x100;
                p.pc = 0x801215F8;
                return;
            }
            0x8012159C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3C0;
                p.r[5] = 0u32 | 0x100;
                p.r[6] = 0u32 | 0x40;
                p.r[31] = 0x801215B0;
                p.r[7] = 0u32 | 0x20;
                p.pc = 0x801215F8;
                return;
            }
            0x801215B0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3C0;
                p.r[5] = 0u32 | 0x120;
                p.r[6] = 0u32 | 0x40;
                p.r[31] = 0x801215C4;
                p.r[7] = 0u32 | 0x80;
                p.pc = 0x801215F8;
                return;
            }
            0x801215C4 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x3C0;
                p.r[5] = 0u32 | 0x1A0;
                p.r[6] = 0u32 | 0x20;
                p.r[31] = 0x801215D8;
                p.r[7] = 0u32 | 0x60;
                p.pc = 0x801215F8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801215d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801215D8 => {
                p.cycles += 5;
                p.w32(p.r[28].wrapping_add(0x00000674), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801215EC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000001D4), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801215F8 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001D4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80121680 } else { 0x8012162C };
            }
            0x8012162C => {
                p.cycles += 5;
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[7] = p.r[17].wrapping_add(p.r[7]);
                p.r[2] = if (p.r[17] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121680 } else { 0x80121640 };
            }
            0x80121640 => {
                p.cycles += 1;
                p.r[16] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80121644;
            }
            0x80121644 => {
                p.cycles += 4;
                p.r[3] = p.r[16].wrapping_add(p.r[21]);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121670 } else { 0x80121654 };
            }
            0x80121654 => {
                p.cycles += 1;
                p.r[18] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80121658;
            }
            0x80121658 => {
                p.cycles += 2;
                p.r[31] = 0x80121660;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80121718;
                return;
            }
            0x80121660 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121658 } else { 0x80121670 };
                if p.cycles >= p.next_event { return; }
            }
            0x80121670 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121644 } else { 0x80121680 };
                if p.cycles >= p.next_event { return; }
            }
            0x80121680 => {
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
            0x801216A8 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.r[31] = 0x801216C0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801216D0;
                return;
            }
            0x801216C0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801216D0 => {
                p.cycles += 4;
                p.r[4] = p.r[4] << 10;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x801216E4 } else { 0x801216E0 };
            }
            0x801216E0 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000001F);
                p.pc = 0x801216E4;
            }
            0x801216E4 => {
                p.cycles += 13;
                p.r[5] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[5] << 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000664));
                p.r[5] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 5) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0u32 | 0x1;
                p.r[3] = p.r[3] << (p.r[5] & 31);
                p.r[2] = p.r[2] & p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x80121718 => {
                p.cycles += 4;
                p.r[4] = p.r[4] << 10;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012172C } else { 0x80121728 };
            }
            0x80121728 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000001F);
                p.pc = 0x8012172C;
            }
            0x8012172C => {
                p.cycles += 14;
                p.r[5] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[5] << 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000664));
                p.r[5] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 5) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[5] & 31);
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121764 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000067C));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001D4));
                p.r[7] = p.r[5].wrapping_add(0u32);
                p.r[9] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                let b_taken = p.r[4] == 0u32;
                p.r[8] = p.r[3].wrapping_add(p.r[7]);
                p.pc = if b_taken { 0x801218A8 } else { 0x8012179C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012179c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012179C => {
                p.cycles += 13;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000674));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000670));
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000066C));
                p.r[2] = p.r[7] << 2;
                p.r[3] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[16] = p.r[6].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                let b_taken = p.r[9] == 0u32;
                p.r[2] = p.r[8] << 2;
                p.pc = if b_taken { 0x8012181C } else { 0x801217D0 };
            }
            0x801217D0 => {
                p.cycles += 19;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.pc = 0x80121894;
            }
            0x8012181C => {
                p.cycles += 9;
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[7] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[6] << 16;
                p.r[7] = p.r[7] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x80121840;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x80144978;
                return;
            }
            0x80121840 => {
                p.cycles += 21;
                p.r[2] = p.r[2] & 0x1F;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x80121894;
            }
            0x80121894 => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000674));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000674), p.r[2]);
                p.pc = 0x801218A8;
            }
            0x801218A8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801218C0 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000670), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801218CC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000674));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012190C } else { 0x801218DC };
            }
            0x801218DC => {
                p.cycles += 2;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000066C));
                p.pc = 0x801218E4;
            }
            0x801218E4 => {
                p.cycles += 5;
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != p.r[4];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80121900 } else { 0x801218F8 };
            }
            0x801218F8 => {
                p.cycles += 2;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80121910;
            }
            0x80121900 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x801218E4 } else { 0x8012190C };
                if p.cycles >= p.next_event { return; }
            }
            0x8012190C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121910;
            }
            0x80121910 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012191C => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.r[16] = p.r[29].wrapping_add(0x00000018);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.r[31] = 0x80121948;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013E8B0;
                return;
            }
            0x80121948 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121964 } else { 0x80121950 };
            }
            0x80121950 => {
                p.cycles += 3;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8012195C;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801209E8;
                return;
            }
            0x8012195C => {
                p.cycles += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80121A04;
                return;
            }
            0x80121964 => {
                p.cycles += 11;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000001E)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[6] as u16);
                p.r[31] = 0x80121990;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[7] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x80121990 => {
                p.cycles += 6;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                p.r[31] = 0x801219A8;
                p.pc = 0x801215F8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801219a8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801219A8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80121A00 } else { 0x801219C0 };
            }
            0x801219C0 => {
                p.cycles += 10;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000002A)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x0000002C)) as u32;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x0000002E)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[6] as u16);
                p.r[31] = 0x801219E8;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[7] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x801219E8 => {
                p.cycles += 6;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                p.r[31] = 0x80121A00;
                p.pc = 0x801215F8;
                return;
            }
            0x80121A00 => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80121A04;
            }
            0x80121A04 => {
                p.cycles += 3;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80121A10;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80121764;
                return;
            }
            0x80121A10 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121A2C => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = p.r[16] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.pc = if b_taken { 0x80121A60 } else { 0x80121A58 };
            }
            0x80121A58 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121B08;
            }
            0x80121A60 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = 0x50530000;
                p.r[2] = p.r[2] | 0x5854;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80121A80 } else { 0x80121A74 };
            }
            0x80121A74 => {
                p.cycles += 3;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[31] = 0x80121A80;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80138848;
                return;
            }
            0x80121A80 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x43;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80121A9C } else { 0x80121A90 };
            }
            0x80121A90 => {
                p.cycles += 3;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[31] = 0x80121A9C;
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80138848;
                return;
            }
            0x80121A9C => {
                p.cycles += 6;
                p.r[21] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[19] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x80121AB4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801218C0;
                return;
            }
            0x80121AB4 => {
                p.cycles += 6;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[19] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000000));
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121B08 } else { 0x80121ACC };
            }
            0x80121ACC => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x80121AD0;
            }
            0x80121AD0 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80121AE0;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012191C;
                return;
            }
            0x80121AE0 => {
                p.cycles += 8;
                p.r[2] = p.r[18] >> 2;
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80121AD0 } else { 0x80121B00 };
                if p.cycles >= p.next_event { return; }
            }
            0x80121B00 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80121B08;
            }
            0x80121B08 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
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
            0x80121B30 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFF474);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x140;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = 0u32 | 0xF0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80121B64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80143DA4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121b64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80121B64 => {
                p.cycles += 2;
                p.r[31] = 0x80121B6C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80141AA4;
                return;
            }
            0x80121B6C => {
                p.cycles += 8;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFF4D0);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x140;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[31] = 0x80121B8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80143E64;
                return;
            }
            0x80121B8C => {
                p.cycles += 2;
                p.r[31] = 0x80121B94;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80141BA0;
                return;
            }
            0x80121B94 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121BAC => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF4D0);
                p.r[31] = 0x80121BC4;
                p.pc = 0x80141BA0;
                return;
            }
            0x80121BC4 => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF474);
                p.r[31] = 0x80121BD4;
                p.pc = 0x80141AA4;
                return;
            }
            0x80121BD4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121BE4 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x80121C14;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80144E78;
                return;
            }
            0x80121C14 => {
                p.cycles += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w8(p.r[29].wrapping_add(0x00000014), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x00000015), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x00000016), 0u32 as u8);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[18] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[19] as u16);
                p.r[31] = 0x80121C3C;
                p.pc = 0x801419D0;
                return;
            }
            0x80121C3C => {
                p.cycles += 2;
                p.r[31] = 0x80121C44;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80121C44 => {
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
            0x80121C64 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80040000;
                p.r[31] = 0x80121C7C;
                p.r[4] = p.r[4] | 0x8270;
                p.pc = 0x8014DA30;
                return;
            }
            0x80121C7C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121C8C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80121CBC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80121CBC => {
                p.cycles += 4;
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF458);
                p.r[31] = 0x80121CCC;
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x8013E8B0;
                return;
            }
            0x80121CCC => {
                p.cycles += 9;
                p.r[2] = 0x80190000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0xFFFFF460)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFF462)) as u32;
                p.w16(p.r[28].wrapping_add(0x00000680), p.r[18] as u16);
                p.w16(p.r[28].wrapping_add(0x00000684), p.r[2] as u16);
                p.w16(p.r[28].wrapping_add(0x00000686), p.r[3] as u16);
                let b_taken = p.r[17] == 0u32;
                p.r[2] = p.r[18].wrapping_add(0x00000140);
                p.pc = if b_taken { 0x80121CF4 } else { 0x80121CF0 };
            }
            0x80121CF0 => {
                p.cycles += 1;
                p.w16(p.r[28].wrapping_add(0x00000680), p.r[2] as u16);
                p.pc = 0x80121CF4;
            }
            0x80121CF4 => {
                p.cycles += 7;
                p.r[5] = 0x80190000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0xFFFFF464));
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00001054);
                p.w16(p.r[28].wrapping_add(0x00000682), p.r[19] as u16);
                p.r[31] = 0x80121D10;
                p.pc = 0x801416F4;
                return;
            }
            0x80121D10 => {
                p.cycles += 2;
                p.r[31] = 0x80121D18;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80121D18 => {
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121d38(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80121D38 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[4] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80121D54 } else { 0x80121D44 };
            }
            0x80121D44 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x140;
                p.w16(p.r[28].wrapping_add(0x00000688), 0u32 as u16);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121D64;
            }
            0x80121D54 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x140;
                p.w16(p.r[28].wrapping_add(0x00000688), p.r[2] as u16);
                p.pc = 0x80121D64;
            }
            0x80121D64 => {
                p.cycles += 9;
                p.w16(p.r[28].wrapping_add(0x0000068A), 0u32 as u16);
                p.r[2] = 0u32 | 0x140;
                p.w16(p.r[28].wrapping_add(0x0000068C), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF0;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x0000105C);
                p.w16(p.r[28].wrapping_add(0x0000068E), p.r[2] as u16);
                p.r[31] = 0x80121D88;
                p.pc = 0x801417BC;
                return;
            }
            0x80121D88 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121D98 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x80121DD0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80121DD0 => {
                p.cycles += 7;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[19] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[20] as u16);
                p.r[31] = 0x80121DEC;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801416F4;
                return;
            }
            0x80121DEC => {
                p.cycles += 2;
                p.r[31] = 0x80121DF4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80121DF4 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121E18 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[19] = 0x80160000;
                p.r[19] = p.r[19].wrapping_add(0x0000303C);
                p.r[20] = p.r[2] & 0xFFFF;
                p.pc = 0x80121E50;
            }
            0x80121E50 => {
                p.cycles += 2;
                p.r[31] = 0x80121E58;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80123CC0;
                return;
            }
            0x80121E58 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121EA0 } else { 0x80121E64 };
            }
            0x80121E64 => {
                p.cycles += 2;
                p.r[31] = 0x80121E6C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123CAC;
                return;
            }
            0x80121E6C => {
                p.cycles += 2;
                p.r[31] = 0x80121E74;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80123F4C;
                return;
            }
            0x80121E74 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[20] != p.r[2];
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121E98 } else { 0x80121E80 };
            }
            0x80121E80 => {
                p.cycles += 2;
                p.r[31] = 0x80121E88;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123CAC;
                return;
            }
            0x80121E88 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80121E94;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80123F40;
                return;
            }
            0x80121E94 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x80121E98;
            }
            0x80121E98 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x80121E50;
                if p.cycles >= p.next_event { return; }
            }
            0x80121EA0 => {
                p.cycles += 3;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[19] = 0x80160000;
                p.r[19] = p.r[19].wrapping_add(0x0000303C);
                p.pc = 0x80121EAC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121eac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80121EAC => {
                p.cycles += 2;
                p.r[31] = 0x80121EB4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80123CA0;
                return;
            }
            0x80121EB4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121EFC } else { 0x80121EC0 };
            }
            0x80121EC0 => {
                p.cycles += 2;
                p.r[31] = 0x80121EC8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123C8C;
                return;
            }
            0x80121EC8 => {
                p.cycles += 2;
                p.r[31] = 0x80121ED0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80123F4C;
                return;
            }
            0x80121ED0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[20] != p.r[2];
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121EF4 } else { 0x80121EDC };
            }
            0x80121EDC => {
                p.cycles += 2;
                p.r[31] = 0x80121EE4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123C8C;
                return;
            }
            0x80121EE4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80121EF0;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80123F40;
                return;
            }
            0x80121EF0 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x80121EF4;
            }
            0x80121EF4 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x80121EAC;
                if p.cycles >= p.next_event { return; }
            }
            0x80121EFC => {
                p.cycles += 3;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[19] = 0x80160000;
                p.r[19] = p.r[19].wrapping_add(0x0000303C);
                p.pc = 0x80121F08;
            }
            0x80121F08 => {
                p.cycles += 2;
                p.r[31] = 0x80121F10;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80123C80;
                return;
            }
            0x80121F10 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121F58 } else { 0x80121F1C };
            }
            0x80121F1C => {
                p.cycles += 2;
                p.r[31] = 0x80121F24;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123C6C;
                return;
            }
            0x80121F24 => {
                p.cycles += 2;
                p.r[31] = 0x80121F2C;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80123F4C;
                return;
            }
            0x80121F2C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[20] != p.r[2];
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80121F50 } else { 0x80121F38 };
            }
            0x80121F38 => {
                p.cycles += 2;
                p.r[31] = 0x80121F40;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80123C6C;
                return;
            }
            0x80121F40 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80121F4C;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80123F40;
                return;
            }
            0x80121F4C => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x80121F50;
            }
            0x80121F50 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x80121F08;
                if p.cycles >= p.next_event { return; }
            }
            0x80121F58 => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x80121F84 } else { 0x80121F60 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121f60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80121F60 => {
                p.cycles += 5;
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003DB4));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80121F84 } else { 0x80121F74 };
            }
            0x80121F74 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00003DB0));
                let j_tgt = p.r[2];
                p.r[31] = 0x80121F84;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80121F84 => {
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
            0x80121FA8 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80121FC4;
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.pc = 0x80138868;
                return;
            }
            0x80121FC4 => {
                p.cycles += 9;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[2].wrapping_add(0x00000028), p.r[17]);
                p.w8(p.r[2].wrapping_add(0x0000002C), 0u32 as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80121FE8 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80122000;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C64;
                return;
            }
            0x80122000 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x0000002C), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012201C => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000002C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80122060 } else { 0x80122040 };
            }
            0x80122040 => {
                p.cycles += 2;
                p.r[31] = 0x80122048;
                p.pc = 0x800D19E0;
                return;
            }
            0x80122048 => {
                p.cycles += 6;
                p.r[2] = p.r[17] ^ p.r[2];
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80122060;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x80122060 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122078 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801220A8 } else { 0x80122088 };
            }
            0x80122088 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801220A8 } else { 0x8012209C };
            }
            0x8012209C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w8(p.r[2].wrapping_add(0x00000007), p.r[5] as u8);
                p.pc = 0x801220A8;
            }
            0x801220A8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801220B0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801220E8 } else { 0x801220C0 };
            }
            0x801220C0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801220EC } else { 0x801220D4 };
            }
            0x801220D4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                p.pc = 0x801220EC;
            }
            0x801220E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801220EC;
            }
            0x801220EC => {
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

pub fn f_801220f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801220F4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012211C } else { 0x80122110 };
            }
            0x80122110 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                p.pc = 0x8012211C;
            }
            0x8012211C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122124 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x801222D8 } else { 0x80122148 };
                if b_taken { return; }
            }
            0x80122148 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801222D8 } else { 0x80122158 };
                if b_taken { return; }
            }
            0x80122158 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012219C } else { 0x80122168 };
            }
            0x80122168 => {
                p.cycles += 2;
                p.r[31] = 0x80122170;
                p.pc = 0x8014952C;
                return;
            }
            0x80122170 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80122180;
                p.pc = 0x80153E3C;
                return;
            }
            0x80122180 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x8012219C;
                p.pc = 0x801495A8;
                return;
            }
            0x8012219C => {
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
                p.r[31] = 0x80122210;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x80122210 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80122230 } else { 0x80122220 };
            }
            0x80122220 => {
                p.cycles += 2;
                p.r[31] = 0x80122228;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80155E80;
                return;
            }
            0x80122228 => {
                p.cycles += 2;
                p.pc = 0x801222CC;
                return;
            }
            0x80122230 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012225C } else { 0x80122248 };
            }
            0x80122248 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8012225C;
            }
            0x8012225C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x801222B4 } else { 0x8012226C };
                if b_taken { return; }
            }
            0x8012226C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x80122278;
                p.pc = 0x80138858;
                return;
            }
            0x80122278 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x8;
                p.op_div(p.r[5], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012228C } else { 0x80122288 };
            }
            0x80122288 => {
                p.cycles += 1;
                p.on_break(0x80122288);
                return;
            }
            0x8012228C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801222A4 } else { 0x80122298 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122298(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80122298 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x801222A4 } else { 0x801222A0 };
            }
            0x801222A0 => {
                p.cycles += 1;
                p.on_break(0x801222A0);
                return;
            }
            0x801222A4 => {
                p.cycles += 4;
                p.r[5] = p.lo;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x801222C4;
            }
            0x801222B4 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[5] = p.r[5] << 3;
                p.pc = 0x801222C4;
            }
            0x801222C4 => {
                p.cycles += 2;
                p.r[31] = 0x801222CC;
                p.pc = 0x801566F8;
                return;
            }
            0x801222CC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x801222D8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80151378;
                return;
            }
            0x801222D8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801222F0 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x80122324;
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.pc = 0x800D19E0;
                return;
            }
            0x80122324 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[31] = 0x8012233C;
                p.pc = 0x800D1B74;
                return;
            }
            0x8012233C => {
                p.cycles += 13;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000018), 0u32);
                p.w16(p.r[17].wrapping_add(0x0000001C), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000001E), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x00000020), 0u32 as u16);
                p.w32(p.r[17].wrapping_add(0x00000024), p.r[16]);
                p.r[31] = 0x80122370;
                p.pc = 0x8015580C;
                return;
            }
            0x80122370 => {
                p.cycles += 2;
                p.r[31] = 0x80122378;
                p.pc = 0x801495C0;
                return;
            }
            0x80122378 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80122394 } else { 0x80122388 };
            }
            0x80122388 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[5] = 0u32 | 0x7;
                p.pc = 0x8012239C;
            }
            0x80122394 => {
                p.cycles += 2;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8012239C;
            }
            0x8012239C => {
                p.cycles += 2;
                p.r[31] = 0x801223A4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80155888;
                return;
            }
            0x801223A4 => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xFF;
                p.r[7] = 0u32 | 0xFF;
                p.r[16] = 0u32 | 0xFF;
                p.r[31] = 0x801223C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801538A8;
                return;
            }
            0x801223C0 => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0xFF;
                p.r[7] = 0u32 | 0xFF;
                p.r[31] = 0x801223D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801538A8;
                return;
            }
            0x801223D8 => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0u32 | 0xFF;
                p.r[7] = 0u32 | 0xFF;
                p.r[31] = 0x801223F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801538A8;
                return;
            }
            0x801223F0 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x80122404;
                p.r[7] = 0u32 | 0x1E;
                p.pc = 0x801536F4;
                return;
            }
            0x80122404 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x80122418;
                p.r[7] = 0u32 | 0x1E;
                p.pc = 0x801536F4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122418(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80122418 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0u32 | 0xC8;
                p.r[31] = 0x8012242C;
                p.r[7] = 0u32 | 0x1E;
                p.pc = 0x801536F4;
                return;
            }
            0x8012242C => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x20;
                p.r[6] = 0u32 | 0x20;
                p.r[31] = 0x80122440;
                p.r[7] = 0u32 | 0x20;
                p.pc = 0x80153964;
                return;
            }
            0x80122440 => {
                p.cycles += 29;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[17].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000003C), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000060), 0u32);
                p.w32(p.r[17].wrapping_add(0x000000A4), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000128), 0u32);
                p.w32(p.r[17].wrapping_add(0x0000092C), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000958), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000D68), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0u32 | 0x3C;
                p.w32(p.r[17].wrapping_add(0x00000D5C), p.r[18]);
                p.w32(p.r[17].wrapping_add(0x00000D60), p.r[19]);
                p.w32(p.r[17].wrapping_add(0x00000D64), p.r[20]);
                p.w32(p.r[17].wrapping_add(0x00000D74), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000D78), 0u32);
                p.w32(p.r[17].wrapping_add(0x00000D6C), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801224B4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801224EC } else { 0x801224C8 };
            }
            0x801224C8 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000040), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x0000003C), p.r[3]);
                p.pc = 0x801224EC;
            }
            0x801224EC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801224F4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000060));
                                p.r[2] = if (p.r[2] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8012252C } else { 0x80122508 };
            }
            0x80122508 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000060));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000064), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000060));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000060), p.r[3]);
                p.pc = 0x8012252C;
            }
            0x8012252C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122534 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.r[2] = if (p.r[2] as i32) < 32 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8012256C } else { 0x80122548 };
            }
            0x80122548 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x000000A8), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A4));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x000000A4), p.r[3]);
                p.pc = 0x8012256C;
            }
            0x8012256C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122574 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801225E8 } else { 0x80122588 };
            }
            0x80122588 => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000012C), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000130), p.r[6]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000134), p.r[7]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000138), p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000128));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000128), p.r[3]);
                p.pc = 0x801225E8;
            }
            0x801225E8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801225F0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80122628 } else { 0x80122604 };
            }
            0x80122604 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000930), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x0000092C), p.r[3]);
                p.pc = 0x80122628;
            }
            0x80122628 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122630 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80122644;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801226B4;
                return;
            }
            0x80122644 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801226A0 } else { 0x80122654 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80122654(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80122654 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000092C));
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8012268C } else { 0x80122668 };
            }
            0x80122668 => {
                p.cycles += 1;
                p.r[3] = p.r[2].wrapping_add(p.r[16]);
                p.pc = 0x8012266C;
            }
            0x8012266C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000934));
                                p.w32(p.r[3].wrapping_add(0x00000930), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000092C));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8012266C } else { 0x8012268C };
                if p.cycles >= p.next_event { return; }
            }
            0x8012268C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000092C));
                p.r[2] = 0u32 | 0x1;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x0000092C), p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000092C));
                p.pc = 0x801226A0;
            }
            0x801226A0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801226B4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801226EC } else { 0x801226C4 };
            }
            0x801226C4 => {
                p.cycles += 1;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.pc = 0x801226C8;
            }
            0x801226C8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000930));
                                let b_taken = p.r[2] == p.r[5];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x801226F0 } else { 0x801226D8 };
            }
            0x801226D8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000092C));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801226C8 } else { 0x801226EC };
                if p.cycles >= p.next_event { return; }
            }
            0x801226EC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801226F0;
            }
            0x801226F0 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801226FC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000958));
                                p.r[2] = if (p.r[2] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80122748 } else { 0x80122710 };
            }
            0x80122710 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000958));
                                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000095C), p.r[5]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000958));
                                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000960), p.r[6]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000958));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000958), p.r[3]);
                p.pc = 0x80122748;
            }
            0x80122748 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122750 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80122768;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80122768 => {
                p.cycles += 2;
                p.r[31] = 0x80122770;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80122770 => {
                p.cycles += 2;
                p.r[31] = 0x80122778;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80129010;
                return;
            }
            0x80122778 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x1;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80122790 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000092C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801227FC } else { 0x801227B8 };
                if b_taken { return; }
            }
            0x801227B8 => {
                p.cycles += 1;
                p.r[16] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801227BC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801227bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801227BC => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000930));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000930));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801227E8;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x801227E8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000092C));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801227BC } else { 0x801227FC };
                if p.cycles >= p.next_event { return; }
            }
            0x801227FC => {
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
            0x80122818 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000958));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80122958 } else { 0x8012284C };
                if b_taken { return; }
            }
            0x8012284C => {
                p.cycles += 1;
                p.r[21] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122850;
            }
            0x80122850 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000128));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80122944 } else { 0x80122860 };
                if b_taken { return; }
            }
            0x80122860 => {
                p.cycles += 2;
                p.r[19] = p.r[21].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122868;
            }
            0x80122868 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x0000095C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000012C));
                                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80122930 } else { 0x8012287C };
                if b_taken { return; }
            }
            0x8012287C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000960));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000130));
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x801228A0 } else { 0x80122890 };
            }
            0x80122890 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000130));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80122930 } else { 0x801228A0 };
                if b_taken { return; }
            }
            0x801228A0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000134));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x801228F0 } else { 0x801228B0 };
            }
            0x801228B0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801228C8 } else { 0x801228B8 };
            }
            0x801228B8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x801228DC } else { 0x801228C0 };
            }
            0x801228C0 => {
                p.cycles += 2;
                p.pc = 0x80122930;
                return;
            }
            0x801228C8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80122904 } else { 0x801228D4 };
                if b_taken { return; }
            }
            0x801228D4 => {
                p.cycles += 2;
                p.pc = 0x80122930;
                return;
            }
            0x801228DC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000138));
                p.r[31] = 0x801228E8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801225F0;
                return;
            }
            0x801228E8 => {
                p.cycles += 2;
                p.pc = 0x80122930;
                return;
            }
            0x801228F0 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000138));
                p.r[31] = 0x801228FC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122630;
                return;
            }
            0x801228FC => {
                p.cycles += 2;
                p.pc = 0x80122930;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

