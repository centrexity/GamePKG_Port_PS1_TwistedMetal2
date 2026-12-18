// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800FFA9C {
        if v_pc >= 0x800FEA68 && v_pc <= 0x800FEC4C { f_800fea68(p); return; }
        if v_pc >= 0x800FEC8C && v_pc <= 0x800FEE58 { f_800fec8c(p); return; }
        if v_pc >= 0x800FEE98 && v_pc <= 0x800FF090 { f_800fee98(p); return; }
        if v_pc >= 0x800FF150 && v_pc <= 0x800FF370 { f_800ff150(p); return; }
        if v_pc >= 0x800FF3B8 && v_pc <= 0x800FF674 { f_800ff3b8(p); return; }
        if v_pc >= 0x800FF67C && v_pc <= 0x800FF730 { f_800ff67c(p); return; }
        if v_pc >= 0x800FF738 && v_pc <= 0x800FF878 { f_800ff738(p); return; }
        if v_pc >= 0x800FF904 && v_pc <= 0x800FFA68 { f_800ff904(p); return; }
    } else {
        if v_pc >= 0x800FFA9C && v_pc <= 0x800FFC9C { f_800ffa9c(p); return; }
        if v_pc >= 0x800FFD24 && v_pc <= 0x800FFFD4 { f_800ffd24(p); return; }
        if v_pc >= 0x800FFFE4 && v_pc <= 0x80100288 { f_800fffe4(p); return; }
        if v_pc >= 0x80100294 && v_pc <= 0x80100528 { f_80100294(p); return; }
        if v_pc >= 0x80100554 && v_pc <= 0x801007CC { f_80100554(p); return; }
        if v_pc >= 0x801007EC && v_pc <= 0x80100A80 { f_801007ec(p); return; }
        if v_pc >= 0x80100ABC && v_pc <= 0x80100D64 { f_80100abc(p); return; }
        if v_pc >= 0x80100D6C && v_pc <= 0x8010100C { f_80100d6c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800fea68(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FEA68 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0xB;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7D;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6E;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFBA);
                p.r[5] = 0u32 | 0x5;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x11;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x35;
                p.r[3] = 0u32 | 0x41;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFD7);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF3);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x12;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFEF);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x23;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[5] as u16);
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.pc = 0x800FEB28;
            }
            0x800FEB28 => {
                p.cycles += 25;
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x280;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA;
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.r[3] = 0u32 | 0x12C;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x708;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FEB8C => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x5;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x79;
                p.r[3] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x11;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x49;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x41;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x29;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFCA);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFEB);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0x13;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF8);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2C;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E0;
                p.pc = 0x800FEC4C;
            }
            0x800FEC4C => {
                p.cycles += 16;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[3] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fec8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FEC8C => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x5;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6F;
                p.r[3] = 0u32 | 0x55;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.r[6] = 0u32 | 0x3C;
                p.r[5] = 0u32 | 0x8;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x12;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x34;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3B;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFB5);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE5);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0u32 | 0x258;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6E;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x230;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x800FED4C;
            }
            0x800FED4C => {
                p.cycles += 19;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA;
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B0;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0u32 | 0x46;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FED98 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0xA;
                p.r[3] = 0u32 | 0x2;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x83;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6E;
                p.r[5] = 0u32 | 0xF;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x11;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.r[3] = 0u32 | 0x34;
                p.r[6] = 0u32 | 0x46;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x30;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC2);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE8);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF2);
                p.r[3] = 0u32 | 0x1E;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x230;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800FEE58;
            }
            0x800FEE58 => {
                p.cycles += 16;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x384;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.r[2] = 0u32 | 0x12C;
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[6] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fee98(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FEE98 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x77;
                p.r[6] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.r[3] = 0u32 | 0x19;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x13;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x34;
                p.r[5] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC0);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE8);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0x9;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF2);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1F;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1C;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[3] = 0u32 | 0x258;
                p.r[2] = 0u32 | 0x1E;
                p.pc = 0x800FEF58;
            }
            0x800FEF58 => {
                p.cycles += 16;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[3] as u16);
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.r[2] = 0u32 | 0x46;
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FEF98 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x9;
                p.r[3] = 0u32 | 0x2;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x8D;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8C;
                p.r[6] = 0u32 | 0x14;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.r[3] = 0u32 | 0xC;
                p.r[5] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x48;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x46;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x38;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFBA);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF7);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x25;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xE;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x280;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.pc = 0x800FF058;
            }
            0x800FF058 => {
                p.cycles += 14;
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[6] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FF090 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x67;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x37;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[4].wrapping_add(0x00000044), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x74;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x38;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFC8);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE7);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2E;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFF2);
                p.w16(p.r[4].wrapping_add(0x000000DC), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x42;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6E;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0u32 | 0x41;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x800FF150;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff150(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FF150 => {
                p.cycles += 19;
                p.r[2] = 0u32 | 0x1E0;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0u32 | 0x23;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FF19C => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x4;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5C;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x50;
                p.r[3] = 0u32 | 0x2;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.w16(p.r[4].wrapping_add(0x0000006E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x37;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4A;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3D;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFB1);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE9);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x35;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1D;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3E;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x78;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x23;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xB4;
                p.pc = 0x800FF25C;
            }
            0x800FF25C => {
                p.cycles += 21;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B8;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w8(p.r[4].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FF2B0 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x71;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x23;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1B;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x20;
                p.r[5] = 0u32 | 0x32;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x69;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF97);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFE4);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x42;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0x8;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4;
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), p.r[2] as u16);
                p.r[2] = 0u32 | 0x24;
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x230;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[3] as u16);
                p.pc = 0x800FF370;
            }
            0x800FF370 => {
                p.cycles += 18;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2D;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[5] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff3b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FF3B8 => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7F;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x96;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6;
                p.r[3] = 0u32 | 0x1B;
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x42;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6C;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7E;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF82);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFEE);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x69;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[4].wrapping_add(0x000000DC), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD2;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                p.r[3] = 0u32 | 0x258;
                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x10;
                p.pc = 0x800FF478;
            }
            0x800FF478 => {
                p.cycles += 17;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA;
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FF4BC => {
                p.cycles += 48;
                p.r[2] = 0u32 | 0x6;
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w16(p.r[4].wrapping_add(0x0000005C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7F;
                p.r[3] = 0u32 | 0x4B;
                p.w16(p.r[4].wrapping_add(0x00000052), p.r[2] as u16);
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[4].wrapping_add(0x00000056), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000005E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7;
                p.w16(p.r[4].wrapping_add(0x0000006A), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000006C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x74;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = 0u32 | 0x38;
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6A;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0xAD;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0xD8;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFEF3);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFA9);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x5A;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.r[2] = 0u32 | 0xC8;
                p.w16(p.r[4].wrapping_add(0x000000DC), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x12C;
                p.r[3] = 0u32 | 0x64;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[3] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000048)) as u32;
                                p.w16(p.r[4].wrapping_add(0x0000003E), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[4].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x370;
                p.pc = 0x800FF57C;
            }
            0x800FF57C => {
                p.cycles += 16;
                p.w16(p.r[4].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x18;
                p.w16(p.r[4].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000007C), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000082), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000008E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000086), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000088), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000008A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000090), 0u32 as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FF5BC => {
                p.cycles += 31;
                p.r[3] = 0u32 | 0x32;
                p.r[2] = 0u32 | 0x1E;
                p.w16(p.r[4].wrapping_add(0x00000042), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000044), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.r[2] = 0u32 | 0x73;
                p.w16(p.r[4].wrapping_add(0x00000048), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x0000004C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.w16(p.r[4].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFD8);
                p.w16(p.r[4].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFEC);
                p.w16(p.r[4].wrapping_add(0x000000D8), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.w16(p.r[4].wrapping_add(0x000000DA), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x000000DC), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E0), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E2), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x000000E4), p.r[2] as u16);
                p.r[2] = 0u32 | 0x6E;
                p.w16(p.r[4].wrapping_add(0x0000003A), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000007A), p.r[3] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000003A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[4].wrapping_add(0x000000A4), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FF638 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x80;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 129 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FF754 } else { 0x800FF644 };
                if b_taken { return; }
            }
            0x800FF644 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x40;
                p.pc = if b_taken { 0x800FF6B4 } else { 0x800FF64C };
                if b_taken { return; }
            }
            0x800FF64C => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[3];
                p.r[2] = if (p.r[5] as i32) < 65 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FF738 } else { 0x800FF654 };
                if b_taken { return; }
            }
            0x800FF654 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800FF690 } else { 0x800FF65C };
                if b_taken { return; }
            }
            0x800FF65C => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 33 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FF730 } else { 0x800FF664 };
                if b_taken { return; }
            }
            0x800FF664 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x800FF67C } else { 0x800FF66C };
                if b_taken { return; }
            }
            0x800FF66C => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0x30;
                p.pc = if b_taken { 0x800FF724 } else { 0x800FF674 };
                if b_taken { return; }
            }
            0x800FF674 => {
                p.cycles += 2;
                p.pc = 0x800FF758;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff67c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FF67C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x30;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x800FF738 } else { 0x800FF688 };
                if b_taken { return; }
            }
            0x800FF688 => {
                p.cycles += 2;
                p.pc = 0x800FF758;
                return;
            }
            0x800FF690 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 97 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FF754 } else { 0x800FF69C };
                if b_taken { return; }
            }
            0x800FF69C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x50;
                p.pc = if b_taken { 0x800FF754 } else { 0x800FF6A4 };
                if b_taken { return; }
            }
            0x800FF6A4 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0x28;
                p.pc = if b_taken { 0x800FF758 } else { 0x800FF6AC };
                if b_taken { return; }
            }
            0x800FF6AC => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x30;
                p.pc = 0x800FF758;
                return;
            }
            0x800FF6B4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 193 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FF744 } else { 0x800FF6C0 };
                if b_taken { return; }
            }
            0x800FF6C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x800FF6FC } else { 0x800FF6C8 };
            }
            0x800FF6C8 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 161 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FF754 } else { 0x800FF6D0 };
                if b_taken { return; }
            }
            0x800FF6D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x90;
                p.pc = if b_taken { 0x800FF6E8 } else { 0x800FF6D8 };
            }
            0x800FF6D8 => {
                p.cycles += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0x38;
                p.pc = if b_taken { 0x800FF758 } else { 0x800FF6E0 };
                if b_taken { return; }
            }
            0x800FF6E0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x30;
                p.pc = 0x800FF758;
                return;
            }
            0x800FF6E8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x800FF758 } else { 0x800FF6F4 };
                if b_taken { return; }
            }
            0x800FF6F4 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x30;
                p.pc = 0x800FF758;
                return;
            }
            0x800FF6FC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 225 { 1 } else { 0 };
                p.pc = if b_taken { 0x800FF74C } else { 0x800FF708 };
                if b_taken { return; }
            }
            0x800FF708 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x30;
                p.pc = if b_taken { 0x800FF758 } else { 0x800FF710 };
                if b_taken { return; }
            }
            0x800FF710 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x800FF758 } else { 0x800FF71C };
                if b_taken { return; }
            }
            0x800FF71C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x30;
                p.pc = 0x800FF758;
                return;
            }
            0x800FF724 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[3]);
                p.pc = 0x800FF75C;
                return;
            }
            0x800FF730 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x800FF758;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff738(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FF738 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[5]);
                p.pc = 0x800FF75C;
            }
            0x800FF744 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x38;
                p.pc = 0x800FF758;
            }
            0x800FF74C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x58;
                p.pc = 0x800FF758;
            }
            0x800FF754 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x30;
                p.pc = 0x800FF758;
            }
            0x800FF758 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x800FF75C;
            }
            0x800FF75C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FF764 => {
                p.cycles += 28;
                p.r[2] = 0u32 | 0x28;
                p.w32(p.r[4].wrapping_add(0x00000080), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000084), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFEE8);
                p.w32(p.r[4].wrapping_add(0x00000088), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000044), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = 0u32 | 0x70;
                p.w32(p.r[4].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFE20);
                p.w32(p.r[4].wrapping_add(0x00000050), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = 0u32 | 0xA8;
                p.w32(p.r[4].wrapping_add(0x00000058), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFB50);
                p.w32(p.r[4].wrapping_add(0x0000005C), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000060), p.r[2]);
                p.r[2] = 0u32 | 0x320;
                p.w32(p.r[4].wrapping_add(0x00000064), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF50);
                p.w32(p.r[4].wrapping_add(0x00000068), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000006C), p.r[2]);
                p.r[2] = 0u32 | 0x50;
                p.w32(p.r[4].wrapping_add(0x00000070), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFF40);
                p.pc = if b_taken { 0x800FF7E8 } else { 0x800FF7D4 };
            }
            0x800FF7D4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFF10);
                p.pc = if b_taken { 0x800FF7F8 } else { 0x800FF7E4 };
            }
            0x800FF7E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFF40);
                p.pc = 0x800FF7E8;
            }
            0x800FF7E8 => {
                p.cycles += 4;
                p.w32(p.r[4].wrapping_add(0x0000006C), p.r[2]);
                p.r[2] = 0u32 | 0xA0;
                p.w32(p.r[4].wrapping_add(0x00000070), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF10);
                p.pc = 0x800FF7F8;
            }
            0x800FF7F8 => {
                p.cycles += 8;
                p.w32(p.r[4].wrapping_add(0x00000074), 0u32);
                p.w32(p.r[4].wrapping_add(0x00000078), p.r[2]);
                p.r[2] = 0u32 | 0x50;
                p.w32(p.r[4].wrapping_add(0x0000007C), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFF20);
                p.pc = if b_taken { 0x800FF838 } else { 0x800FF818 };
            }
            0x800FF818 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFF20);
                p.pc = if b_taken { 0x800FF838 } else { 0x800FF828 };
            }
            0x800FF828 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFF20);
                p.pc = if b_taken { 0x800FF844 } else { 0x800FF838 };
            }
            0x800FF838 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000078), p.r[2]);
                p.r[2] = 0u32 | 0x48;
                p.pc = 0x800FF86C;
            }
            0x800FF844 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFE70);
                p.pc = if b_taken { 0x800FF864 } else { 0x800FF854 };
            }
            0x800FF854 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32.wrapping_add(0xFFFFFE70);
                p.pc = if b_taken { 0x800FF870 } else { 0x800FF864 };
            }
            0x800FF864 => {
                p.cycles += 2;
                p.w32(p.r[4].wrapping_add(0x00000078), p.r[2]);
                p.r[2] = 0u32 | 0x78;
                p.pc = 0x800FF86C;
            }
            0x800FF86C => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x0000007C), p.r[2]);
                p.pc = 0x800FF870;
            }
            0x800FF870 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FF878 => {
                p.cycles += 35;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.w32(p.r[16].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_mult(p.r[4], p.r[2]);
                p.r[4] = p.lo;
                p.r[5] = 0x51EB0000;
                p.r[5] = p.r[5] | 0x851F;
                p.op_mult(p.r[4], p.r[5]);
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000000B4), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005C)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.w32(p.r[16].wrapping_add(0x000000CC), p.r[3]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FF91C } else { 0x800FF904 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ff904(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FF904 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000B4));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[16].wrapping_add(0x000000B4), p.r[2]);
                p.pc = 0x800FF91C;
            }
            0x800FF91C => {
                p.cycles += 26;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000060), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000006C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000062), p.r[3] as u16);
                p.r[31] = 0x800FF984;
                p.pc = 0x8015532C;
                return;
            }
            0x800FF984 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0u32 | 0x3C;
                p.pc = if b_taken { 0x800FFB14 } else { 0x800FF994 };
                if b_taken { return; }
            }
            0x800FF994 => {
                p.cycles += 2;
                let b_taken = p.r[4] == p.r[2];
                p.pc = if b_taken { 0x800FFB14 } else { 0x800FF99C };
                if b_taken { return; }
            }
            0x800FF99C => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800FF9C0 } else { 0x800FF9BC };
            }
            0x800FF9BC => {
                p.cycles += 1;
                p.on_break(0x800FF9BC);
                return;
            }
            0x800FF9C0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FF9D8 } else { 0x800FF9CC };
            }
            0x800FF9CC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FF9D8 } else { 0x800FF9D4 };
            }
            0x800FF9D4 => {
                p.cycles += 1;
                p.on_break(0x800FF9D4);
                return;
            }
            0x800FF9D8 => {
                p.cycles += 11;
                p.r[2] = p.lo;
                                p.w32(p.r[16].wrapping_add(0x000000B0), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B4));
                                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800FFA08 } else { 0x800FFA04 };
            }
            0x800FFA04 => {
                p.cycles += 1;
                p.on_break(0x800FFA04);
                return;
            }
            0x800FFA08 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FFA20 } else { 0x800FFA14 };
            }
            0x800FFA14 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FFA20 } else { 0x800FFA1C };
            }
            0x800FFA1C => {
                p.cycles += 1;
                p.on_break(0x800FFA1C);
                return;
            }
            0x800FFA20 => {
                p.cycles += 11;
                p.r[2] = p.lo;
                                p.w32(p.r[16].wrapping_add(0x000000B4), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000CC));
                                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800FFA50 } else { 0x800FFA4C };
            }
            0x800FFA4C => {
                p.cycles += 1;
                p.on_break(0x800FFA4C);
                return;
            }
            0x800FFA50 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FFA68 } else { 0x800FFA5C };
            }
            0x800FFA5C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FFA68 } else { 0x800FFA64 };
            }
            0x800FFA64 => {
                p.cycles += 1;
                p.on_break(0x800FFA64);
                return;
            }
            0x800FFA68 => {
                p.cycles += 13;
                p.r[2] = p.lo;
                                p.w32(p.r[16].wrapping_add(0x000000CC), p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000060)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800FFAA0 } else { 0x800FFA9C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ffa9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FFA9C => {
                p.cycles += 1;
                p.on_break(0x800FFA9C);
                return;
            }
            0x800FFAA0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FFAB8 } else { 0x800FFAAC };
            }
            0x800FFAAC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FFAB8 } else { 0x800FFAB4 };
            }
            0x800FFAB4 => {
                p.cycles += 1;
                p.on_break(0x800FFAB4);
                return;
            }
            0x800FFAB8 => {
                p.cycles += 13;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000060), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800FFAF0 } else { 0x800FFAEC };
            }
            0x800FFAEC => {
                p.cycles += 1;
                p.on_break(0x800FFAEC);
                return;
            }
            0x800FFAF0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800FFB08 } else { 0x800FFAFC };
            }
            0x800FFAFC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800FFB08 } else { 0x800FFB04 };
            }
            0x800FFB04 => {
                p.cycles += 1;
                p.on_break(0x800FFB04);
                return;
            }
            0x800FFB08 => {
                p.cycles += 3;
                p.r[2] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000062), p.r[2] as u16);
                p.pc = 0x800FFB14;
            }
            0x800FFB14 => {
                p.cycles += 46;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B4));
                                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.w32(p.r[16].wrapping_add(0x000000BC), p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000070), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[16].wrapping_add(0x00000072), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000006A)) as u32;
                p.r[17] = 0x51EB0000;
                p.r[17] = p.r[17] | 0x851F;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000074), p.r[3] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000060)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000068)) as u32;
                                p.op_mult(p.r[3], p.r[2]);
                p.r[6] = p.lo;
                p.w16(p.r[16].wrapping_add(0x00000064), p.r[6] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800FFBEC } else { 0x800FFBCC };
            }
            0x800FFBCC => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.w16(p.r[16].wrapping_add(0x00000064), p.r[2] as u16);
                p.pc = 0x800FFBEC;
            }
            0x800FFBEC => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000066), p.r[3] as u16);
                p.r[31] = 0x800FFC14;
                p.pc = 0x8015531C;
                return;
            }
            0x800FFC14 => {
                p.cycles += 34;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000052)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000B8), p.r[3]);
                p.r[31] = 0x800FFC9C;
                p.pc = 0x8015531C;
                return;
            }
            0x800FFC9C => {
                p.cycles += 34;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000054)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000C8), p.r[3]);
                p.r[31] = 0x800FFD24;
                p.pc = 0x8015531C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ffd24(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FFD24 => {
                p.cycles += 34;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000056)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000C0), p.r[3]);
                p.r[31] = 0x800FFDAC;
                p.pc = 0x8015531C;
                return;
            }
            0x800FFDAC => {
                p.cycles += 34;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000058)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000C4), p.r[3]);
                p.r[31] = 0x800FFE34;
                p.pc = 0x8015531C;
                return;
            }
            0x800FFE34 => {
                p.cycles += 38;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000005A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                                                p.op_mult(p.r[4], p.r[17]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[17]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000D0), p.r[3]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FFECC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w16(p.r[4].wrapping_add(0x00000076), p.r[5] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000076)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000078), p.r[2] as u16);
                p.r[31] = 0x800FFEEC;
                p.pc = 0x800FF878;
                return;
            }
            0x800FFEEC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800FFEFC => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[5]);
                p.w8(p.r[17].wrapping_add(0x000004FC), 0u32 as u8);
                p.r[31] = 0x800FFF20;
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.pc = 0x80100034;
                return;
            }
            0x800FFF20 => {
                p.cycles += 3;
                p.r[16] = p.r[16] & 0xFF;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800FFF40 } else { 0x800FFF2C };
            }
            0x800FFF2C => {
                p.cycles += 3;
                p.r[5] = p.r[17].wrapping_add(0x00000808);
                p.r[31] = 0x800FFF38;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FDCAC;
                return;
            }
            0x800FFF38 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x32;
                p.pc = 0x800FFF64;
            }
            0x800FFF40 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x2;
                p.w16(p.r[17].wrapping_add(0x00000816), p.r[2] as u16);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x32;
                p.pc = if b_taken { 0x800FFF64 } else { 0x800FFF58 };
            }
            0x800FFF58 => {
                p.cycles += 2;
                p.r[31] = 0x800FFF60;
                p.r[4] = p.r[17].wrapping_add(0x00000808);
                p.pc = 0x8010EEA8;
                return;
            }
            0x800FFF60 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x32;
                p.pc = 0x800FFF64;
            }
            0x800FFF64 => {
                p.cycles += 4;
                p.w16(p.r[17].wrapping_add(0x00000830), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000082E), p.r[2] as u16);
                p.r[31] = 0x800FFF74;
                p.pc = 0x80138888;
                return;
            }
            0x800FFF74 => {
                p.cycles += 22;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000034);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[31] = 0x800FFFCC;
                p.pc = 0x801002E8;
                return;
            }
            0x800FFFCC => {
                p.cycles += 2;
                p.r[31] = 0x800FFFD4;
                p.r[4] = p.r[17].wrapping_add(0x00000448);
                p.pc = 0x80100318;
                return;
            }
            0x800FFFD4 => {
                p.cycles += 4;
                p.r[4] = 0x801B0000;
                p.r[4] = (p.r8(p.r[4].wrapping_add(0x00002B55)) as i8 as i32) as u32;
                p.r[31] = 0x800FFFE4;
                p.pc = 0x800F636C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800fffe4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800FFFE4 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[17].wrapping_add(0x000005D0), p.r[2]);
                p.r[31] = 0x800FFFF4;
                p.pc = 0x800F6518;
                return;
            }
            0x800FFFF4 => {
                p.cycles += 2;
                p.r[31] = 0x800FFFFC;
                p.r[4] = p.r[17].wrapping_add(0x00000044);
                p.pc = 0x800EC938;
                return;
            }
            0x800FFFFC => {
                p.cycles += 6;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80100014;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x800E4D8C;
                return;
            }
            0x80100014 => {
                p.cycles += 8;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80100034 => {
                p.cycles += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x0000073C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000740), 0u32);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000053E)) as u32;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00002900);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x00000744), p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000724), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000728), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000748), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000074C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000750), 0u32);
                p.w16(p.r[16].wrapping_add(0x0000072C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000072E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000730), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000754), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000758), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000075C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000760), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000764), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000768), 0u32);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000076C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002902)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000076E), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002904)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000770), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002906)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000772), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002908)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000774), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.pc = 0x801000F4;
            }
            0x801000F4 => {
                p.cycles += 77;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290A)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000776), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290C)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000778), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000077A), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002910)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000077C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002914));
                                p.w32(p.r[16].wrapping_add(0x00000780), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002918));
                                p.w32(p.r[16].wrapping_add(0x00000784), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000291C));
                                p.w32(p.r[16].wrapping_add(0x00000788), p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007AC), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002902)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007AE), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002904)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007B0), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002906)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007B2), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002908)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007B4), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290A)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007B6), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290C)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007B8), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007BA), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00002910)) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007BC), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002914));
                                p.w32(p.r[16].wrapping_add(0x000007C0), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002918));
                                p.w32(p.r[16].wrapping_add(0x000007C4), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000291C));
                p.r[4] = p.r[16].wrapping_add(0x0000006C);
                p.w32(p.r[16].wrapping_add(0x000007C8), p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000448), 0u32 as u8);
                p.r[31] = 0x80100228;
                p.pc = 0x800FDC20;
                return;
            }
            0x80100228 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80100234;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800DF84C;
                return;
            }
            0x80100234 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000D8);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x0000059C), p.r[2]);
                p.r[31] = 0x80100248;
                p.r[17] = p.r[16].wrapping_add(0x000004FC);
                p.pc = 0x800E4D54;
                return;
            }
            0x80100248 => {
                p.cycles += 2;
                p.r[31] = 0x80100250;
                p.pc = 0x8011D94C;
                return;
            }
            0x80100250 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8010025C;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800FFECC;
                return;
            }
            0x8010025C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x80100268;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800FE15C;
                return;
            }
            0x80100268 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000054E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8010027C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800FE478;
                return;
            }
            0x8010027C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80100288;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FDFC4;
                return;
            }
            0x80100288 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x80100294;
                p.r[4] = p.r[16].wrapping_add(0x000005E4);
                p.pc = 0x800FF638;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100294(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80100294 => {
                p.cycles += 21;
                p.r[2] = 0u32 | 0x140;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = 0u32 | 0xA0;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = 0u32 | 0x258;
                p.w16(p.r[16].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3E8;
                p.w16(p.r[16].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x7D0;
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000536)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x000005A0), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801002E8 => {
                p.cycles += 12;
                p.w8(p.r[4].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000009), 0u32 as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80100318 => {
                p.cycles += 32;
                p.w16(p.r[4].wrapping_add(0x0000001A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000001C), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000001E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000024), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000002A), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000000), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000009), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000B), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000C), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000018), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000002E), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000010), 0u32 as u8);
                p.w32(p.r[4].wrapping_add(0x00000050), 0u32);
                p.w8(p.r[4].wrapping_add(0x00000012), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000015), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000014), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000016), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000017), 0u32 as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80100398 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r32(p.r[28].wrapping_add(0x000000F8));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801003D0;
                p.r[17] = p.r[17].wrapping_sub(p.r[2]);
                p.pc = 0x8013F260;
                return;
            }
            0x801003D0 => {
                p.cycles += 9;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[16] = p.r[17] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000420), p.r[2] as u16);
                p.r[31] = 0x801003F4;
                p.pc = 0x8013F33C;
                return;
            }
            0x801003F4 => {
                p.cycles += 33;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000422), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000042C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00000430), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000424), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000428), p.r[19] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x0000042A), p.r[19] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000426), p.r[2] as u16);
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
            0x80100478 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000000F8));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80100488 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x80;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEE78);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801004B4;
                p.pc = 0x8014DA30;
                return;
            }
            0x801004B4 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100528 } else { 0x801004D4 };
            }
            0x801004D4 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801004D4 } else { 0x80100520 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100520 => {
                p.cycles += 2;
                p.pc = 0x80100554;
                return;
            }
            0x80100528 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100528 } else { 0x80100554 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100554(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80100554 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80100590 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x38;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEE88);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801005BC;
                p.pc = 0x8014DA30;
                return;
            }
            0x801005BC => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100630 } else { 0x801005DC };
            }
            0x801005DC => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801005DC } else { 0x80100628 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100628 => {
                p.cycles += 2;
                p.pc = 0x8010065C;
            }
            0x80100630 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100630 } else { 0x8010065C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010065C => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80100698 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x8D;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEE9C);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801006C4;
                p.pc = 0x8014DA30;
                return;
            }
            0x801006C4 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100738 } else { 0x801006E4 };
            }
            0x801006E4 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801006E4 } else { 0x80100730 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100730 => {
                p.cycles += 2;
                p.pc = 0x80100764;
            }
            0x80100738 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100738 } else { 0x80100764 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100764 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801007A0 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0xCE;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEEAC);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801007CC;
                p.pc = 0x8014DA30;
                return;
            }
            0x801007CC => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100840 } else { 0x801007EC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801007ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801007EC => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801007EC } else { 0x80100838 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100838 => {
                p.cycles += 2;
                p.pc = 0x8010086C;
            }
            0x80100840 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100840 } else { 0x8010086C };
                if p.cycles >= p.next_event { return; }
            }
            0x8010086C => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801008A8 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x43;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEEC0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801008D4;
                p.pc = 0x8014DA30;
                return;
            }
            0x801008D4 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100948 } else { 0x801008F4 };
            }
            0x801008F4 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x801008F4 } else { 0x80100940 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100940 => {
                p.cycles += 2;
                p.pc = 0x80100974;
            }
            0x80100948 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100948 } else { 0x80100974 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100974 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x801009B0 => {
                p.cycles += 12;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0xC8;
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.r[2] = 0u32 | 0x2;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEED4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000FC), p.r[2]);
                p.r[31] = 0x801009E0;
                p.pc = 0x8014DA30;
                return;
            }
            0x801009E0 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100A54 } else { 0x80100A00 };
            }
            0x80100A00 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100A00 } else { 0x80100A4C };
                if p.cycles >= p.next_event { return; }
            }
            0x80100A4C => {
                p.cycles += 2;
                p.pc = 0x80100A80;
            }
            0x80100A54 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100A54 } else { 0x80100A80 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100A80 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100abc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80100ABC => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x1A;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEEE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100AE8;
                p.pc = 0x8014DA30;
                return;
            }
            0x80100AE8 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100B5C } else { 0x80100B08 };
            }
            0x80100B08 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100B08 } else { 0x80100B54 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100B54 => {
                p.cycles += 2;
                p.pc = 0x80100B88;
            }
            0x80100B5C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100B5C } else { 0x80100B88 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100B88 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80100BC4 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x8;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEEFC);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100BF0;
                p.pc = 0x8014DA30;
                return;
            }
            0x80100BF0 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100C64 } else { 0x80100C10 };
            }
            0x80100C10 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100C10 } else { 0x80100C5C };
                if p.cycles >= p.next_event { return; }
            }
            0x80100C5C => {
                p.cycles += 2;
                p.pc = 0x80100C90;
            }
            0x80100C64 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100C64 } else { 0x80100C90 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100C90 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80100CCC => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x32;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEF0C);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100CF8;
                p.pc = 0x8014DA30;
                return;
            }
            0x80100CF8 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100D6C } else { 0x80100D18 };
                if b_taken { return; }
            }
            0x80100D18 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100D18 } else { 0x80100D64 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100D64 => {
                p.cycles += 2;
                p.pc = 0x80100D98;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100d6c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80100D6C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100D6C } else { 0x80100D98 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100D98 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80100DD4 => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x2E;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEF20);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100E00;
                p.pc = 0x8014DA30;
                return;
            }
            0x80100E00 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100E74 } else { 0x80100E20 };
            }
            0x80100E20 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100E20 } else { 0x80100E6C };
                if p.cycles >= p.next_event { return; }
            }
            0x80100E6C => {
                p.cycles += 2;
                p.pc = 0x80100EA0;
            }
            0x80100E74 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100E74 } else { 0x80100EA0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100EA0 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80100EDC => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0xA;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEF30);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100F08;
                p.pc = 0x8014DA30;
                return;
            }
            0x80100F08 => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0x00000418);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                p.pc = if b_taken { 0x80100F7C } else { 0x80100F28 };
            }
            0x80100F28 => {
                p.cycles += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100F28 } else { 0x80100F74 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100F74 => {
                p.cycles += 2;
                p.pc = 0x80100FA8;
            }
            0x80100F7C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80100F7C } else { 0x80100FA8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80100FA8 => {
                p.cycles += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80100FE4 => {
                p.cycles += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x13;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFEF44);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x8010100C;
                p.pc = 0x8014DA30;
                return;
            }
            0x8010100C => {
                p.cycles += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000D58));
                p.r[7] = 0x801B0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFF9848);
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.pc = if b_taken { 0x80101080 } else { 0x8010102C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

