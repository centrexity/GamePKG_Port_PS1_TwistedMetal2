// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8014306C {
        if v_pc >= 0x8014201C && v_pc <= 0x801422D4 { f_8014201c(p); return; }
        if v_pc >= 0x801422E4 && v_pc <= 0x80142530 { f_801422e4(p); return; }
        if v_pc >= 0x80142534 && v_pc <= 0x8014270C { f_80142534(p); return; }
        if v_pc >= 0x80142718 && v_pc <= 0x80142930 { f_80142718(p); return; }
        if v_pc >= 0x80142940 && v_pc <= 0x80142BD8 { f_80142940(p); return; }
        if v_pc >= 0x80142BE0 && v_pc <= 0x80142DF8 { f_80142be0(p); return; }
        if v_pc >= 0x80142DFC && v_pc <= 0x8014304C { f_80142dfc(p); return; }
    } else {
        if v_pc >= 0x8014306C && v_pc <= 0x8014327C { f_8014306c(p); return; }
        if v_pc >= 0x8014328C && v_pc <= 0x801434FC { f_8014328c(p); return; }
        if v_pc >= 0x80143578 && v_pc <= 0x8014385C { f_80143578(p); return; }
        if v_pc >= 0x8014386C && v_pc <= 0x801439E8 { f_8014386c(p); return; }
        if v_pc >= 0x80143A00 && v_pc <= 0x80143C98 { f_80143a00(p); return; }
        if v_pc >= 0x80143CA4 && v_pc <= 0x80143EA0 { f_80143ca4(p); return; }
        if v_pc >= 0x80143EA8 && v_pc <= 0x80143FEC { f_80143ea8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8014201c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014201C => {
                cyc += 5;
                p.r[2] = p.r[2] >> 31;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80142030 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x00000002;
                p.r[4] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80142050;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x80142694; return;
            }
            0x80142050 => {
                cyc += 7;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014206C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[4] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x8014209C;
                p.cycles = cyc; p.pc = 0x801424B4; return;
            }
            0x8014209C => {
                cyc += 14;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r16(p.r[16]) as u32;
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
                p.cycles = cyc; p.pc = 0x80142580; return;
            }
            0x801420D4 => {
                cyc += 7;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801420F0 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[4] = (p.r16(p.r[5]) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[5].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x80142118;
                p.cycles = cyc; p.pc = 0x8014264C; return;
            }
            0x80142118 => {
                cyc += 7;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80142134 => {
                cyc += 4;
                p.r[2] = 0x00000002;
                p.w8(p.r[4].wrapping_add(0x00000003), p.r[2] as u8);
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0xE6000000;
                cur_pc = if b_taken { 0x80142148 } else { 0x80142144 };
            }
            0x80142144 => {
                cyc += 1;
                p.r[3] = p.r[3] | 0x2;
                cur_pc = 0x80142148;
            }
            0x80142148 => {
                cyc += 5;
                p.r[2] = if 0u32 < p.r[6] { 1 } else { 0 };
                p.r[2] = p.r[3] | p.r[2];
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014215C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[4] = p.r[5];
                p.r[2] = 0x00000002;
                p.r[5] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[6] = p.r[7] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x8014218C;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x80142458; return;
            }
            0x8014218C => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[31] = 0x80142198;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80142694; return;
            }
            0x80142198 => {
                cyc += 7;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801421B4 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[4] = (p.r16(p.r[16]) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[31] = 0x801421DC;
                p.cycles = cyc; p.pc = 0x801424B4; return;
            }
            0x801421DC => {
                cyc += 14;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r16(p.r[16]) as u32;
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
                p.cycles = cyc; p.pc = 0x80142580; return;
            }
            0x80142214 => {
                cyc += 5;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = (p.r16(p.r[16].wrapping_add(0x00000008)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[16].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                p.r[31] = 0x80142228;
                p.cycles = cyc; p.pc = 0x8014264C; return;
            }
            0x80142228 => {
                cyc += 6;
                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000017)) as u32;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[31] = 0x80142240;
                p.cycles = cyc; p.pc = 0x80142458; return;
            }
            0x80142240 => {
                cyc += 3;
                p.r[4] = p.r[16].wrapping_add(0x0000000C);
                p.r[31] = 0x8014224C;
                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80142694; return;
            }
            0x8014224C => {
                cyc += 7;
                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0xE6000000;
                p.w32(p.r[17].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0x00000007;
                if b_taken { p.cycles = cyc; p.pc = 0x80142438; return; }
                cur_pc = 0x80142268;
            }
            0x80142268 => {
                cyc += 15;
                p.r[2] = p.r16(p.r[16]) as u32;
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
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801422D4 } else { 0x801422A4 };
            }
            0x801422A4 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C320;
                p.r[2] = p.ram[0x5F0C8] & 0xFFFF;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x801422D4 } else { 0x801422CC };
            }
            0x801422CC => {
                cyc += 2;
                p.r[3] = p.r[4];
                p.r[2] = p.r[3];
                cur_pc = 0x801422D4;
            }
            0x801422D4 => {
                cyc += 4;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                                let b_taken = (p.r[3] as i32) < 0;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.cycles = cyc; p.pc = if b_taken { 0x80142318 } else { 0x801422E4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801422e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801422E4 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C322;
                p.r[2] = p.ram[0x5F0C8] >> 16;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x8014231C } else { 0x8014230C };
            }
            0x8014230C => {
                cyc += 3;
                p.r[3] = p.r[4];
                p.r[2] = p.r[3];
                cur_pc = 0x8014231C;
            }
            0x80142318 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8014231C;
            }
            0x8014231C => {
                cyc += 5;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r[3] & 0x3F;
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[8] << 2;
                cur_pc = if b_taken { 0x80142344 } else { 0x80142330 };
            }
            0x80142330 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[8] << 2;
                cur_pc = if b_taken { 0x801423E0 } else { 0x80142344 };
            }
            0x80142344 => {
                cyc += 39;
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
                p.w32(p.r[6], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.w32(p.r[5], p.r[2]);
                p.r[2] = p.r[8] << 2;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.w32(p.r[2], p.r[3]);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[2] as u16);
                cur_pc = 0x80142438;
            }
            0x801423E0 => {
                cyc += 22;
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
                p.w32(p.r[5], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[6] = p.r[6].wrapping_add(p.r[17]);
                p.w32(p.r[6], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[7] = p.r[7].wrapping_add(p.r[17]);
                p.w32(p.r[7], p.r[2]);
                cur_pc = 0x80142438;
            }
            0x80142438 => {
                cyc += 8;
                p.r[2] = p.r[8].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80142458 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C31C;
                p.r[2] = p.ram[0x5F0C7] & 0xFF;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80142494 } else { 0x80142478 };
            }
            0x80142478 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0xE1000000;
                cur_pc = if b_taken { 0x80142484 } else { 0x80142480 };
            }
            0x80142480 => {
                cyc += 1;
                p.r[3] = p.r[3] | 0x800;
                cur_pc = 0x80142484;
            }
            0x80142484 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[6] & 0x27FF;
                cur_pc = if b_taken { 0x801424AC } else { 0x8014248C };
            }
            0x8014248C => {
                cyc += 2;
                p.r[2] = p.r[2] | 0x1000;
                cur_pc = 0x801424AC;
            }
            0x80142494 => {
                cyc += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[3] = 0xE1000000;
                cur_pc = if b_taken { 0x801424A0 } else { 0x8014249C };
            }
            0x8014249C => {
                cyc += 1;
                p.r[3] = p.r[3] | 0x200;
                cur_pc = 0x801424A0;
            }
            0x801424A0 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[6] & 0x9FF;
                cur_pc = if b_taken { 0x801424AC } else { 0x801424A8 };
            }
            0x801424A8 => {
                cyc += 1;
                p.r[2] = p.r[2] | 0x400;
                cur_pc = 0x801424AC;
            }
            0x801424AC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] | p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801424B4 => {
                cyc += 4;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801424F4 } else { 0x801424C4 };
            }
            0x801424C4 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C320;
                p.r[2] = p.ram[0x5F0C8] & 0xFFFF;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[6] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x801424F4 } else { 0x801424EC };
            }
            0x801424EC => {
                cyc += 2;
                p.r[4] = p.r[6];
                p.r[2] = p.r[4];
                cur_pc = 0x801424F4;
            }
            0x801424F4 => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[2] = p.r[5] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[5] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80142538; return; }
                cur_pc = 0x80142508;
            }
            0x80142508 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C322;
                p.r[2] = p.ram[0x5F0C8] >> 16;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80142534; return; }
                cur_pc = 0x80142530;
            }
            0x80142530 => {
                cyc += 1;
                p.r[3] = p.r[5];
                p.cycles = cyc; p.pc = 0x80142534; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142534(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80142534 => {
                cyc += 1;
                p.r[5] = p.r[3];
                cur_pc = 0x80142538;
            }
            0x80142538 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C31C;
                p.r[2] = p.ram[0x5F0C7] & 0xFF;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] & 0xFFF;
                cur_pc = if b_taken { 0x80142568 } else { 0x80142558 };
            }
            0x80142558 => {
                cyc += 4;
                p.r[3] = p.r[5] & 0x3FF;
                p.r[3] = p.r[3] << 10;
                p.r[2] = p.r[4] & 0x3FF;
                cur_pc = 0x80142570;
            }
            0x80142568 => {
                cyc += 2;
                p.r[3] = p.r[3] << 12;
                p.r[2] = p.r[4] & 0xFFF;
                cur_pc = 0x80142570;
            }
            0x80142570 => {
                cyc += 4;
                p.r[4] = 0xE3000000;
                p.r[2] = p.r[2] | p.r[4];
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] | p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80142580 => {
                cyc += 4;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801425C0 } else { 0x80142590 };
            }
            0x80142590 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C320;
                p.r[2] = p.ram[0x5F0C8] & 0xFFFF;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[6] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x801425C0 } else { 0x801425B8 };
            }
            0x801425B8 => {
                cyc += 2;
                p.r[4] = p.r[6];
                p.r[2] = p.r[4];
                cur_pc = 0x801425C0;
            }
            0x801425C0 => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[2] = p.r[5] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) < 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80142604 } else { 0x801425D4 };
            }
            0x801425D4 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C322;
                p.r[2] = p.ram[0x5F0C8] >> 16;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80142600 } else { 0x801425FC };
            }
            0x801425FC => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x80142600;
            }
            0x80142600 => {
                cyc += 1;
                p.r[5] = p.r[3];
                cur_pc = 0x80142604;
            }
            0x80142604 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C31C;
                p.r[2] = p.ram[0x5F0C7] & 0xFF;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] & 0xFFF;
                cur_pc = if b_taken { 0x80142634 } else { 0x80142624 };
            }
            0x80142624 => {
                cyc += 4;
                p.r[3] = p.r[5] & 0x3FF;
                p.r[3] = p.r[3] << 10;
                p.r[2] = p.r[4] & 0x3FF;
                cur_pc = 0x8014263C;
            }
            0x80142634 => {
                cyc += 2;
                p.r[3] = p.r[3] << 12;
                p.r[2] = p.r[4] & 0xFFF;
                cur_pc = 0x8014263C;
            }
            0x8014263C => {
                cyc += 4;
                p.r[4] = 0xE4000000;
                p.r[2] = p.r[2] | p.r[4];
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] | p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014264C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C31C;
                p.r[2] = p.ram[0x5F0C7] & 0xFF;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5] & 0xFFF;
                cur_pc = if b_taken { 0x8014267C } else { 0x8014266C };
            }
            0x8014266C => {
                cyc += 4;
                p.r[3] = p.r[5] & 0x7FF;
                p.r[3] = p.r[3] << 11;
                p.r[2] = p.r[4] & 0x7FF;
                cur_pc = 0x80142684;
            }
            0x8014267C => {
                cyc += 2;
                p.r[3] = p.r[3] << 12;
                p.r[2] = p.r[4] & 0xFFF;
                cur_pc = 0x80142684;
            }
            0x80142684 => {
                cyc += 4;
                p.r[4] = 0xE5000000;
                p.r[2] = p.r[2] | p.r[4];
                let j_tgt = p.r[31];
                p.r[2] = p.r[3] | p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80142694 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                cur_pc = if b_taken { 0x801426A4 } else { 0x8014269C };
            }
            0x8014269C => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8014270C;
            }
            0x801426A4 => {
                cyc += 26;
                p.r[5] = p.r8(p.r[4]) as u32;
                                p.r[5] = p.r[5] >> 3;
                p.w32(p.r[29], p.r[5]);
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
                cur_pc = 0x8014270C;
            }
            0x8014270C => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000010);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142718(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80142718 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C31C;
                p.r[2] = p.ram[0x5F0C7] & 0xFF;
                                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x80142748 } else { 0x80142738 };
            }
            0x80142738 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80142770 } else { 0x80142740 };
            }
            0x80142740 => {
                cyc += 2;
                cur_pc = 0x801427C8;
            }
            0x80142748 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 24) & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000400;
                cur_pc = if b_taken { 0x801427C8 } else { 0x8014275C };
            }
            0x8014275C => {
                cyc += 2;
                p.r[3] = (p.r16(p.r[4].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[4] = (p.r16(p.r[4]) as i16 as i32) as u32;
                cur_pc = 0x80142764;
            }
            0x80142764 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                cur_pc = 0x801427CC;
            }
            0x80142770 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x5F0C7] >> 24) & 0xFF;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801427A8 } else { 0x80142784 };
            }
            0x80142784 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[4] = (p.r16(p.r[4]) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[2] = 0x00000400;
                cur_pc = 0x80142764;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801427A8 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[4]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[3] as i32) >> 1) as u32;
                cur_pc = 0x801427CC;
            }
            0x801427C8 => {
                cyc += 1;
                p.r[2] = (p.r16(p.r[4]) as i16 as i32) as u32;
                cur_pc = 0x801427CC;
            }
            0x801427CC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801427D4 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801427EC => {
                cyc += 31;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F103];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[5]);
                p.r[3] = 0x08000000;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[5], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F102];
                                p.w32(p.r[2], 0u32);
                p.r[2] = p.r[16] << 2;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F100];
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[3], p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F101];
                p.r[3] = 0x11000000;
                p.w32(p.r[2], p.r[16]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F102];
                p.r[3] = 0x11000002;
                p.w32(p.r[2], p.r[3]);
                p.r[31] = 0x80142868;
                p.cycles = cyc; p.pc = 0x801439A4; return;
            }
            0x80142868 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F102];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x801428BC } else { 0x80142888 };
            }
            0x80142888 => {
                cyc += 1;
                p.r[17] = 0x01000000;
                cur_pc = 0x8014288C;
            }
            0x8014288C => {
                cyc += 2;
                p.r[31] = 0x80142894;
                p.cycles = cyc; p.pc = 0x801439D8; return;
            }
            0x80142894 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x801428BC } else { 0x8014289C };
            }
            0x8014289C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F102];
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] & p.r[17];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x8014288C } else { 0x801428BC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801428BC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801428D4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[8] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = (p.r16(p.r[8].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                let b_taken = (p.r[3] as i32) < 0;
                p.r[9] = p.r[5];
                cur_pc = if b_taken { 0x8014292C } else { 0x801428F8 };
            }
            0x801428F8 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C320;
                p.r[2] = p.ram[0x5F0C8] & 0xFFFF;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80142930 } else { 0x80142920 };
            }
            0x80142920 => {
                cyc += 3;
                p.r[3] = p.r[4];
                p.r[2] = p.r[3];
                cur_pc = 0x80142930;
            }
            0x8014292C => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80142930;
            }
            0x80142930 => {
                cyc += 4;
                p.r[3] = (p.r16(p.r[8].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                let b_taken = (p.r[3] as i32) < 0;
                p.w16(p.r[8].wrapping_add(0x00000004), p.r[2] as u16);
                p.cycles = cyc; p.pc = if b_taken { 0x80142970 } else { 0x80142940 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142940(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80142940 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C322;
                p.r[2] = p.ram[0x5F0C8] >> 16;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80142974 } else { 0x80142968 };
            }
            0x80142968 => {
                cyc += 2;
                p.r[3] = p.r[4];
                cur_pc = 0x80142974;
            }
            0x80142970 => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x80142974;
            }
            0x80142974 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[8]) as u32;
                                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] != 0u32;
                p.w16(p.r[8].wrapping_add(0x00000006), p.r[3] as u16);
                cur_pc = if b_taken { 0x8014299C } else { 0x80142988 };
            }
            0x80142988 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x04FF0000;
                cur_pc = if b_taken { 0x80142A74 } else { 0x8014299C };
            }
            0x8014299C => {
                cyc += 38;
                p.r[4] = 0x00FF0000;
                p.r[4] = 0x00FFFFFF;
                p.r[5] = 0xE4FF0000;
                p.r[5] = 0xE4FFFFFF;
                p.r[7] = 0x03FF0000;
                p.r[6] = 0x80190000;
                p.r[6] = 0x80193930;
                p.r[2] = 0x00193930;
                p.r[3] = 0x07000000;
                p.r[2] = 0x07193930;
                p.r[16] = 0xE3000000;
                p.r[17] = 0xE5000000;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E44, p.r[2]);
                p.r[2] = 0xE6000000;
                p.r[4] = p.r[9] & p.r[4];
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E48, p.r[2]);
                p.r[2] = 0x60000000;
                p.r[4] = p.r[4] | p.r[2];
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E45, p.r[16]);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E46, p.r[5]);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E47, p.r[17]);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E49, p.r[4]);
                p.r[2] = p.r32(p.r[8]);
                p.r[7] = 0x03FFFFFF;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E4A, p.r[2]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.w32_ram(0x64E4C, p.r[7]);
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E4B, p.r[2]);
                p.r[31] = 0x80142A34;
                p.r[4] = 0x00000003;
                p.cycles = cyc; p.pc = 0x801430C4; return;
            }
            0x80142A34 => {
                cyc += 5;
                p.r[2] = p.r[2] | p.r[16];
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E4D, p.r[2]);
                p.r[31] = 0x80142A48;
                p.r[4] = 0x00000004;
                p.cycles = cyc; p.pc = 0x801430C4; return;
            }
            0x80142A48 => {
                cyc += 6;
                p.r[3] = 0xE4000000;
                p.r[2] = p.r[2] | p.r[3];
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E4E, p.r[2]);
                p.r[31] = 0x80142A60;
                p.r[4] = 0x00000005;
                p.cycles = cyc; p.pc = 0x801430C4; return;
            }
            0x80142A60 => {
                cyc += 5;
                p.r[2] = p.r[2] | p.r[17];
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E4F, p.r[2]);
                cur_pc = 0x80142AC8;
            }
            0x80142A74 => {
                cyc += 21;
                p.r[2] = p.r[2] | 0xFFFF;
                p.r[3] = 0x00FF0000;
                p.r[3] = 0x00FFFFFF;
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E44, p.r[2]);
                p.r[2] = 0xE6000000;
                p.r[3] = p.r[9] & p.r[3];
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E45, p.r[2]);
                p.r[2] = 0x02000000;
                p.r[3] = p.r[3] | p.r[2];
                p.r[1] = 0x80190000;
                p.w32_ram(0x64E46, p.r[3]);
                p.r[2] = p.r32(p.r[8]);
                                p.r[1] = 0x80190000;
                p.w32_ram(0x64E47, p.r[2]);
                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000004));
                                p.r[1] = 0x80190000;
                p.w32_ram(0x64E48, p.r[2]);
                cur_pc = 0x80142AC8;
            }
            0x80142AC8 => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80193910;
                p.r[31] = 0x80142AD8;
                p.cycles = cyc; p.pc = 0x80143078; return;
            }
            0x80142AD8 => {
                cyc += 7;
                p.r[2] = 0x00000000;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80142AF4 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[31] = 0x80142B20;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x801439A4; return;
            }
            0x80142B20 => {
                cyc += 4;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[21] = 0x00000000;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x80142B60 } else { 0x80142B30 };
            }
            0x80142B30 => {
                cyc += 9;
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017C320;
                p.r[2] = p.ram[0x5F0C8] & 0xFFFF;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80142B64 } else { 0x80142B54 };
            }
            0x80142B54 => {
                cyc += 3;
                p.r[3] = p.r16(p.r[5]) as u32;
                cur_pc = 0x80142B64;
            }
            0x80142B60 => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x80142B64;
            }
            0x80142B64 => {
                cyc += 4;
                p.r[5] = (p.r16(p.r[17].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[3] as u16);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[3] = p.r[5];
                cur_pc = if b_taken { 0x80142BA4 } else { 0x80142B74 };
            }
            0x80142B74 => {
                cyc += 9;
                p.r[6] = 0x80180000;
                p.r[6] = 0x8017C322;
                p.r[2] = p.ram[0x5F0C8] >> 16;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x80142BA8 } else { 0x80142B98 };
            }
            0x80142B98 => {
                cyc += 3;
                p.r[4] = p.r16(p.r[6]) as u32;
                p.r[2] = p.r[4] << 16;
                cur_pc = 0x80142BAC;
            }
            0x80142BA4 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x80142BA8;
            }
            0x80142BA8 => {
                cyc += 1;
                p.r[2] = p.r[4] << 16;
                cur_pc = 0x80142BAC;
            }
            0x80142BAC => {
                cyc += 11;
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
                if b_taken { p.cycles = cyc; p.pc = 0x80142BE0; return; }
                cur_pc = 0x80142BD8;
            }
            0x80142BD8 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80142D20; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142be0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80142BE0 => {
                cyc += 11;
                p.r[3] = p.r[16];
                p.r[2] = p.r[3] << 4;
                p.r[16] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                p.r[20] = p.r[3];
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0xA0000000;
                cur_pc = if b_taken { 0x80142C40 } else { 0x80142C0C };
            }
            0x80142C0C => {
                cyc += 1;
                p.r[19] = 0x04000000;
                cur_pc = 0x80142C10;
            }
            0x80142C10 => {
                cyc += 2;
                p.r[31] = 0x80142C18;
                p.cycles = cyc; p.pc = 0x801439D8; return;
            }
            0x80142C18 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80142D20 } else { 0x80142C20 };
            }
            0x80142C20 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] & p.r[19];
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0xA0000000;
                cur_pc = if b_taken { 0x80142C10 } else { 0x80142C40 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80142C40 => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = 0x04000000;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FB];
                p.r[2] = 0x01000000;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FB];
                let b_taken = p.r[21] == 0u32;
                cur_pc = if b_taken { 0x80142C74 } else { 0x80142C70 };
            }
            0x80142C70 => {
                cyc += 1;
                p.r[4] = 0xB0000000;
                cur_pc = 0x80142C74;
            }
            0x80142C74 => {
                cyc += 14;
                p.w32(p.r[2], p.r[4]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FB];
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FB];
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[16] == p.r[2];
                cur_pc = if b_taken { 0x80142CD0 } else { 0x80142CAC };
            }
            0x80142CAC => {
                cyc += 1;
                p.r[4] = 0xFFFFFFFF;
                cur_pc = 0x80142CB0;
            }
            0x80142CB0 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[18]);
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FB];
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2], p.r[3]);
                let b_taken = p.r[16] != p.r[4];
                cur_pc = if b_taken { 0x80142CB0 } else { 0x80142CD0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80142CD0 => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[3] = 0x04000000;
                cur_pc = if b_taken { 0x80142D1C } else { 0x80142CD8 };
            }
            0x80142CD8 => {
                cyc += 17;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                p.r[3] = p.r[3] | 0x2;
                p.w32(p.r[2], p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FD];
                p.r[4] = 0x01000000;
                p.w32(p.r[2], p.r[18]);
                p.r[2] = p.r[20] << 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FE];
                p.r[2] = p.r[2] | 0x10;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                p.r[4] = 0x01000201;
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80142D1C;
            }
            0x80142D1C => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80142D20;
            }
            0x80142D20 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80142D48 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[31] = 0x80142D70;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x801439A4; return;
            }
            0x80142D70 => {
                cyc += 4;
                p.r[4] = (p.r16(p.r[17].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                let b_taken = (p.r[4] as i32) < 0;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x80142DB0 } else { 0x80142D80 };
            }
            0x80142D80 => {
                cyc += 9;
                p.r[5] = 0x80180000;
                p.r[5] = 0x8017C320;
                p.r[2] = p.ram[0x5F0C8] & 0xFFFF;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80142DB4 } else { 0x80142DA4 };
            }
            0x80142DA4 => {
                cyc += 3;
                p.r[3] = p.r16(p.r[5]) as u32;
                cur_pc = 0x80142DB4;
            }
            0x80142DB0 => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x80142DB4;
            }
            0x80142DB4 => {
                cyc += 4;
                p.r[5] = (p.r16(p.r[17].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[3] as u16);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[3] = p.r[5];
                cur_pc = if b_taken { 0x80142DF4 } else { 0x80142DC4 };
            }
            0x80142DC4 => {
                cyc += 9;
                p.r[6] = 0x80180000;
                p.r[6] = 0x8017C322;
                p.r[2] = p.ram[0x5F0C8] >> 16;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3];
                cur_pc = if b_taken { 0x80142DF8 } else { 0x80142DE8 };
            }
            0x80142DE8 => {
                cyc += 3;
                p.r[4] = p.r16(p.r[6]) as u32;
                p.r[2] = p.r[4] << 16;
                p.cycles = cyc; p.pc = 0x80142DFC; return;
            }
            0x80142DF4 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x80142DF8;
            }
            0x80142DF8 => {
                cyc += 1;
                p.r[2] = p.r[4] << 16;
                p.cycles = cyc; p.pc = 0x80142DFC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80142dfc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80142DFC => {
                cyc += 11;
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
                cur_pc = if b_taken { 0x80142E30 } else { 0x80142E28 };
            }
            0x80142E28 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80142FC0;
            }
            0x80142E30 => {
                cyc += 11;
                p.r[3] = p.r[16];
                p.r[2] = p.r[3] << 4;
                p.r[16] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                p.r[20] = p.r[3];
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80142E90 } else { 0x80142E5C };
            }
            0x80142E5C => {
                cyc += 1;
                p.r[19] = 0x04000000;
                cur_pc = 0x80142E60;
            }
            0x80142E60 => {
                cyc += 2;
                p.r[31] = 0x80142E68;
                p.cycles = cyc; p.pc = 0x801439D8; return;
            }
            0x80142E68 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80142FC0 } else { 0x80142E70 };
            }
            0x80142E70 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] & p.r[19];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80142E60 } else { 0x80142E90 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80142E90 => {
                cyc += 30;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = 0x04000000;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FB];
                p.r[2] = 0x01000000;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FB];
                p.r[2] = 0xC0000000;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FB];
                p.r[2] = p.r32(p.r[17]);
                                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FB];
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000004));
                                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x08000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80142F3C } else { 0x80142F08 };
            }
            0x80142F08 => {
                cyc += 1;
                p.r[17] = 0x08000000;
                cur_pc = 0x80142F0C;
            }
            0x80142F0C => {
                cyc += 2;
                p.r[31] = 0x80142F14;
                p.cycles = cyc; p.pc = 0x801439D8; return;
            }
            0x80142F14 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80142FC0 } else { 0x80142F1C };
            }
            0x80142F1C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] & p.r[17];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80142F0C } else { 0x80142F3C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80142F3C => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[16] == p.r[2];
                cur_pc = if b_taken { 0x80142F70 } else { 0x80142F4C };
            }
            0x80142F4C => {
                cyc += 1;
                p.r[3] = 0xFFFFFFFF;
                cur_pc = 0x80142F50;
            }
            0x80142F50 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FB];
                                p.r[2] = p.r32(p.r[2]);
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[18], p.r[2]);
                let b_taken = p.r[16] != p.r[3];
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80142F50 } else { 0x80142F70 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80142F70 => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[3] = 0x04000000;
                cur_pc = if b_taken { 0x80142FBC } else { 0x80142F78 };
            }
            0x80142F78 => {
                cyc += 17;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                p.r[3] = p.r[3] | 0x3;
                p.w32(p.r[2], p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FD];
                p.r[4] = 0x01000000;
                p.w32(p.r[2], p.r[18]);
                p.r[2] = p.r[20] << 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FE];
                p.r[2] = p.r[2] | 0x10;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                p.r[4] = 0x01000200;
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80142FBC;
            }
            0x80142FBC => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80142FC0;
            }
            0x80142FC0 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80142FE4 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.w32(p.r[2], p.r[4]);
                p.r[2] = p.r[4] >> 24;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80193950;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1], p.r[4] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143010 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.r[1] = 0x80193950;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1]) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143028 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[6] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = 0x04000000;
                p.w32(p.r[3], p.r[2]);
                let b_taken = p.r[5] == 0u32;
                p.r[2] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8014306C; return; }
                cur_pc = 0x80143048;
            }
            0x80143048 => {
                cyc += 1;
                p.r[5] = 0xFFFFFFFF;
                cur_pc = 0x8014304C;
            }
            0x8014304C => {
                cyc += 8;
                p.r[3] = p.r32(p.r[4]);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FB];
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[2], p.r[3]);
                let b_taken = p.r[6] != p.r[5];
                p.r[2] = 0x00000000;
                if !b_taken { p.cycles = cyc; p.pc = 0x8014306C; return; }
                cur_pc = 0x8014304C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014306c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014306C => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143078 => {
                cyc += 19;
                p.r[3] = 0x04000000;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                p.r[3] = 0x04000002;
                p.w32(p.r[2], p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FD];
                                p.w32(p.r[2], p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FE];
                p.r[3] = 0x01000000;
                p.w32(p.r[2], 0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                p.r[3] = 0x01000401;
                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801430C4 => {
                cyc += 12;
                p.r[2] = 0x10000000;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[4] = p.r[4] | p.r[2];
                p.w32(p.r[3], p.r[4]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FB];
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x00FFFFFF;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2] & p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801430F4 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[7] = p.r[6];
                p.r[31] = 0x80143108;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80143118; return;
            }
            0x80143108 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143118 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80143144;
                p.r[18] = p.r[7];
                p.cycles = cyc; p.pc = 0x801439A4; return;
            }
            0x80143144 => {
                cyc += 2;
                cur_pc = 0x80143164;
            }
            0x8014314C => {
                cyc += 2;
                p.r[31] = 0x80143154;
                p.cycles = cyc; p.pc = 0x801439D8; return;
            }
            0x80143154 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                if b_taken { p.cycles = cyc; p.pc = 0x801433EC; return; }
                cur_pc = 0x8014315C;
            }
            0x8014315C => {
                cyc += 2;
                p.r[31] = 0x80143164;
                p.cycles = cyc; p.pc = 0x8014340C; return;
            }
            0x80143164 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F108];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x8014314C } else { 0x80143184 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80143184 => {
                cyc += 2;
                p.r[31] = 0x8014318C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x8014318C => {
                cyc += 10;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017C324;
                p.r[4] = 0x00000001;
                p.w32_ram(0x5F0C9, p.r[4]);
                p.r[3] = 0x80180000;
                p.r[3] = (p.ram[0x5F0C7] >> 8) & 0xFF;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F10A, p.r[2]);
                let b_taken = p.r[3] == 0u32;
                p.r[4] = 0x04000000;
                cur_pc = if b_taken { 0x80143204 } else { 0x801431B4 };
            }
            0x801431B4 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F109];
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80143264 } else { 0x801431D0 };
            }
            0x801431D0 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80143264 } else { 0x801431F0 };
            }
            0x801431F0 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0CA];
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80143264 } else { 0x80143204 };
            }
            0x80143204 => {
                cyc += 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                cur_pc = 0x8014320C;
            }
            0x8014320C => {
                cyc += 6;
                                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8014320C } else { 0x80143224 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80143224 => {
                cyc += 3;
                p.r[4] = p.r[16];
                let j_tgt = p.r[19];
                p.r[31] = 0x80143230;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143230 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F10A];
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C410;
                p.w32_ram(0x5F104, p.r[19]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F105, p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F106, p.r[18]);
                p.r[31] = 0x8014325C;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x8014325C => {
                cyc += 2;
                p.r[2] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801433EC; return;
            }
            0x80143264 => {
                cyc += 4;
                p.r[5] = 0x80140000;
                p.r[5] = 0x8014340C;
                p.r[31] = 0x80143274;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80145350; return;
            }
            0x80143274 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[6] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80143328; return; }
                cur_pc = 0x8014327C;
            }
            0x8014327C => {
                cyc += 4;
                p.r[8] = 0x801F0000;
                p.r[8] = 0x801F72AC;
                p.r[7] = p.r[16];
                p.r[2] = p.r[17];
                p.cycles = cyc; p.pc = 0x8014328C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014328c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014328C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80143298 } else { 0x80143294 };
            }
            0x80143294 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                cur_pc = 0x80143298;
            }
            0x80143298 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[6] << 2;
                cur_pc = if b_taken { 0x801432DC } else { 0x801432A8 };
            }
            0x801432A8 => {
                cyc += 13;
                p.r[5] = p.r32(p.r[7]);
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4], p.r[5]);
                p.r[2] = p.r[17];
                cur_pc = 0x8014328C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801432DC => {
                cyc += 19;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F108];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 5;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[3] = 0x801F0000;
                p.r[3] = 0x801F72AC;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A4;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1], p.r[2]);
                cur_pc = 0x80143350;
            }
            0x80143328 => {
                cyc += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], p.r[16]);
                cur_pc = 0x80143350;
            }
            0x80143350 => {
                cyc += 30;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], p.r[18]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1], p.r[19]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F108];
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F10A];
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3F;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F108, p.r[2]);
                p.r[31] = 0x801433C8;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x801433C8 => {
                cyc += 2;
                p.r[31] = 0x801433D0;
                p.cycles = cyc; p.pc = 0x8014340C; return;
            }
            0x801433D0 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F108];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] & 0x3F;
                cur_pc = 0x801433EC;
            }
            0x801433EC => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014340C => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r32(p.r[2]);
                p.r[16] = 0x01000000;
                p.r[2] = p.r[2] & p.r[16];
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8014370C; return; }
                cur_pc = 0x80143434;
            }
            0x80143434 => {
                cyc += 2;
                p.r[31] = 0x8014343C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x8014343C => {
                cyc += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F108];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F10B, p.r[2]);
                let b_taken = p.r[4] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x80143660; return; }
                cur_pc = 0x8014345C;
            }
            0x8014345C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r[2] & p.r[16];
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80143660; return; }
                cur_pc = 0x8014347C;
            }
            0x8014347C => {
                cyc += 2;
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017C410;
                cur_pc = 0x80143484;
            }
            0x80143484 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F109];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3F;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801434C4 } else { 0x801434A4 };
            }
            0x801434A4 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C328;
                p.r[2] = p.ram[0x5F0CA];
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x801434C4 } else { 0x801434BC };
            }
            0x801434BC => {
                cyc += 2;
                p.r[31] = 0x801434C4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80145350; return;
            }
            0x801434C4 => {
                cyc += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x801434FC } else { 0x801434E4 };
            }
            0x801434E4 => {
                cyc += 1;
                p.r[4] = 0x04000000;
                cur_pc = 0x801434E8;
            }
            0x801434E8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] & p.r[4];
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801434E8 } else { 0x801434FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801434FC => {
                cyc += 31;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F109];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1]);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F109];
                p.r[3] = p.r[3] << 5;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1]);
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A0;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1]);
                                let j_tgt = p.r[2];
                p.r[31] = 0x80143578;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143578(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80143578 => {
                cyc += 48;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A0;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                p.w32(p.r[16], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A4;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[1] = 0x801F0000;
                p.r[1] = 0x801F72A8;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1]);
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F109];
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] & 0x3F;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F109, p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F109];
                                cur_pc = 0x80143638;
            }
            0x80143638 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80143660 } else { 0x80143640 };
            }
            0x80143640 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80143484; return; }
                cur_pc = 0x80143660;
            }
            0x80143660 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F10B];
                p.r[31] = 0x80143670;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x80143670 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F109];
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x801436F0 } else { 0x8014368C };
            }
            0x8014368C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801436F0 } else { 0x801436AC };
            }
            0x801436AC => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8017C324;
                p.r[2] = p.ram[0x5F0C9];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801436F0 } else { 0x801436C4 };
            }
            0x801436C4 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0CA];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801436F0 } else { 0x801436D8 };
            }
            0x801436D8 => {
                cyc += 6;
                p.w32(p.r[3], 0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0CA];
                                let j_tgt = p.r[2];
                p.r[31] = 0x801436F0;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801436F0 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F108];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] & 0x3F;
                cur_pc = 0x8014370C;
            }
            0x8014370C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143720 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80143738;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x80143738 => {
                cyc += 11;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F109, 0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F10C, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F108, p.r[3]);
                p.r[3] = p.r[16] & 0x7;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80143774 } else { 0x80143764 };
            }
            0x80143764 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000401;
                cur_pc = if b_taken { 0x801437D8 } else { 0x8014376C };
            }
            0x8014376C => {
                cyc += 2;
                cur_pc = 0x80143824;
            }
            0x80143774 => {
                cyc += 18;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FF];
                p.r[2] = 0x00000401;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F103];
                p.r[4] = 0x80190000;
                p.r[4] = 0x80193950;
                p.r[2] = p.r32(p.r[3]);
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2] | 0x800;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                p.r[6] = 0x00000100;
                p.w32(p.r[2], 0u32);
                p.r[31] = 0x801437BC;
                p.cycles = cyc; p.pc = 0x80143C24; return;
            }
            0x801437BC => {
                cyc += 5;
                p.r[4] = 0x801F0000;
                p.r[4] = 0x801F72A0;
                p.r[5] = 0x00000000;
                p.r[31] = 0x801437D0;
                p.r[6] = 0x00001800;
                p.cycles = cyc; p.pc = 0x80143C24; return;
            }
            0x801437D0 => {
                cyc += 2;
                cur_pc = 0x80143824;
            }
            0x801437D8 => {
                cyc += 19;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FF];
                                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F103];
                                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] | 0x800;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = 0x02000000;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = 0x01000000;
                p.w32(p.r[3], p.r[2]);
                cur_pc = 0x80143824;
            }
            0x80143824 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F10C];
                p.r[31] = 0x80143834;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x80143834 => {
                cyc += 3;
                p.r[2] = p.r[16] & 0x7;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x80143848 } else { 0x80143840 };
            }
            0x80143840 => {
                cyc += 2;
                p.r[31] = 0x80143848;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80143B44; return;
            }
            0x80143848 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8014385C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = if b_taken { 0x80143910 } else { 0x8014386C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014386c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8014386C => {
                cyc += 2;
                p.r[31] = 0x80143874;
                p.cycles = cyc; p.pc = 0x801439A4; return;
            }
            0x80143874 => {
                cyc += 2;
                cur_pc = 0x80143894;
            }
            0x8014387C => {
                cyc += 2;
                p.r[31] = 0x80143884;
                p.cycles = cyc; p.pc = 0x8014340C; return;
            }
            0x80143884 => {
                cyc += 2;
                p.r[31] = 0x8014388C;
                p.cycles = cyc; p.pc = 0x801439D8; return;
            }
            0x8014388C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80143990 } else { 0x80143894 };
            }
            0x80143894 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F108];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F109];
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x801438C8 } else { 0x801438B0 };
            }
            0x801438B0 => {
                cyc += 2;
                cur_pc = 0x8014387C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801438B8 => {
                cyc += 2;
                p.r[31] = 0x801438C0;
                p.cycles = cyc; p.pc = 0x801439D8; return;
            }
            0x801438C0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80143990 } else { 0x801438C8 };
            }
            0x801438C8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801438B8 } else { 0x801438E8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801438E8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x801438B8 } else { 0x80143908 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80143908 => {
                cyc += 2;
                cur_pc = 0x80143990;
            }
            0x80143910 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F108];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[16] = p.r[2] & 0x3F;
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8014393C } else { 0x80143934 };
            }
            0x80143934 => {
                cyc += 2;
                p.r[31] = 0x8014393C;
                p.cycles = cyc; p.pc = 0x8014340C; return;
            }
            0x8014393C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x01000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014397C } else { 0x8014395C };
            }
            0x8014395C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x04000000;
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8014398C } else { 0x8014397C };
            }
            0x8014397C => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x80143990 } else { 0x80143984 };
            }
            0x80143984 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x80143990;
            }
            0x8014398C => {
                cyc += 1;
                p.r[2] = p.r[16];
                cur_pc = 0x80143990;
            }
            0x80143990 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801439A4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801439B4;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x801439B4 => {
                cyc += 9;
                p.r[2] = p.r[2].wrapping_add(0x000000F0);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F10D, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F10E, 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801439D8 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x801439E8;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x801439E8 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F10D];
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80143A28 } else { 0x80143A00 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143a00(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80143A00 => {
                cyc += 10;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F10E];
                                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F10E, p.r[2]);
                p.r[2] = 0x000F0000;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80143B30 } else { 0x80143A28 };
            }
            0x80143A28 => {
                cyc += 20;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0B38;
                p.r[2] = p.r32(p.r[3]);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F108];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FD];
                p.r[8] = 0x80180000;
                p.r[8] = p.ram[0x5F109];
                p.r[2] = p.r32(p.r[2]);
                p.r[5] = p.r[5].wrapping_sub(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FF];
                p.r[6] = p.r32(p.r[3]);
                p.r[7] = p.r32(p.r[2]);
                p.r[31] = 0x80143A78;
                p.r[5] = p.r[5] & 0x3F;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80143A78 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8017C410;
                p.r[5] = p.ram[0x5F104];
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x5F105];
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x5F106];
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D0B6C;
                p.r[31] = 0x80143AA4;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80143AA4 => {
                cyc += 2;
                p.r[31] = 0x80143AAC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x80143AAC => {
                cyc += 31;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F109, 0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F109];
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F10C, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F108, p.r[3]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FF];
                p.r[2] = 0x00000401;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F103];
                                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] | 0x800;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = 0x02000000;
                p.w32(p.r[3], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = 0x01000000;
                p.w32(p.r[3], p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x5F10C];
                p.r[31] = 0x80143B28;
                p.cycles = cyc; p.pc = 0x8014546C; return;
            }
            0x80143B28 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80143B34;
            }
            0x80143B30 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80143B34;
            }
            0x80143B34 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143B44 => {
                cyc += 14;
                p.r[3] = 0x10000000;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                p.r[3] = 0x10000007;
                p.w32(p.r[2], p.r[3]);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x5F0FB];
                p.r[3] = 0x00FF0000;
                p.r[2] = p.r32(p.r[5]);
                p.r[3] = 0x00FFFFFF;
                p.r[2] = p.r[2] & p.r[3];
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] == p.r[3];
                p.r[3] = 0xE1000000;
                cur_pc = if b_taken { 0x80143BF0 } else { 0x80143B7C };
            }
            0x80143B7C => {
                cyc += 19;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FC];
                                p.r[2] = p.r32(p.r[2]);
                p.r[3] = p.r[3] | 0x1000;
                p.r[2] = p.r[2] & 0x3FFF;
                p.r[2] = p.r[2] | p.r[3];
                p.w32(p.r[5], p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F0FB];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = p.r32(p.r[2]);
                                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r[2] & 0x1000;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] & 0x8;
                cur_pc = if b_taken { 0x80143BD0 } else { 0x80143BC8 };
            }
            0x80143BC8 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x80143C1C;
            }
            0x80143BD0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x20000000;
                cur_pc = if b_taken { 0x80143BE0 } else { 0x80143BD8 };
            }
            0x80143BD8 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x80143C1C;
            }
            0x80143BE0 => {
                cyc += 4;
                p.r[2] = p.r[2] | 0x504;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = 0x00000002;
                cur_pc = 0x80143C1C;
            }
            0x80143BF0 => {
                cyc += 3;
                p.r[2] = p.r[4] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x09000000;
                cur_pc = if b_taken { 0x80143C18 } else { 0x80143BFC };
            }
            0x80143BFC => {
                cyc += 7;
                p.r[4] = p.r[4] | 0x1;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F0FC];
                p.r[2] = 0x00000004;
                p.w32(p.r[3], p.r[4]);
                cur_pc = 0x80143C1C;
            }
            0x80143C18 => {
                cyc += 1;
                p.r[2] = 0x00000003;
                cur_pc = 0x80143C1C;
            }
            0x80143C1C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143C24 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[6] == 0u32;
                p.r[2] = p.r[6].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x80143C44 } else { 0x80143C30 };
            }
            0x80143C30 => {
                cyc += 1;
                p.r[3] = 0xFFFFFFFF;
                cur_pc = 0x80143C34;
            }
            0x80143C34 => {
                cyc += 4;
                p.w8(p.r[4], p.r[5] as u8);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80143C34 } else { 0x80143C44 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80143C44 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143C50 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[8] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = 0x00000001;
                let b_taken = p.r[16] == p.r[2];
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[19] as u16);
                if b_taken { p.cycles = cyc; p.pc = 0x80143CE0; return; }
                cur_pc = 0x80143C98;
            }
            0x80143C98 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80143CB4 } else { 0x80143CA4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143ca4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80143CA4 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80143CC8 } else { 0x80143CAC };
            }
            0x80143CAC => {
                cyc += 2;
                cur_pc = 0x80143CFC;
            }
            0x80143CB4 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80143CF4 } else { 0x80143CC0 };
            }
            0x80143CC0 => {
                cyc += 2;
                cur_pc = 0x80143CFC;
            }
            0x80143CC8 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80143CD4 } else { 0x80143CD0 };
            }
            0x80143CD0 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x00000003);
                cur_pc = 0x80143CD4;
            }
            0x80143CD4 => {
                cyc += 3;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                cur_pc = 0x80143CF8;
            }
            0x80143CE0 => {
                cyc += 5;
                p.r[2] = p.r[3] >> 31;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                cur_pc = 0x80143CF8;
            }
            0x80143CF4 => {
                cyc += 1;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[3] as u16);
                cur_pc = 0x80143CF8;
            }
            0x80143CF8 => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = 0x80143CFC;
            }
            0x80143CFC => {
                cyc += 2;
                p.r[31] = 0x80143D04;
                p.r[5] = p.r[8];
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80143D04 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[5] = p.r[18];
                p.r[6] = p.r[17];
                p.r[31] = 0x80143D18;
                p.r[7] = p.r[19];
                p.cycles = cyc; p.pc = 0x80144978; return;
            }
            0x80143D18 => {
                cyc += 9;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143D3C => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[6];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[5] = p.r[2];
                p.r[2] = 0x00000100;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[17] as u16);
                p.r[31] = 0x80143D7C;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80143D7C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80143D88;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80144A40; return;
            }
            0x80143D88 => {
                cyc += 7;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143DA4 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80143DD8;
                p.r[16] = p.r[7];
                p.cycles = cyc; p.pc = 0x80145E00; return;
            }
            0x80143DD8 => {
                cyc += 17;
                p.r[2] = 0x00000001;
                p.w16(p.r[20], p.r[17] as u16);
                p.w16(p.r[20].wrapping_add(0x00000002), p.r[18] as u16);
                p.w16(p.r[20].wrapping_add(0x00000004), p.r[16] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x0000000E), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x00000012), 0u32 as u16);
                p.w8(p.r[20].wrapping_add(0x00000019), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x0000001B), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x00000016), p.r[2] as u8);
                p.w8(p.r[20].wrapping_add(0x00000017), 0u32 as u8);
                p.w16(p.r[20].wrapping_add(0x00000008), p.r[17] as u16);
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[18] as u16);
                p.r[31] = 0x80143E1C;
                p.w16(p.r[20].wrapping_add(0x00000006), p.r[19] as u16);
                p.cycles = cyc; p.pc = 0x801413B4; return;
            }
            0x80143E1C => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = p.r[20];
                cur_pc = if b_taken { 0x80143E34 } else { 0x80143E28 };
            }
            0x80143E28 => {
                cyc += 2;
                p.r[31] = 0x80143E30;
                p.cycles = cyc; p.pc = 0x801413B4; return;
            }
            0x80143E30 => {
                cyc += 1;
                p.r[2] = p.r[20];
                cur_pc = 0x80143E34;
            }
            0x80143E34 => {
                cyc += 12;
                p.r[3] = 0x0000000A;
                p.w16(p.r[2].wrapping_add(0x00000014), p.r[3] as u16);
                p.w8(p.r[2].wrapping_add(0x00000018), 0u32 as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143E64 => {
                cyc += 15;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[4];
                p.w16(p.r[2], p.r[5] as u16);
                p.w16(p.r[2].wrapping_add(0x00000002), p.r[6] as u16);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[7] as u16);
                p.w16(p.r[2].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[2].wrapping_add(0x0000000E), 0u32 as u16);
                p.w8(p.r[2].wrapping_add(0x00000011), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000010), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                let j_tgt = p.r[31];
                p.w16(p.r[2].wrapping_add(0x00000006), p.r[3] as u16);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143EA0 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) < 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80143ED8 } else { 0x80143EA8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80143ea8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80143EA8 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x5F16F];
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80143ED8 } else { 0x80143EC0 };
            }
            0x80143EC0 => {
                cyc += 6;
                p.r[2] = 0x80140000;
                p.r[2] = 0x80144580;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F170, p.r[4]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F0C6, p.r[2]);
                cur_pc = 0x80143ED8;
            }
            0x80143ED8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143EE0 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x8017C5C4;
                p.r[4] = 0x8017C5C4;
                p.r[5] = p.r[18];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x80143F14;
                p.r[6] = p.r[17].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80143D3C; return;
            }
            0x80143F14 => {
                cyc += 12;
                p.r[4] = p.r[16].wrapping_add(0x00000200);
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[1] = 0x80190000;
                p.w16_ram(0x65F95, 0, p.r[2] as u16);
                p.r[2] = 0x00000080;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000020;
                p.r[7] = p.r[18];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x80143F44;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80143C50; return;
            }
            0x80143F44 => {
                cyc += 9;
                p.r[4] = 0x80180000;
                p.r[4] = 0x8017C43C;
                p.r[5] = 0x00000000;
                p.r[1] = 0x80190000;
                p.w16_ram(0x65F94, 0, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F16F, 0u32);
                p.r[31] = 0x80143F68;
                p.r[6] = 0x00000180;
                p.cycles = cyc; p.pc = 0x80144968; return;
            }
            0x80143F68 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80143F84 => {
                cyc += 20;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F16F];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[2] = if (p.r[3] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                cur_pc = if b_taken { 0x80143FDC } else { 0x80143FD4 };
            }
            0x80143FD4 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80144228; return;
            }
            0x80143FDC => {
                cyc += 2;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[3] << 1;
                cur_pc = if b_taken { 0x80143FEC } else { 0x80143FE4 };
            }
            0x80143FE4 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x5F3F1, 0u32);
                cur_pc = 0x80143FEC;
            }
            0x80143FEC => {
                cyc += 13;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x5F3F1];
                p.r[2] = if p.r[19] < 0x00000001 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.r[1] = 0x8017C468;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1], p.r[2]);
                p.r[2] = p.r[18].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80144028 } else { 0x80144020 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

