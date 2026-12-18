// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8012C2F0 {
        if v_pc >= 0x8012B87C && v_pc <= 0x8012BA48 { f_8012b87c(p); return; }
        if v_pc >= 0x8012BA50 && v_pc <= 0x8012BBC0 { f_8012ba50(p); return; }
        if v_pc >= 0x8012BBD0 && v_pc <= 0x8012BD10 { f_8012bbd0(p); return; }
        if v_pc >= 0x8012BD28 && v_pc <= 0x8012BEAC { f_8012bd28(p); return; }
        if v_pc >= 0x8012BEB8 && v_pc <= 0x8012BFB0 { f_8012beb8(p); return; }
        if v_pc >= 0x8012BFB8 && v_pc <= 0x8012C078 { f_8012bfb8(p); return; }
        if v_pc >= 0x8012C088 && v_pc <= 0x8012C194 { f_8012c088(p); return; }
        if v_pc >= 0x8012C19C && v_pc <= 0x8012C2E0 { f_8012c19c(p); return; }
    } else {
        if v_pc >= 0x8012C2F0 && v_pc <= 0x8012C434 { f_8012c2f0(p); return; }
        if v_pc >= 0x8012C448 && v_pc <= 0x8012C5B4 { f_8012c448(p); return; }
        if v_pc >= 0x8012C608 && v_pc <= 0x8012C768 { f_8012c608(p); return; }
        if v_pc >= 0x8012C784 && v_pc <= 0x8012C858 { f_8012c784(p); return; }
        if v_pc >= 0x8012C860 && v_pc <= 0x8012C990 { f_8012c860(p); return; }
        if v_pc >= 0x8012C998 && v_pc <= 0x8012CAC0 { f_8012c998(p); return; }
        if v_pc >= 0x8012CAD0 && v_pc <= 0x8012CC10 { f_8012cad0(p); return; }
        if v_pc >= 0x8012CC34 && v_pc <= 0x8012CD30 { f_8012cc34(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8012b87c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012B87C => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012B884;
            }
            0x8012B884 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012B898 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[30]);
                p.r[30] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.r[19] = 0u32 | 0x140;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[31] = 0x8012B8E4;
                p.w8(p.r[29].wrapping_add(0x00000038), p.r[18] as u8);
                p.pc = 0x8014510C;
                return;
            }
            0x8012B8E4 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[22] = 0u32 | 0x140;
                p.r[31] = 0x8012B8F4;
                p.r[21] = 0u32 | 0xF0;
                p.pc = 0x801414CC;
                return;
            }
            0x8012B8F4 => {
                p.cycles += 2;
                p.r[31] = 0x8012B8FC;
                p.pc = 0x80121BAC;
                return;
            }
            0x8012B8FC => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012B9B8 } else { 0x8012B904 };
            }
            0x8012B904 => {
                p.cycles += 8;
                p.r[19] = 0u32 | 0x1E0;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x0000122C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[31] = 0x8012B924;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80143E64;
                return;
            }
            0x8012B924 => {
                p.cycles += 7;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1E0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[31] = 0x8012B940;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80143E64;
                return;
            }
            0x8012B940 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x0000123D), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001251), p.r[18] as u8);
                p.r[31] = 0x8012B958;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80141BA0;
                return;
            }
            0x8012B958 => {
                p.cycles += 9;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x00000FBC);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1E0;
                p.r[17] = 0u32 | 0x100;
                p.r[31] = 0x8012B97C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80143DA4;
                return;
            }
            0x8012B97C => {
                p.cycles += 7;
                p.r[16] = p.r[16].wrapping_add(0x0000005C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1E0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1E0;
                p.r[31] = 0x8012B998;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80143DA4;
                return;
            }
            0x8012B998 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00000FD4), p.r[18] as u8);
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001030), p.r[18] as u8);
                p.r[31] = 0x8012B9B0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80141AA4;
                return;
            }
            0x8012B9B0 => {
                p.cycles += 2;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = 0x8012B9F0;
            }
            0x8012B9B8 => {
                p.cycles += 7;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x0000122C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[31] = 0x8012B9D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80143E64;
                return;
            }
            0x8012B9D4 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0x00000014);
                p.r[5] = 0u32 | 0x140;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[31] = 0x8012B9EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80143E64;
                return;
            }
            0x8012B9EC => {
                p.cycles += 1;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = 0x8012B9F0;
            }
            0x8012B9F0 => {
                p.cycles += 16;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = p.r[20] & 0xFF;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x0000122C);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x00000038);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[21]);
                p.r[31] = 0x8012BA30;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x801384C4;
                return;
            }
            0x8012BA30 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012BAC4 } else { 0x8012BA40 };
                if b_taken { return; }
            }
            0x8012BA40 => {
                p.cycles += 2;
                p.r[31] = 0x8012BA48;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8012BA48 => {
                p.cycles += 2;
                p.r[31] = 0x8012BA50;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ba50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012BA50 => {
                p.cycles += 5;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.w16(p.r[29].wrapping_add(0x00000040), 0u32 as u16);
                let b_taken = p.r[20] == 0u32;
                p.w16(p.r[29].wrapping_add(0x00000042), 0u32 as u16);
                p.pc = if b_taken { 0x8012BA88 } else { 0x8012BA64 };
            }
            0x8012BA64 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[3] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012BA70 } else { 0x8012BA6C };
            }
            0x8012BA6C => {
                p.cycles += 1;
                p.r[3] = p.r[22].wrapping_add(0x0000000F);
                p.pc = 0x8012BA70;
            }
            0x8012BA70 => {
                p.cycles += 6;
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[2] as u16);
                p.pc = 0x8012BA8C;
            }
            0x8012BA88 => {
                p.cycles += 1;
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[22] as u16);
                p.pc = 0x8012BA8C;
            }
            0x8012BA8C => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000040);
                p.r[31] = 0x8012BA98;
                p.w16(p.r[29].wrapping_add(0x00000046), p.r[21] as u16);
                p.pc = 0x801417BC;
                return;
            }
            0x8012BA98 => {
                p.cycles += 2;
                p.r[31] = 0x8012BAA0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8012BAA0 => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00001240);
                p.r[31] = 0x8012BAB0;
                p.pc = 0x80141BA0;
                return;
            }
            0x8012BAB0 => {
                p.cycles += 5;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00001030);
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFE8);
                p.r[31] = 0x8012BAC4;
                p.w8(p.r[2].wrapping_add(0x00000000), 0u32 as u8);
                p.pc = 0x80141AA4;
                return;
            }
            0x8012BAC4 => {
                p.cycles += 14;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012BAFC => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[31] = 0x8012BB30;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.pc = 0x80121D38;
                return;
            }
            0x8012BB30 => {
                p.cycles += 2;
                p.r[31] = 0x8012BB38;
                p.pc = 0x80121550;
                return;
            }
            0x8012BB38 => {
                p.cycles += 2;
                p.r[31] = 0x8012BB40;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8012AA5C;
                return;
            }
            0x8012BB40 => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012BB50;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012BB50 => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012BB60;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121A2C;
                return;
            }
            0x8012BB60 => {
                p.cycles += 9;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9F;
                p.r[6] = 0u32 | 0x28;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00000CFC);
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[31] = 0x8012BB84;
                p.pc = 0x801136B8;
                return;
            }
            0x8012BB84 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.r[20] = 0u32 | 0x1;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012BBE8 } else { 0x8012BB98 };
                if b_taken { return; }
            }
            0x8012BB98 => {
                p.cycles += 6;
                p.r[2] = p.r[18].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BBB0;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.pc = 0x8012AB78;
                return;
            }
            0x8012BBB0 => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012BBC0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012BBC0 => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012BBD0;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80121A2C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012bbd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012BBD0 => {
                p.cycles += 6;
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8012BB98 } else { 0x8012BBE8 };
                if b_taken { return; }
            }
            0x8012BBE8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012BC48 } else { 0x8012BBF8 };
            }
            0x8012BBF8 => {
                p.cycles += 6;
                p.r[2] = p.r[18].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BC10;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.pc = 0x8012AB78;
                return;
            }
            0x8012BC10 => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012BC20;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012BC20 => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012BC30;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80121A2C;
                return;
            }
            0x8012BC30 => {
                p.cycles += 6;
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8012BBF8 } else { 0x8012BC48 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012BC48 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012BC54;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80121D38;
                return;
            }
            0x8012BC54 => {
                p.cycles += 2;
                p.r[31] = 0x8012BC5C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8012A998;
                return;
            }
            0x8012BC5C => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012BC6C;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012BC6C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[31] = 0x8012BC78;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80128CE4;
                return;
            }
            0x8012BC78 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9F;
                p.r[6] = 0u32 | 0x28;
                p.r[31] = 0x8012BC8C;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012BC8C => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                p.r[20] = 0u32 | 0x1;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012BCF8 } else { 0x8012BCA0 };
            }
            0x8012BCA0 => {
                p.cycles += 2;
                p.r[22] = 0x80010000;
                p.r[22] = p.r[22] | 0x9C40;
                p.pc = 0x8012BCA8;
            }
            0x8012BCA8 => {
                p.cycles += 6;
                p.r[2] = p.r[18].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BCC0;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.pc = 0x8012AB20;
                return;
            }
            0x8012BCC0 => {
                p.cycles += 4;
                p.r[16] = p.r[21].wrapping_add(p.r[22]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012BCD0;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012BCD0 => {
                p.cycles += 4;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012BCE0;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80120EF4;
                return;
            }
            0x8012BCE0 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x8012BCA8 } else { 0x8012BCF8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012BCF8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012BD60 } else { 0x8012BD08 };
                if b_taken { return; }
            }
            0x8012BD08 => {
                p.cycles += 2;
                p.r[22] = 0x80010000;
                p.r[22] = p.r[22] | 0x9C40;
                p.pc = 0x8012BD10;
            }
            0x8012BD10 => {
                p.cycles += 6;
                p.r[2] = p.r[18].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BD28;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.pc = 0x8012AB20;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012bd28(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012BD28 => {
                p.cycles += 4;
                p.r[16] = p.r[21].wrapping_add(p.r[22]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012BD38;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012BD38 => {
                p.cycles += 4;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012BD48;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80120EF4;
                return;
            }
            0x8012BD48 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                p.pc = if b_taken { 0x8012BD10 } else { 0x8012BD60 };
                if b_taken { return; }
            }
            0x8012BD60 => {
                p.cycles += 2;
                p.r[31] = 0x8012BD68;
                p.pc = 0x801215EC;
                return;
            }
            0x8012BD68 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012BD94 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[31] = 0x8012BDB4;
                p.pc = 0x8011995C;
                return;
            }
            0x8012BDB4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012BDFC } else { 0x8012BDC4 };
            }
            0x8012BDC4 => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(p.r[16]);
                p.pc = 0x8012BDC8;
            }
            0x8012BDC8 => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BDDC;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.pc = 0x8012B044;
                return;
            }
            0x8012BDDC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012BDE8;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011A29C;
                return;
            }
            0x8012BDE8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(p.r[16]);
                p.pc = if b_taken { 0x8012BDC8 } else { 0x8012BDFC };
                if p.cycles >= p.next_event { return; }
            }
            0x8012BDFC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012BE44 } else { 0x8012BE0C };
            }
            0x8012BE0C => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(p.r[16]);
                p.pc = 0x8012BE10;
            }
            0x8012BE10 => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BE24;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.pc = 0x8012B044;
                return;
            }
            0x8012BE24 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012BE30;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011A54C;
                return;
            }
            0x8012BE30 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(p.r[16]);
                p.pc = if b_taken { 0x8012BE10 } else { 0x8012BE44 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012BE44 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012BE5C => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.w16(p.r[29].wrapping_add(0x00000038), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000040), 0u32 as u16);
                p.r[4] = 0u32 | 0x6;
                p.pc = 0x8012BEA4;
            }
            0x8012BEA4 => {
                p.cycles += 2;
                p.r[31] = 0x8012BEAC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012BEAC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012BEC8 } else { 0x8012BEB8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012beb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012BEB8 => {
                p.cycles += 2;
                p.r[31] = 0x8012BEC0;
                p.pc = 0x80150E00;
                return;
            }
            0x8012BEC0 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x6;
                p.pc = 0x8012BEA4;
                return;
            }
            0x8012BEC8 => {
                p.cycles += 2;
                p.r[31] = 0x8012BED0;
                p.pc = 0x80113F30;
                return;
            }
            0x8012BED0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012BF0C } else { 0x8012BEE0 };
            }
            0x8012BEE0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012BF04 } else { 0x8012BEF4 };
            }
            0x8012BEF4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8012BF0C } else { 0x8012BF04 };
            }
            0x8012BF04 => {
                p.cycles += 2;
                p.r[31] = 0x8012BF0C;
                p.pc = 0x8012A910;
                return;
            }
            0x8012BF0C => {
                p.cycles += 2;
                p.r[31] = 0x8012BF14;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8012BF14 => {
                p.cycles += 2;
                p.r[31] = 0x8012BF1C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x8012BF1C => {
                p.cycles += 2;
                p.r[31] = 0x8012BF24;
                p.pc = 0x80121BAC;
                return;
            }
            0x8012BF24 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012BFB0 } else { 0x8012BF34 };
            }
            0x8012BF34 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012BFB0 } else { 0x8012BF48 };
            }
            0x8012BF48 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF4);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012BFB0 } else { 0x8012BF60 };
            }
            0x8012BF60 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012BFB0 } else { 0x8012BF70 };
            }
            0x8012BF70 => {
                p.cycles += 2;
                p.r[31] = 0x8012BF78;
                p.pc = 0x801292A4;
                return;
            }
            0x8012BF78 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xA1;
                p.r[31] = 0x8012BF8C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80114284;
                return;
            }
            0x8012BF8C => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = 0u32 | 0x9F;
                p.r[7] = 0x80190000;
                p.r[7] = p.r[7].wrapping_add(0x00001074);
                p.r[31] = 0x8012BFA4;
                p.r[6] = 0u32 | 0xDE;
                p.pc = 0x801136B8;
                return;
            }
            0x8012BFA4 => {
                p.cycles += 2;
                p.r[31] = 0x8012BFAC;
                p.r[4] = 0u32 | 0x5;
                p.pc = 0x801142B0;
                return;
            }
            0x8012BFAC => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8012BFB0;
            }
            0x8012BFB0 => {
                p.cycles += 2;
                p.r[31] = 0x8012BFB8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121D38;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012bfb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012BFB8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8012BFD8 } else { 0x8012BFC8 };
            }
            0x8012BFC8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C024 } else { 0x8012BFD8 };
            }
            0x8012BFD8 => {
                p.cycles += 2;
                p.r[31] = 0x8012BFE0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129AF8;
                return;
            }
            0x8012BFE0 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012C014 } else { 0x8012BFEC };
            }
            0x8012BFEC => {
                p.cycles += 2;
                p.r[31] = 0x8012BFF4;
                p.pc = 0x80129AF8;
                return;
            }
            0x8012BFF4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012C014 } else { 0x8012C000 };
            }
            0x8012C000 => {
                p.cycles += 2;
                p.r[31] = 0x8012C008;
                p.pc = 0x80129AF8;
                return;
            }
            0x8012C008 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012C018 } else { 0x8012C014 };
            }
            0x8012C014 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8012C018;
            }
            0x8012C018 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8012C024 } else { 0x8012C020 };
            }
            0x8012C020 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8012C024;
            }
            0x8012C024 => {
                p.cycles += 2;
                p.r[31] = 0x8012C02C;
                p.pc = 0x800D1C24;
                return;
            }
            0x8012C02C => {
                p.cycles += 3;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000026)) as u32;
                p.r[31] = 0x8012C038;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801206F4;
                return;
            }
            0x8012C038 => {
                p.cycles += 3;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000027)) as u32;
                p.r[31] = 0x8012C044;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x801206F4;
                return;
            }
            0x8012C044 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[31] = 0x8012C050;
                p.pc = 0x8011ED88;
                return;
            }
            0x8012C050 => {
                p.cycles += 3;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[31] = 0x8012C05C;
                p.pc = 0x8011A268;
                return;
            }
            0x8012C05C => {
                p.cycles += 3;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[31] = 0x8012C068;
                p.pc = 0x8011D5D0;
                return;
            }
            0x8012C068 => {
                p.cycles += 2;
                p.r[31] = 0x8012C070;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BAFC;
                return;
            }
            0x8012C070 => {
                p.cycles += 2;
                p.r[31] = 0x8012C078;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BD94;
                return;
            }
            0x8012C078 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[22] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012C0A0 } else { 0x8012C088 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c088(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012C088 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[19] = 0u32 | 0x2;
                p.pc = if b_taken { 0x8012C0A4 } else { 0x8012C098 };
            }
            0x8012C098 => {
                p.cycles += 2;
                p.r[31] = 0x8012C0A0;
                p.pc = 0x800D3850;
                return;
            }
            0x8012C0A0 => {
                p.cycles += 1;
                p.r[19] = 0u32 | 0x2;
                p.pc = 0x8012C0A4;
            }
            0x8012C0A4 => {
                p.cycles += 2;
                p.r[21] = 0u32 | 0x9F;
                p.r[30] = 0u32 | 0x8C;
                p.pc = 0x8012C0AC;
            }
            0x8012C0AC => {
                p.cycles += 2;
                let b_taken = p.r[20] != 0u32;
                p.pc = if b_taken { 0x8012C868 } else { 0x8012C0B4 };
                if b_taken { return; }
            }
            0x8012C0B4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[31] = 0x8012C0C0;
                p.pc = 0x80128DB4;
                return;
            }
            0x8012C0C0 => {
                p.cycles += 2;
                p.r[31] = 0x8012C0C8;
                p.pc = 0x80112820;
                return;
            }
            0x8012C0C8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012C0D4;
                p.pc = 0x801605B4;
                return;
            }
            0x8012C0D4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012C0E0;
                p.pc = 0x8016016C;
                return;
            }
            0x8012C0E0 => {
                p.cycles += 2;
                p.r[31] = 0x8012C0E8;
                p.r[4] = 0u32 | 0x6;
                p.pc = 0x801142B0;
                return;
            }
            0x8012C0E8 => {
                p.cycles += 2;
                p.r[31] = 0x8012C0F0;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x801142B0;
                return;
            }
            0x8012C0F0 => {
                p.cycles += 2;
                p.r[31] = 0x8012C0F8;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801142B0;
                return;
            }
            0x8012C0F8 => {
                p.cycles += 2;
                p.r[31] = 0x8012C100;
                p.pc = 0x800D1318;
                return;
            }
            0x8012C100 => {
                p.cycles += 12;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000018)) as u32;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012C130;
                p.r[4] = p.r[6].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012C130 => {
                p.cycles += 12;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[2] = ((p.r[3] as i32) >> 31) as u32;
                p.r[3] = p.r[3] & p.r[2];
                p.r[2] = if (p.r[20] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C164 } else { 0x8012C160 };
            }
            0x8012C160 => {
                p.cycles += 1;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012C164;
            }
            0x8012C164 => {
                p.cycles += 6;
                p.r[5] = p.r[7] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[7]);
                p.r[31] = 0x8012C17C;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x8012C17C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012C188;
                p.pc = 0x801605B4;
                return;
            }
            0x8012C188 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012C194;
                p.pc = 0x8016016C;
                return;
            }
            0x8012C194 => {
                p.cycles += 2;
                p.r[31] = 0x8012C19C;
                p.pc = 0x800D1858;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c19c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012C19C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = 0u32 | 0x73;
                p.r[6] = 0u32 | 0x19;
                p.r[31] = 0x8012C1B0;
                p.r[7] = 0u32 | 0x8;
                p.pc = 0x80114284;
                return;
            }
            0x8012C1B0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x73;
                p.r[6] = 0u32 | 0x19;
                p.r[31] = 0x8012C1C4;
                p.r[7] = 0u32 | 0x8;
                p.pc = 0x80114284;
                return;
            }
            0x8012C1C4 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x73;
                p.r[6] = 0u32 | 0x19;
                p.r[31] = 0x8012C1D8;
                p.r[7] = 0u32 | 0x8;
                p.pc = 0x80114284;
                return;
            }
            0x8012C1D8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.r[2] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012C7AC } else { 0x8012C1EC };
                if b_taken { return; }
            }
            0x8012C1EC => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFCA8));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8012C210 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8012C21C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C21C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8012C228;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80119834;
                return;
            }
            0x8012C228 => {
                p.cycles += 2;
                let b_taken = p.r[18] != p.r[22];
                p.pc = if b_taken { 0x8012C0AC } else { 0x8012C230 };
                if b_taken { return; }
            }
            0x8012C230 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C238 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[19];
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012C258 } else { 0x8012C240 };
            }
            0x8012C240 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012C2F8 } else { 0x8012C248 };
                if b_taken { return; }
            }
            0x8012C248 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[22];
                p.pc = if b_taken { 0x8012C260 } else { 0x8012C250 };
            }
            0x8012C250 => {
                p.cycles += 2;
                p.pc = 0x8012C2F8;
                return;
            }
            0x8012C258 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x8012C848;
                return;
            }
            0x8012C260 => {
                p.cycles += 8;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[17].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C2D8 } else { 0x8012C280 };
            }
            0x8012C280 => {
                p.cycles += 15;
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF880);
                p.r[7] = 0u32 | 0x9F;
                p.r[2] = 0u32 | 0x50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[31] = 0x8012C2BC;
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.pc = 0x8012B5FC;
                return;
            }
            0x8012C2BC => {
                p.cycles += 4;
                p.r[20] = 0u32 | 0x1;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8012C2CC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C2CC => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8012C2D8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80119834;
                return;
            }
            0x8012C2D8 => {
                p.cycles += 2;
                p.r[31] = 0x8012C2E0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8012C2E0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000001F0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012C79C } else { 0x8012C2F0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c2f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012C2F0 => {
                p.cycles += 2;
                p.pc = 0x8012C854;
                return;
            }
            0x8012C2F8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8012C4C8 } else { 0x8012C308 };
                if b_taken { return; }
            }
            0x8012C308 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = 0u32 | 0xD;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012C348 } else { 0x8012C320 };
            }
            0x8012C320 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != p.r[19];
                p.pc = if b_taken { 0x8012C34C } else { 0x8012C330 };
            }
            0x8012C330 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8012C34C } else { 0x8012C348 };
            }
            0x8012C348 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000001C), p.r[22] as u8);
                p.pc = 0x8012C34C;
            }
            0x8012C34C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C410 } else { 0x8012C35C };
            }
            0x8012C35C => {
                p.cycles += 21;
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF88C);
                p.r[7] = 0u32 | 0x9F;
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[17].wrapping_add(0x0000001C), p.r[22] as u8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF8BC);
                p.r[8] = 0u32 | 0x78;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF8EC);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C3B0;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.pc = 0x8012B5FC;
                return;
            }
            0x8012C3B0 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x78;
                p.r[31] = 0x8012C3BC;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801290CC;
                return;
            }
            0x8012C3BC => {
                p.cycles += 6;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012C3D4;
                p.r[6] = 0u32 | 0xD;
                p.pc = 0x8012CBC4;
                return;
            }
            0x8012C3D4 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012C3E0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8012CBF8;
                return;
            }
            0x8012C3E0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012C3EC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C3EC => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012C3F8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80119834;
                return;
            }
            0x8012C3F8 => {
                p.cycles += 2;
                p.r[31] = 0x8012C400;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BAFC;
                return;
            }
            0x8012C400 => {
                p.cycles += 2;
                p.r[31] = 0x8012C408;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BD94;
                return;
            }
            0x8012C408 => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C410 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C4A8 } else { 0x8012C420 };
                if b_taken { return; }
            }
            0x8012C420 => {
                p.cycles += 2;
                p.r[31] = 0x8012C428;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C428 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012C434;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80119834;
                return;
            }
            0x8012C434 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x8012C448;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = 0x8012ACB8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c448(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012C448 => {
                p.cycles += 19;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF91C);
                p.r[7] = 0u32 | 0x9F;
                p.r[3] = 0u32 | 0x50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF930);
                p.r[8] = 0u32 | 0x78;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C494;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.pc = 0x8012B5FC;
                return;
            }
            0x8012C494 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x12C;
                p.r[31] = 0x8012C4A0;
                p.r[5] = 0u32 | 0x258;
                p.pc = 0x801290CC;
                return;
            }
            0x8012C4A0 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C4A8 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8012C4B4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C4B4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8012C4C0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80119834;
                return;
            }
            0x8012C4C0 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C4C8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[2] = 0u32 | 0x8;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8012C680 } else { 0x8012C4D8 };
                if b_taken { return; }
            }
            0x8012C4D8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C5A4 } else { 0x8012C4E8 };
            }
            0x8012C4E8 => {
                p.cycles += 21;
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF93C);
                p.r[7] = 0u32 | 0x9F;
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[17].wrapping_add(0x0000001D), p.r[22] as u8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF96C);
                p.r[8] = 0u32 | 0x78;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF99C);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C53C;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.pc = 0x8012B5FC;
                return;
            }
            0x8012C53C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x78;
                p.r[31] = 0x8012C548;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801290CC;
                return;
            }
            0x8012C548 => {
                p.cycles += 6;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012C560;
                p.r[6] = 0u32 | 0xE;
                p.pc = 0x8012CBC4;
                return;
            }
            0x8012C560 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012C56C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8012CBF8;
                return;
            }
            0x8012C56C => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012C578;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C578 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012C584;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80119834;
                return;
            }
            0x8012C584 => {
                p.cycles += 2;
                p.r[31] = 0x8012C58C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BAFC;
                return;
            }
            0x8012C58C => {
                p.cycles += 2;
                p.r[31] = 0x8012C594;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BD94;
                return;
            }
            0x8012C594 => {
                p.cycles += 2;
                p.r[31] = 0x8012C59C;
                p.pc = 0x800D3850;
                return;
            }
            0x8012C59C => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C5A4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C61C } else { 0x8012C5B4 };
                if b_taken { return; }
            }
            0x8012C5B4 => {
                p.cycles += 21;
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF9C4);
                p.r[7] = 0u32 | 0x9F;
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[17].wrapping_add(0x0000001E), p.r[22] as u8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF9F8);
                p.r[8] = 0u32 | 0x78;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFA28);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C608;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.pc = 0x8012B5FC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c608(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012C608 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x12C;
                p.r[31] = 0x8012C614;
                p.r[5] = 0u32 | 0x258;
                p.pc = 0x801290CC;
                return;
            }
            0x8012C614 => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C61C => {
                p.cycles += 20;
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF91C);
                p.r[7] = 0u32 | 0x9F;
                p.r[2] = 0u32 | 0x50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFA54);
                p.r[8] = 0u32 | 0x78;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFA80);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C66C;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.pc = 0x8012B5FC;
                return;
            }
            0x8012C66C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x12C;
                p.r[31] = 0x8012C678;
                p.r[5] = 0u32 | 0x258;
                p.pc = 0x801290CC;
                return;
            }
            0x8012C678 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x8012C848;
                return;
            }
            0x8012C680 => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[20] = 0u32 | 0x1;
                p.r[31] = 0x8012C698;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.pc = 0x8012ACB8;
                return;
            }
            0x8012C698 => {
                p.cycles += 19;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x6;
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFF91C);
                p.r[7] = 0u32 | 0x9F;
                p.r[3] = 0u32 | 0x50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF930);
                p.r[8] = 0u32 | 0x78;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[31] = 0x8012C6E4;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.pc = 0x8012B5FC;
                return;
            }
            0x8012C6E4 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x12C;
                p.r[31] = 0x8012C6F0;
                p.r[5] = 0u32 | 0x258;
                p.pc = 0x801290CC;
                return;
            }
            0x8012C6F0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012C6FC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C6FC => {
                p.cycles += 2;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012C858;
                return;
            }
            0x8012C704 => {
                p.cycles += 2;
                p.r[31] = 0x8012C70C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BD94;
                return;
            }
            0x8012C70C => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[19];
                p.r[2] = if (p.r[18] as i32) < 3 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012C740 } else { 0x8012C714 };
            }
            0x8012C714 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012C72C } else { 0x8012C71C };
            }
            0x8012C71C => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[22];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C748 } else { 0x8012C724 };
            }
            0x8012C724 => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C72C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[18] == p.r[2];
                p.r[6] = p.r[23].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8012C768 } else { 0x8012C738 };
            }
            0x8012C738 => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C740 => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x8012C848;
                return;
            }
            0x8012C748 => {
                p.cycles += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000040)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[23] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[8].wrapping_add(0x00000001);
                p.w16(p.r[29].wrapping_add(0x00000040), p.r[7] as u16);
                p.r[7] = p.r[7] << 16;
                p.pc = 0x8012C784;
                return;
            }
            0x8012C768 => {
                p.cycles += 7;
                p.r[23] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000040)) as u32;
                p.r[5] = 0u32 | 0x1;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[8] << 16;
                p.pc = 0x8012C784;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c784(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012C784 => {
                p.cycles += 2;
                p.r[31] = 0x8012C78C;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x8012B0EC;
                return;
            }
            0x8012C78C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x78;
                p.r[31] = 0x8012C798;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801290CC;
                return;
            }
            0x8012C798 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8012C79C;
            }
            0x8012C79C => {
                p.cycles += 2;
                p.r[31] = 0x8012C7A4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C7A4 => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C7AC => {
                p.cycles += 2;
                p.r[31] = 0x8012C7B4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BD94;
                return;
            }
            0x8012C7B4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[18] == p.r[2];
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                p.pc = if b_taken { 0x8012C814 } else { 0x8012C7C0 };
            }
            0x8012C7C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012C7D8 } else { 0x8012C7C8 };
            }
            0x8012C7C8 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[19];
                p.pc = if b_taken { 0x8012C7EC } else { 0x8012C7D0 };
            }
            0x8012C7D0 => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C7D8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[18] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012C7F4 } else { 0x8012C7E4 };
            }
            0x8012C7E4 => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C7EC => {
                p.cycles += 2;
                p.r[20] = 0u32 | 0x1;
                p.pc = 0x8012C848;
            }
            0x8012C7F4 => {
                p.cycles += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[23] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[8].wrapping_add(0x00000001);
                p.w16(p.r[29].wrapping_add(0x00000038), p.r[7] as u16);
                p.r[7] = p.r[7] << 16;
                p.pc = 0x8012C834;
            }
            0x8012C814 => {
                p.cycles += 8;
                p.r[6] = p.r[23].wrapping_add(0x00000001);
                p.r[23] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[5] = 0u32 | 0x1;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[8] << 16;
                p.pc = 0x8012C834;
            }
            0x8012C834 => {
                p.cycles += 2;
                p.r[31] = 0x8012C83C;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x8012B2D4;
                return;
            }
            0x8012C83C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x78;
                p.r[31] = 0x8012C848;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801290CC;
                return;
            }
            0x8012C848 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x8012C854;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119834;
                return;
            }
            0x8012C854 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x8012C858;
            }
            0x8012C858 => {
                p.cycles += 2;
                p.r[31] = 0x8012C860;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80119834;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c860(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012C860 => {
                p.cycles += 2;
                p.pc = 0x8012C0AC;
                return;
            }
            0x8012C868 => {
                p.cycles += 2;
                p.r[31] = 0x8012C870;
                p.r[4] = 0u32 | 0x6;
                p.pc = 0x801142B0;
                return;
            }
            0x8012C870 => {
                p.cycles += 2;
                p.r[31] = 0x8012C878;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x801142B0;
                return;
            }
            0x8012C878 => {
                p.cycles += 2;
                p.r[31] = 0x8012C880;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801142B0;
                return;
            }
            0x8012C880 => {
                p.cycles += 9;
                p.w8(p.r[17].wrapping_add(0x0000001E), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001E)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000001D), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                p.w8(p.r[17].wrapping_add(0x0000001C), p.r[2] as u8);
                p.r[31] = 0x8012C8A4;
                p.pc = 0x80128F3C;
                return;
            }
            0x8012C8A4 => {
                p.cycles += 14;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012C8DC => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFE8C0);
                p.w32(p.r[29].wrapping_add(0x00001738), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00001734), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00001730), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000172C), p.r[17]);
                p.r[31] = 0x8012C8F8;
                p.w32(p.r[29].wrapping_add(0x00001728), p.r[16]);
                p.pc = 0x80138784;
                return;
            }
            0x8012C8F8 => {
                p.cycles += 10;
                p.r[18] = p.r[29].wrapping_add(0x00000018);
                p.r[17] = p.r[29].wrapping_add(0x000000E4);
                p.r[16] = 0u32 | 0x42;
                p.r[19] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFB00);
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF618);
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[2]);
                p.pc = 0x8012C920;
            }
            0x8012C920 => {
                p.cycles += 2;
                p.r[31] = 0x8012C928;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015E0D4;
                return;
            }
            0x8012C928 => {
                p.cycles += 3;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[19];
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x8012C920 } else { 0x8012C934 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012C934 => {
                p.cycles += 2;
                p.r[31] = 0x8012C93C;
                p.r[4] = p.r[18].wrapping_add(0x00000608);
                p.pc = 0x8015E0D4;
                return;
            }
            0x8012C93C => {
                p.cycles += 2;
                p.r[31] = 0x8012C944;
                p.r[4] = p.r[18].wrapping_add(0x0000061C);
                p.pc = 0x8015E0D4;
                return;
            }
            0x8012C944 => {
                p.cycles += 2;
                p.r[31] = 0x8012C94C;
                p.r[4] = p.r[18].wrapping_add(0x00000630);
                p.pc = 0x8015E0D4;
                return;
            }
            0x8012C94C => {
                p.cycles += 2;
                p.r[31] = 0x8012C954;
                p.r[4] = p.r[18].wrapping_add(0x00000644);
                p.pc = 0x8015E0D4;
                return;
            }
            0x8012C954 => {
                p.cycles += 2;
                p.r[31] = 0x8012C95C;
                p.r[4] = p.r[18].wrapping_add(0x00000658);
                p.pc = 0x8015E0D4;
                return;
            }
            0x8012C95C => {
                p.cycles += 2;
                p.r[31] = 0x8012C964;
                p.r[4] = p.r[18].wrapping_add(0x0000066C);
                p.pc = 0x8015E0D4;
                return;
            }
            0x8012C964 => {
                p.cycles += 2;
                p.r[31] = 0x8012C96C;
                p.r[4] = p.r[18].wrapping_add(0x00000680);
                p.pc = 0x8015E0D4;
                return;
            }
            0x8012C96C => {
                p.cycles += 5;
                p.r[16] = p.r[29].wrapping_add(0x000006B0);
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.w32(p.r[28].wrapping_add(0x000001F4), p.r[2]);
                p.r[31] = 0x8012C980;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8015E8B0;
                return;
            }
            0x8012C980 => {
                p.cycles += 4;
                p.r[18] = p.r[29].wrapping_add(0x000006C0);
                p.r[17] = 0u32 | 0x22;
                p.r[19] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x000001F8), p.r[16]);
                p.pc = 0x8012C990;
            }
            0x8012C990 => {
                p.cycles += 2;
                p.r[31] = 0x8012C998;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8015F0B4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012c998(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012C998 => {
                p.cycles += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] != p.r[19];
                p.r[18] = p.r[18].wrapping_add(0x00000078);
                p.pc = if b_taken { 0x8012C990 } else { 0x8012C9A4 };
                if b_taken { return; }
            }
            0x8012C9A4 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF1EC);
                p.r[3] = p.r[29].wrapping_add(0x000006C0);
                p.pc = 0x8012C9B4;
            }
            0x8012C9B4 => {
                p.cycles += 6;
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[3]);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000078);
                p.pc = if b_taken { 0x8012C9B4 } else { 0x8012C9CC };
                if p.cycles >= p.next_event { return; }
            }
            0x8012C9CC => {
                p.cycles += 2;
                p.r[31] = 0x8012C9D4;
                p.pc = 0x80128B74;
                return;
            }
            0x8012C9D4 => {
                p.cycles += 9;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = 0u32 | 0x5B;
                p.r[2] = 0u32 | 0x70;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E20), p.r[2]);
                p.r[2] = if (p.r[4] as i32) < 91 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0x5B;
                p.pc = if b_taken { 0x8012C9FC } else { 0x8012C9F8 };
            }
            0x8012C9F8 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8012C9FC;
            }
            0x8012C9FC => {
                p.cycles += 7;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CA1C } else { 0x8012CA18 };
            }
            0x8012CA18 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x5B;
                p.pc = 0x8012CA1C;
            }
            0x8012CA1C => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[3] = 0u32 | 0x68;
                p.r[2] = if (p.r[4] as i32) < 104 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0x68;
                p.pc = if b_taken { 0x8012CA38 } else { 0x8012CA34 };
            }
            0x8012CA34 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8012CA38;
            }
            0x8012CA38 => {
                p.cycles += 5;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012CA50 } else { 0x8012CA4C };
            }
            0x8012CA4C => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x68;
                p.pc = 0x8012CA50;
            }
            0x8012CA50 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8012CA6C;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x8012CA6C => {
                p.cycles += 2;
                p.r[31] = 0x8012CA74;
                p.pc = 0x80128C7C;
                return;
            }
            0x8012CA74 => {
                p.cycles += 4;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[31] = 0x8012CA84;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012A940;
                return;
            }
            0x8012CA84 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFAAC);
                p.r[31] = 0x8012CA94;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C64;
                return;
            }
            0x8012CA94 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0x80040000;
                p.r[5] = p.r[5] | 0x8270;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012CAAC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x8012CAAC => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012CAB8;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801291CC;
                return;
            }
            0x8012CAB8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012CB58 } else { 0x8012CAC0 };
                if b_taken { return; }
            }
            0x8012CAC0 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFAC0);
                p.r[31] = 0x8012CAD0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C64;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012cad0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012CAD0 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0x80040000;
                p.r[5] = p.r[5] | 0x8270;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012CAE8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x8012CAE8 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012CAF4;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801291CC;
                return;
            }
            0x8012CAF4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012CB58 } else { 0x8012CAFC };
            }
            0x8012CAFC => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFAD4);
                p.r[31] = 0x8012CB0C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C64;
                return;
            }
            0x8012CB0C => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0x80040000;
                p.r[5] = p.r[5] | 0x8270;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012CB24;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x8012CB24 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012CB30;
                p.r[5] = 0u32 | 0x78;
                p.pc = 0x801291CC;
                return;
            }
            0x8012CB30 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CB58 } else { 0x8012CB38 };
            }
            0x8012CB38 => {
                p.cycles += 8;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFB82C);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFAE8);
                p.r[6] = 0u32 | 0x95;
                p.r[31] = 0x8012CB58;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x8012B898;
                return;
            }
            0x8012CB58 => {
                p.cycles += 2;
                p.r[31] = 0x8012CB60;
                p.pc = 0x80136F0C;
                return;
            }
            0x8012CB60 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x1;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00001738));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00001734));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00001730));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000172C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00001728));
                p.r[29] = p.r[29].wrapping_add(0x00001740);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CB84 => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000001D)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CB90 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CB9C => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000014)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CBAC => {
                p.cycles += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = j_tgt;
                return;
            }
            0x8012CBC4 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.w8(p.r[4].wrapping_add(0x0000000A), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CBD4 => {
                p.cycles += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = j_tgt;
                return;
            }
            0x8012CBEC => {
                p.cycles += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000005)) as u32;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CBF8 => {
                p.cycles += 3;
                p.w8(p.r[4].wrapping_add(0x00000005), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CC04 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012CC10 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[2] = 0u32 | 0xC;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[19] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8012CC44 } else { 0x8012CC34 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012cc34(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012CC34 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000330)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CCE8 } else { 0x8012CC44 };
            }
            0x8012CC44 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD;
                let b_taken = p.r[19] != p.r[2];
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CC68 } else { 0x8012CC50 };
            }
            0x8012CC50 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[28].wrapping_add(0x00000331)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012CC68 } else { 0x8012CC60 };
            }
            0x8012CC60 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012CCE8;
            }
            0x8012CC68 => {
                p.cycles += 2;
                p.r[18] = 0x80160000;
                p.r[18] = p.r[18].wrapping_add(0x0000475C);
                p.pc = 0x8012CC70;
            }
            0x8012CC70 => {
                p.cycles += 2;
                p.r[31] = 0x8012CC78;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            0x8012CC78 => {
                p.cycles += 4;
                p.r[16] = p.r[17] & 0xFF;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CCA8 } else { 0x8012CC88 };
            }
            0x8012CC88 => {
                p.cycles += 2;
                p.r[31] = 0x8012CC90;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013788C;
                return;
            }
            0x8012CC90 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[19];
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8012CC60 } else { 0x8012CCA0 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012CCA0 => {
                p.cycles += 2;
                p.pc = 0x8012CC70;
                if p.cycles >= p.next_event { return; }
            }
            0x8012CCA8 => {
                p.cycles += 1;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012CCAC;
            }
            0x8012CCAC => {
                p.cycles += 2;
                p.r[31] = 0x8012CCB4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8013790C;
                return;
            }
            0x8012CCB4 => {
                p.cycles += 4;
                p.r[16] = p.r[17] & 0xFF;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CCE4 } else { 0x8012CCC4 };
            }
            0x8012CCC4 => {
                p.cycles += 2;
                p.r[31] = 0x8012CCCC;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013783C;
                return;
            }
            0x8012CCCC => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[19];
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8012CC60 } else { 0x8012CCDC };
                if p.cycles >= p.next_event { return; }
            }
            0x8012CCDC => {
                p.cycles += 2;
                p.pc = 0x8012CCAC;
                if p.cycles >= p.next_event { return; }
            }
            0x8012CCE4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8012CCE8;
            }
            0x8012CCE8 => {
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
            0x8012CD08 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x8012CD30;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x801377F0;
                return;
            }
            0x8012CD30 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012CD50 } else { 0x8012CD3C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

