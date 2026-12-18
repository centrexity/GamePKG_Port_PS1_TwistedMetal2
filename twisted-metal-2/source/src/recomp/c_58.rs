// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8012AC18 {
        if v_pc >= 0x80129ACC && v_pc <= 0x80129C60 { f_80129acc(p); return; }
        if v_pc >= 0x80129C7C && v_pc <= 0x80129EF8 { f_80129c7c(p); return; }
        if v_pc >= 0x80129F04 && v_pc <= 0x8012A19C { f_80129f04(p); return; }
        if v_pc >= 0x8012A1A4 && v_pc <= 0x8012A3E4 { f_8012a1a4(p); return; }
        if v_pc >= 0x8012A430 && v_pc <= 0x8012A6A8 { f_8012a430(p); return; }
        if v_pc >= 0x8012A6B4 && v_pc <= 0x8012A8C0 { f_8012a6b4(p); return; }
        if v_pc >= 0x8012A8CC && v_pc <= 0x8012AA44 { f_8012a8cc(p); return; }
        if v_pc >= 0x8012AA5C && v_pc <= 0x8012AC08 { f_8012aa5c(p); return; }
    } else {
        if v_pc >= 0x8012AC18 && v_pc <= 0x8012AD40 { f_8012ac18(p); return; }
        if v_pc >= 0x8012AD50 && v_pc <= 0x8012AE74 { f_8012ad50(p); return; }
        if v_pc >= 0x8012AE84 && v_pc <= 0x8012AFA8 { f_8012ae84(p); return; }
        if v_pc >= 0x8012AFB8 && v_pc <= 0x8012B088 { f_8012afb8(p); return; }
        if v_pc >= 0x8012B090 && v_pc <= 0x8012B1BC { f_8012b090(p); return; }
        if v_pc >= 0x8012B1CC && v_pc <= 0x8012B3EC { f_8012b1cc(p); return; }
        if v_pc >= 0x8012B3FC && v_pc <= 0x8012B690 { f_8012b3fc(p); return; }
        if v_pc >= 0x8012B6B8 && v_pc <= 0x8012B870 { f_8012b6b8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80129acc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80129ACC => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80129AF8 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80129B10;
                p.pc = 0x8012CB90;
                return;
            }
            0x80129B10 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80129B20 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80129B3C;
                p.pc = 0x8012CB9C;
                return;
            }
            0x80129B3C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r[2] & 0xFF;
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80129B4C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80129B64;
                p.pc = 0x8012A998;
                return;
            }
            0x80129B64 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80129B74 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80129B8C;
                p.pc = 0x8012AA5C;
                return;
            }
            0x80129B8C => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80129B9C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80129BB8;
                p.pc = 0x8012ABD0;
                return;
            }
            0x80129BB8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80129BC8 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80129BEC;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8012CBEC;
                return;
            }
            0x80129BEC => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80129C54 } else { 0x80129BFC };
            }
            0x80129BFC => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFB38));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80129C14 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x26;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x13;
                p.pc = 0x80129C60;
            }
            0x80129C24 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x2E;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x17;
                p.pc = 0x80129C60;
            }
            0x80129C34 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x32;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.pc = 0x80129C60;
            }
            0x80129C44 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x3C;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1E;
                p.pc = 0x80129C60;
            }
            0x80129C54 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[16].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[2] = 0u32 | 0x28;
                p.pc = 0x80129C60;
            }
            0x80129C60 => {
                p.cycles += 7;
                p.w16(p.r[17].wrapping_add(0x00000000), p.r[2] as u16);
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

pub fn f_80129c7c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80129C7C => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80160000;
                p.r[18] = p.r[18].wrapping_add(0x0000475C);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80129CB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8012CBEC;
                return;
            }
            0x80129CB4 => {
                p.cycles += 14;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x00004618);
                p.r[17] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[17].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.w16(p.r[19].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[31] = 0x80129CEC;
                p.r[16] = p.r[16].wrapping_add(0x00000012);
                p.pc = 0x8012CBEC;
                return;
            }
            0x80129CEC => {
                p.cycles += 18;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.w16(p.r[20].wrapping_add(0x00000000), p.r[2] as u16);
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
            0x80129D34 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[21] = 0u32 | 0x9;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[31] = 0x80129D6C;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.pc = 0x8012CB90;
                return;
            }
            0x80129D6C => {
                p.cycles += 10;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x00004840);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x140;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[16] = 0u32 | 0xF0;
                p.w32(p.r[28].wrapping_add(0x000006C8), p.r[2]);
                p.r[31] = 0x80129D94;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80143E64;
                return;
            }
            0x80129D94 => {
                p.cycles += 8;
                p.r[18] = 0x80160000;
                p.r[18] = p.r[18].wrapping_add(0x00004788);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[31] = 0x80129DB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80143DA4;
                return;
            }
            0x80129DB4 => {
                p.cycles += 11;
                p.r[4] = p.r[17].wrapping_add(0x00000014);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[17] = 0u32 | 0x1;
                p.r[1] = 0x80160000;
                p.w8(p.r[1].wrapping_add(0x000047A0), p.r[17] as u8);
                p.r[1] = 0x80160000;
                p.w8(p.r[1].wrapping_add(0x0000479E), 0u32 as u8);
                p.r[31] = 0x80129DE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80143E64;
                return;
            }
            0x80129DE0 => {
                p.cycles += 6;
                p.r[4] = p.r[18].wrapping_add(0x0000005C);
                p.r[5] = 0u32 | 0x140;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[31] = 0x80129DF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80143DA4;
                return;
            }
            0x80129DF8 => {
                p.cycles += 7;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[1] = 0x80160000;
                p.w8(p.r[1].wrapping_add(0x000047FC), p.r[17] as u8);
                p.r[1] = 0x80160000;
                p.w8(p.r[1].wrapping_add(0x000047FA), 0u32 as u8);
                p.r[31] = 0x80129E14;
                p.r[5] = p.r[29].wrapping_add(0x0000001A);
                p.pc = 0x80129BC8;
                return;
            }
            0x80129E14 => {
                p.cycles += 4;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[22] = 0x80190000;
                p.r[22] = p.r[22].wrapping_add(0x0000108C);
                p.r[20] = 0u32 | 0x7F;
                p.pc = 0x80129E24;
            }
            0x80129E24 => {
                p.cycles += 5;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[2] = p.r[18] << 16;
                p.r[31] = 0x80129E38;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8012CBEC;
                return;
            }
            0x80129E38 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] << 2;
                p.pc = if b_taken { 0x80129FA0 } else { 0x80129E44 };
                if b_taken { return; }
            }
            0x80129E44 => {
                p.cycles += 11;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[17] = p.r[2] << 3;
                p.r[16] = p.r[17].wrapping_add(p.r[22]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x9;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2C;
                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x80129E70;
                p.pc = 0x80144C54;
                return;
            }
            0x80129E70 => {
                p.cycles += 34;
                p.w8(p.r[16].wrapping_add(0x00000004), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[20] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[20] as u8);
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[4] = 0u32.wrapping_sub(p.r[3]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00001094), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x0000109C), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010A4), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010AC), p.r[2] as u16);
                p.r[2] = p.r[18] & 0x3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00001096), p.r[4] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x0000109E), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010A6), p.r[4] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010AE), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80129F04 } else { 0x80129EF8 };
                if b_taken { return; }
            }
            0x80129EF8 => {
                p.cycles += 3;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80129F04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129f04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80129F04 => {
                p.cycles += 39;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00001099), p.r[19] as u8);
                p.r[19] = p.r[19].wrapping_add(0x00000040);
                p.r[3] = p.r[18].wrapping_add(0x00000080);
                p.r[2] = p.r[4].wrapping_add(0x0000003F);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010A1), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010B1), p.r[2] as u8);
                p.r[2] = p.r[21].wrapping_add(0x00000080);
                p.r[3] = p.r[3] & 0x3FF;
                p.r[3] = p.r[3] << 6;
                p.r[3] = p.r[3] | 0x30;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00001098), p.r[20] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010A0), p.r[20] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010A8), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010B0), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x000010A9), p.r[4] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000010A2), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x0000109A), p.r[3] as u16);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80129E24;
                return;
            }
            0x80129FA0 => {
                p.cycles += 11;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x000011F4);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x9;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x000011F7), p.r[2] as u8);
                p.r[2] = 0u32 | 0x2C;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x000011FB), p.r[2] as u8);
                p.r[31] = 0x80129FCC;
                p.pc = 0x80144C54;
                return;
            }
            0x80129FCC => {
                p.cycles += 18;
                p.r[2] = 0u32 | 0x7F;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x000011F8), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x000011F9), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x000011FA), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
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
            0x8012A014 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0xA0;
                p.w16(p.r[28].wrapping_add(0x000006CC), p.r[2] as u16);
                p.r[2] = 0u32 | 0x140;
                p.w16(p.r[28].wrapping_add(0x000006D0), p.r[2] as u16);
                p.w16(p.r[28].wrapping_add(0x000006D4), 0u32 as u16);
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8012A0D8 } else { 0x8012A030 };
            }
            0x8012A030 => {
                p.cycles += 42;
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x000011FC)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00001094), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x000011FE)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00001096), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00001204)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000109C), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00001206)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000109E), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x0000120C)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000010A4), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x0000120E)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000010A6), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00001214)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000010AC), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00001216)) as u32;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000010AE), p.r[3] as u16);
                p.pc = 0x8012A0D8;
            }
            0x8012A0D8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012A0E0 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[16]);
                p.r[16] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[19]);
                let b_taken = (p.r[21] as i32) < 0;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[18]);
                p.pc = if b_taken { 0x8012A5EC } else { 0x8012A110 };
                if b_taken { return; }
            }
            0x8012A110 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x000006C0)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x0000121C);
                p.r[2] = p.r[2] ^ 0x1;
                p.w16(p.r[28].wrapping_add(0x000006C0), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000006C4), p.r[2]);
                p.r[31] = 0x8012A13C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8012A13C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006C4));
                p.r[31] = 0x8012A148;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80141938;
                return;
            }
            0x8012A148 => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012A51C } else { 0x8012A150 };
                if b_taken { return; }
            }
            0x8012A150 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000060);
                p.r[31] = 0x8012A15C;
                p.r[6] = p.r[29].wrapping_add(0x00000062);
                p.pc = 0x80129C7C;
                return;
            }
            0x8012A15C => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[5] = 0u32 | 0x3;
                p.pc = if b_taken { 0x8012A1A4 } else { 0x8012A164 };
                if b_taken { return; }
            }
            0x8012A164 => {
                p.cycles += 4;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006CC)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000060)) as i16 as i32) as u32;
                p.r[31] = 0x8012A174;
                p.r[6] = 0u32 | 0x55;
                p.pc = 0x80156C70;
                return;
            }
            0x8012A174 => {
                p.cycles += 5;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006D0)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000062)) as i16 as i32) as u32;
                p.w16(p.r[28].wrapping_add(0x000006CC), p.r[2] as u16);
                p.r[31] = 0x8012A188;
                p.r[6] = 0u32 | 0x55;
                p.pc = 0x80156C70;
                return;
            }
            0x8012A188 => {
                p.cycles += 5;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006D4)) as i16 as i32) as u32;
                p.r[5] = 0u32 | 0x438;
                p.w16(p.r[28].wrapping_add(0x000006D0), p.r[2] as u16);
                p.r[31] = 0x8012A19C;
                p.r[6] = 0u32 | 0x55;
                p.pc = 0x80156C70;
                return;
            }
            0x8012A19C => {
                p.cycles += 2;
                p.pc = 0x8012A24C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012a1a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012A1A4 => {
                p.cycles += 17;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x63;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012A1E8;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012A1E8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012A1F4;
                p.pc = 0x80160428;
                return;
            }
            0x8012A1F4 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012A21C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012A21C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000060)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000062)) as u32;
                p.w16(p.r[28].wrapping_add(0x000006CC), p.r[2] as u16);
                p.w16(p.r[28].wrapping_add(0x000006D0), p.r[3] as u16);
                p.r[31] = 0x8012A234;
                p.pc = 0x80138888;
                return;
            }
            0x8012A234 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[3] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0x6;
                p.pc = if b_taken { 0x8012A248 } else { 0x8012A244 };
            }
            0x8012A244 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8012A248;
            }
            0x8012A248 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000168);
                p.pc = 0x8012A24C;
            }
            0x8012A24C => {
                p.cycles += 4;
                p.w16(p.r[28].wrapping_add(0x000006D4), p.r[2] as u16);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.pc = 0x8012A25C;
            }
            0x8012A25C => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = 0x8012A264;
            }
            0x8012A264 => {
                p.cycles += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x8012A264 } else { 0x8012A284 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012A284 => {
                p.cycles += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                p.pc = if b_taken { 0x8012A25C } else { 0x8012A29C };
                if p.cycles >= p.next_event { return; }
            }
            0x8012A29C => {
                p.cycles += 21;
                p.r[3] = (p.r16(p.r[28].wrapping_add(0x000006D4)) as i16 as i32) as u32;
                p.r[2] = 0xB60B0000;
                p.r[2] = p.r[2] | 0x60B7;
                p.r[3] = p.r[3] << 12;
                p.op_mult(p.r[3], p.r[2]);
                p.r[6] = (p.r16(p.r[28].wrapping_add(0x000006D0)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x000006CC)) as i16 as i32) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000040);
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x0000003C), 0u32);
                p.w16(p.r[29].wrapping_add(0x00000040), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000042), 0u32 as u16);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[9] = p.hi;
                p.r[2] = p.r[9].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8012A2F0;
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            0x8012A2F0 => {
                p.cycles += 2;
                p.r[31] = 0x8012A2F8;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x801404A0;
                return;
            }
            0x8012A2F8 => {
                p.cycles += 2;
                p.r[31] = 0x8012A300;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80140410;
                return;
            }
            0x8012A300 => {
                p.cycles += 18;
                p.r[16] = p.r[21] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[21]);
                p.r[16] = p.r[16] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00001094)) as u32;
                p.r[19] = p.r[29].wrapping_add(0x00000048);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.w16(p.r[29].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00001096)) as u32;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[17] = p.r[29].wrapping_add(0x00000064);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012A348;
                p.w16(p.r[29].wrapping_add(0x0000004A), p.r[2] as u16);
                p.pc = 0x80140544;
                return;
            }
            0x8012A348 => {
                p.cycles += 20;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = 0x80190000;
                p.r[20] = p.r[20].wrapping_add(0x000011FC);
                p.w16(p.r[20].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x000011FE), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000109C)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000109E)) as u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012A398;
                p.w16(p.r[29].wrapping_add(0x0000004A), p.r[2] as u16);
                p.pc = 0x80140544;
                return;
            }
            0x8012A398 => {
                p.cycles += 19;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00001204), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00001206), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010A4)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010A6)) as u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012A3E4;
                p.w16(p.r[29].wrapping_add(0x0000004A), p.r[2] as u16);
                p.pc = 0x80140544;
                return;
            }
            0x8012A3E4 => {
                p.cycles += 19;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x0000120C), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x0000120E), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010AC)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010AE)) as u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012A430;
                p.w16(p.r[29].wrapping_add(0x0000004A), p.r[2] as u16);
                p.pc = 0x80140544;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012a430(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012A430 => {
                p.cycles += 48;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006C4));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00001214), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00001216), p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001098)) as u32;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001200), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010A0)) as u32;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001208), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010A8)) as u32;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001210), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010B0)) as u32;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001218), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001099)) as u32;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001201), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010A1)) as u32;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001209), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010A9)) as u32;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001211), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010B1)) as u32;
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00001219), p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.pc = 0x8012A4F0;
            }
            0x8012A4F0 => {
                p.cycles += 11;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000109A)) as u32;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00001202), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010A2)) as u32;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x0000120A), p.r[2] as u16);
                p.r[31] = 0x8012A51C;
                p.r[5] = p.r[20].wrapping_add(0xFFFFFFF8);
                p.pc = 0x80144BA0;
                return;
            }
            0x8012A51C => {
                p.cycles += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012A568 } else { 0x8012A524 };
            }
            0x8012A524 => {
                p.cycles += 2;
                p.r[17] = 0x80190000;
                p.r[17] = p.r[17].wrapping_add(0x0000108C);
                p.pc = 0x8012A52C;
            }
            0x8012A52C => {
                p.cycles += 8;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006C4));
                p.r[2] = p.r[16] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[31] = 0x8012A54C;
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.pc = 0x80144BA0;
                return;
            }
            0x8012A54C => {
                p.cycles += 7;
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012A52C } else { 0x8012A568 };
                if p.cycles >= p.next_event { return; }
            }
            0x8012A568 => {
                p.cycles += 2;
                p.r[31] = 0x8012A570;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8012A570 => {
                p.cycles += 2;
                p.r[31] = 0x8012A578;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x8012A578 => {
                p.cycles += 11;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x000006C0)) as i16 as i32) as u32;
                                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00004788);
                p.r[31] = 0x8012A5A4;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x80141AA4;
                return;
            }
            0x8012A5A4 => {
                p.cycles += 9;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x000006C0)) as i16 as i32) as u32;
                                p.r[4] = p.r[2] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00004840);
                p.r[31] = 0x8012A5C8;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x80141BA0;
                return;
            }
            0x8012A5C8 => {
                p.cycles += 6;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006C0)) as i16 as i32) as u32;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000D58));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012A5E0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x8012A5E0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006C4));
                p.r[31] = 0x8012A5EC;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x80141A30;
                return;
            }
            0x8012A5EC => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012A614 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = 0x80180000;
                p.r[18] = p.r32(p.r[18].wrapping_add(0x00000D5C));
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.r[19] = 0x80160000;
                p.r[19] = p.r[19].wrapping_add(0x0000475C);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.r[20] = 0x80190000;
                p.r[20] = p.r[20].wrapping_add(0x00001074);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.pc = 0x8012A64C;
            }
            0x8012A64C => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r[17] << 16;
                p.r[31] = 0x8012A65C;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8012CBEC;
                return;
            }
            0x8012A65C => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012A794 } else { 0x8012A668 };
                if b_taken { return; }
            }
            0x8012A668 => {
                p.cycles += 2;
                p.r[31] = 0x8012A670;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012CBAC;
                return;
            }
            0x8012A670 => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r[2] << 24;
                p.r[31] = 0x8012A680;
                p.r[5] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = 0x8012ADA0;
                return;
            }
            0x8012A680 => {
                p.cycles += 10;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF678);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000C04);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000BFC);
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8012A6A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x801388B8;
                return;
            }
            0x8012A6A8 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x8012A6B4;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012a6b4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012A6B4 => {
                p.cycles += 17;
                p.r[2] = p.r[16] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x0000108C);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000004);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2] & 0x100;
                p.r[3] = p.r[3] << 6;
                p.r[3] = p.r[3] & 0x3FF;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x8012A6F8;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[3]);
                p.pc = 0x8013E8B0;
                return;
            }
            0x8012A6F8 => {
                p.cycles += 16;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[6] = p.r16(p.r[29].wrapping_add(0x0000002A)) as u32;
                p.r[2] = p.r[2] >> 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001D)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[6] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[3] as u16);
                p.r[31] = 0x8012A738;
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[2] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x8012A738 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8012A78C } else { 0x8012A750 };
            }
            0x8012A750 => {
                p.cycles += 15;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000034)) as u32;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x00000036)) as u32;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2] << 4;
                p.r[3] = p.r[3] >> 6;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[6] as u16);
                p.r[31] = 0x8012A78C;
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[7] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x8012A78C => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8012A64C;
                return;
            }
            0x8012A794 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012A7B8 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8012A7D4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80150E00;
                return;
            }
            0x8012A7D4 => {
                p.cycles += 4;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[31] = 0x8012A7E4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012CB90;
                return;
            }
            0x8012A7E4 => {
                p.cycles += 11;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x00001074);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF684);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000BFC);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00000C0C);
                p.r[31] = 0x8012A810;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x801388B8;
                return;
            }
            0x8012A810 => {
                p.cycles += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012A824;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012A824 => {
                p.cycles += 7;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006C0)) as i16 as i32) as u32;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000D58));
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012A840;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x8012A840 => {
                p.cycles += 2;
                p.r[31] = 0x8012A848;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012CBEC;
                return;
            }
            0x8012A848 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012A8F0 } else { 0x8012A858 };
                if b_taken { return; }
            }
            0x8012A858 => {
                p.cycles += 2;
                p.r[31] = 0x8012A860;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012CBEC;
                return;
            }
            0x8012A860 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x2E8B0000;
                p.pc = if b_taken { 0x8012A890 } else { 0x8012A870 };
            }
            0x8012A870 => {
                p.cycles += 2;
                p.r[31] = 0x8012A878;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012CBEC;
                return;
            }
            0x8012A878 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012A888;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012A0E0;
                return;
            }
            0x8012A888 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8012A840;
                if p.cycles >= p.next_event { return; }
            }
            0x8012A890 => {
                p.cycles += 12;
                p.r[2] = p.r[2] | 0xA2E9;
                p.op_mult(p.r[19], p.r[2]);
                p.r[2] = ((p.r[19] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = p.r[19] != p.r[2];
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012A8DC } else { 0x8012A8C0 };
                if b_taken { return; }
            }
            0x8012A8C0 => {
                p.cycles += 3;
                p.r[5] = 0u32 | 0x1;
                p.r[31] = 0x8012A8CC;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012A0E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012a8cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012A8CC => {
                p.cycles += 2;
                p.r[31] = 0x8012A8D4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8012A014;
                return;
            }
            0x8012A8D4 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8012A8E8;
            }
            0x8012A8DC => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8012A8E8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012A0E0;
                return;
            }
            0x8012A8E8 => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x8012A840;
                return;
            }
            0x8012A8F0 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012A910 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8012A920;
                p.pc = 0x80129D34;
                return;
            }
            0x8012A920 => {
                p.cycles += 2;
                p.r[31] = 0x8012A928;
                p.pc = 0x8012A614;
                return;
            }
            0x8012A928 => {
                p.cycles += 2;
                p.r[31] = 0x8012A930;
                p.pc = 0x8012A7B8;
                return;
            }
            0x8012A930 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012A940 => {
                p.cycles += 22;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[4].wrapping_add(0x0000001C), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000024), p.r[2] as u8);
                p.w8(p.r[4].wrapping_add(0x00000025), p.r[2] as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E0C));
                                p.w8(p.r[4].wrapping_add(0x00000028), p.r[2] as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E18));
                                p.w8(p.r[4].wrapping_add(0x00000029), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012A998 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8012A9C0 } else { 0x8012A9B0 };
            }
            0x8012A9B0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8012AA0C } else { 0x8012A9C0 };
            }
            0x8012A9C0 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8012A9E8 } else { 0x8012A9D0 };
            }
            0x8012A9D0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012AA0C } else { 0x8012A9E8 };
            }
            0x8012A9E8 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[31] = 0x8012A9F4;
                p.pc = 0x8012ABD0;
                return;
            }
            0x8012A9F4 => {
                p.cycles += 6;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00001074);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF690);
                p.pc = 0x8012AA28;
            }
            0x8012AA0C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[31] = 0x8012AA18;
                p.pc = 0x8012ABD0;
                return;
            }
            0x8012AA18 => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00001074);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000C1C);
                p.pc = 0x8012AA28;
            }
            0x8012AA28 => {
                p.cycles += 7;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000C14);
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000BD8);
                p.r[31] = 0x8012AA44;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x801388B8;
                return;
            }
            0x8012AA44 => {
                p.cycles += 6;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00001074);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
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

pub fn f_8012aa5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012AA5C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8012AA84 } else { 0x8012AA74 };
            }
            0x8012AA74 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8012AAD0 } else { 0x8012AA84 };
            }
            0x8012AA84 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x8012AAAC } else { 0x8012AA94 };
            }
            0x8012AA94 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8012AAD0 } else { 0x8012AAAC };
            }
            0x8012AAAC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[31] = 0x8012AAB8;
                p.pc = 0x8012ABD0;
                return;
            }
            0x8012AAB8 => {
                p.cycles += 6;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00001074);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF690);
                p.pc = 0x8012AAEC;
            }
            0x8012AAD0 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[31] = 0x8012AADC;
                p.pc = 0x8012ABD0;
                return;
            }
            0x8012AADC => {
                p.cycles += 4;
                p.r[4] = 0x80190000;
                p.r[4] = p.r[4].wrapping_add(0x00001074);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000C1C);
                p.pc = 0x8012AAEC;
            }
            0x8012AAEC => {
                p.cycles += 7;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000C24);
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000BDC);
                p.r[31] = 0x8012AB08;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x801388B8;
                return;
            }
            0x8012AB08 => {
                p.cycles += 6;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00001074);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012AB20 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8012AB30;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8012ADA0;
                return;
            }
            0x8012AB30 => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000BD8);
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x00001074);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000C1C);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000C14);
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8012AB60;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x801388B8;
                return;
            }
            0x8012AB60 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012AB78 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8012AB88;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x8012ADA0;
                return;
            }
            0x8012AB88 => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000BDC);
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x00001074);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000C1C);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000C24);
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8012ABB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x801388B8;
                return;
            }
            0x8012ABB8 => {
                p.cycles += 6;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012ABD0 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[5] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x8012ACA8 } else { 0x8012ABE0 };
                if b_taken { return; }
            }
            0x8012ABE0 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFB58));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8012ABF8 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C2C);
                p.pc = 0x8012ACB0;
                return;
            }
            0x8012AC08 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C34);
                p.pc = 0x8012ACB0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ac18(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012AC18 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C3C);
                p.pc = 0x8012ACB0;
            }
            0x8012AC28 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C44);
                p.pc = 0x8012ACB0;
            }
            0x8012AC38 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C4C);
                p.pc = 0x8012ACB0;
            }
            0x8012AC48 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C54);
                p.pc = 0x8012ACB0;
            }
            0x8012AC58 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C5C);
                p.pc = 0x8012ACB0;
            }
            0x8012AC68 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C64);
                p.pc = 0x8012ACB0;
            }
            0x8012AC78 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C68);
                p.pc = 0x8012ACB0;
            }
            0x8012AC88 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C70);
                p.pc = 0x8012ACB0;
            }
            0x8012AC98 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C78);
                p.pc = 0x8012ACB0;
            }
            0x8012ACA8 => {
                p.cycles += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF69C);
                p.pc = 0x8012ACB0;
            }
            0x8012ACB0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012ACB8 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[5] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x8012AD90 } else { 0x8012ACC8 };
                if b_taken { return; }
            }
            0x8012ACC8 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFB88));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8012ACE0 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF6AC);
                p.pc = 0x8012AD98;
                return;
            }
            0x8012ACF0 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF6CC);
                p.pc = 0x8012AD98;
                return;
            }
            0x8012AD00 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF6E4);
                p.pc = 0x8012AD98;
                return;
            }
            0x8012AD10 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF700);
                p.pc = 0x8012AD98;
                return;
            }
            0x8012AD20 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF720);
                p.pc = 0x8012AD98;
                return;
            }
            0x8012AD30 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF738);
                p.pc = 0x8012AD98;
                return;
            }
            0x8012AD40 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF754);
                p.pc = 0x8012AD98;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ad50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012AD50 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF76C);
                p.pc = 0x8012AD98;
            }
            0x8012AD60 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF788);
                p.pc = 0x8012AD98;
            }
            0x8012AD70 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7A0);
                p.pc = 0x8012AD98;
            }
            0x8012AD80 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7B8);
                p.pc = 0x8012AD98;
            }
            0x8012AD90 => {
                p.cycles += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7D0);
                p.pc = 0x8012AD98;
            }
            0x8012AD98 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012ADA0 => {
                p.cycles += 3;
                p.r[2] = if p.r[5] < 0x0000000F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x8012AEB4 } else { 0x8012ADAC };
                if b_taken { return; }
            }
            0x8012ADAC => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFBB8));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8012ADC4 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C80);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012ADD4 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C84);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012ADE4 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C88);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012ADF4 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C8C);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012AE04 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C90);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012AE14 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C94);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012AE24 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C98);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012AE34 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000C9C);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012AE44 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CA0);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012AE54 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CA4);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012AE64 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CA8);
                p.pc = 0x8012AEBC;
                return;
            }
            0x8012AE74 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CAC);
                p.pc = 0x8012AEBC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ae84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012AE84 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CB0);
                p.pc = 0x8012AEBC;
            }
            0x8012AE94 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CB4);
                p.pc = 0x8012AEBC;
            }
            0x8012AEA4 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CB8);
                p.pc = 0x8012AEBC;
            }
            0x8012AEB4 => {
                p.cycles += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7E0);
                p.pc = 0x8012AEBC;
            }
            0x8012AEBC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012AEC4 => {
                p.cycles += 3;
                p.r[2] = if p.r[5] < 0x0000000F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x8012AFD8 } else { 0x8012AED0 };
                if b_taken { return; }
            }
            0x8012AED0 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFBF8));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8012AEE8 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7EC);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AEF8 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7F8);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF08 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CBC);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF18 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF804);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF28 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF810);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF38 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CC4);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF48 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CCC);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF58 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF81C);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF68 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CD4);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF78 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CDC);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF88 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF828);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AF98 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CE4);
                p.pc = 0x8012AFE0;
                return;
            }
            0x8012AFA8 => {
                p.cycles += 4;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000CEC);
                p.pc = 0x8012AFE0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012afb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012AFB8 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF834);
                p.pc = 0x8012AFE0;
            }
            0x8012AFC8 => {
                p.cycles += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF840);
                p.pc = 0x8012AFE0;
            }
            0x8012AFD8 => {
                p.cycles += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF7E0);
                p.pc = 0x8012AFE0;
            }
            0x8012AFE0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012AFE8 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[5] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x8012B038 } else { 0x8012AFF8 };
            }
            0x8012AFF8 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFC38));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8012B010 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x6;
                p.pc = 0x8012B03C;
            }
            0x8012B018 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x8;
                p.pc = 0x8012B03C;
            }
            0x8012B020 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x7;
                p.pc = 0x8012B03C;
            }
            0x8012B028 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x9;
                p.pc = 0x8012B03C;
            }
            0x8012B030 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA;
                p.pc = 0x8012B03C;
            }
            0x8012B038 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012B03C;
            }
            0x8012B03C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012B044 => {
                p.cycles += 3;
                p.r[2] = if p.r[5] < 0x0000000F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x8012B0E0 } else { 0x8012B050 };
                if b_taken { return; }
            }
            0x8012B050 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFC68));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8012B068 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x20;
                p.pc = 0x8012B0E4;
                return;
            }
            0x8012B070 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x30;
                p.pc = 0x8012B0E4;
                return;
            }
            0x8012B078 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x40;
                p.pc = 0x8012B0E4;
                return;
            }
            0x8012B080 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x50;
                p.pc = 0x8012B0E4;
                return;
            }
            0x8012B088 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x60;
                p.pc = 0x8012B0E4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b090(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012B090 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x70;
                p.pc = 0x8012B0E4;
            }
            0x8012B098 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x80;
                p.pc = 0x8012B0E4;
            }
            0x8012B0A0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x90;
                p.pc = 0x8012B0E4;
            }
            0x8012B0A8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xA0;
                p.pc = 0x8012B0E4;
            }
            0x8012B0B0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xB0;
                p.pc = 0x8012B0E4;
            }
            0x8012B0B8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xC0;
                p.pc = 0x8012B0E4;
            }
            0x8012B0C0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xD0;
                p.pc = 0x8012B0E4;
            }
            0x8012B0C8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x10;
                p.pc = 0x8012B0E4;
            }
            0x8012B0D0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xE0;
                p.pc = 0x8012B0E4;
            }
            0x8012B0D8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xF0;
                p.pc = 0x8012B0E4;
            }
            0x8012B0E0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8012B0E4;
            }
            0x8012B0E4 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012B0EC => {
                p.cycles += 21;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[22] = p.r[7].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B140;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B140 => {
                p.cycles += 13;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E28));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E24));
                p.r[18] = 0u32 | 0x14;
                p.r[19] = 0u32 | 0x9F;
                p.r[20] = 0u32 | 0x50;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[2]);
                let b_taken = (p.r[4] as i32) > 0;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012B178 } else { 0x8012B174 };
            }
            0x8012B174 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012B178;
            }
            0x8012B178 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8012B194;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x8012B194 => {
                p.cycles += 2;
                p.r[31] = 0x8012B19C;
                p.pc = 0x8012940C;
                return;
            }
            0x8012B19C => {
                p.cycles += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32 | 0x9F;
                p.pc = if b_taken { 0x8012B1BC } else { 0x8012B1A8 };
            }
            0x8012B1A8 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x6;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00000CF4);
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x8012B1CC;
                return;
            }
            0x8012B1BC => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x6;
                p.r[6] = 0u32 | 0x50;
                p.r[7] = 0x800D0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF84C);
                p.pc = 0x8012B1CC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b1cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012B1CC => {
                p.cycles += 2;
                p.r[31] = 0x8012B1D4;
                p.pc = 0x801136B8;
                return;
            }
            0x8012B1D4 => {
                p.cycles += 17;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                p.r[5] = 0u32 | 0x1C;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x63;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B218;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B218 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B224;
                p.pc = 0x80160428;
                return;
            }
            0x8012B224 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B24C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B24C => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[16] = p.r[18] << 1;
                p.r[7] = 0x800D0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF858);
                p.r[31] = 0x8012B268;
                p.r[6] = p.r[20] | p.r[16];
                p.pc = 0x801136B8;
                return;
            }
            0x8012B268 => {
                p.cycles += 10;
                p.r[17] = 0x80190000;
                p.r[17] = p.r[17].wrapping_add(0x00001074);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF868);
                p.r[6] = p.r[21] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[22] << 16;
                p.r[31] = 0x8012B290;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x801388B8;
                return;
            }
            0x8012B290 => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[16] = p.r[16].wrapping_add(p.r[18]);
                p.r[6] = p.r[20].wrapping_add(p.r[16]);
                p.r[31] = 0x8012B2A8;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B2A8 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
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
            0x8012B2D4 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[31] = 0x8012B310;
                p.w16(p.r[29].wrapping_add(0x00000020), p.r[7] as u16);
                p.pc = 0x800D1C18;
                return;
            }
            0x8012B310 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[20] = 0u32 | 0x14;
                p.pc = if b_taken { 0x8012B330 } else { 0x8012B31C };
            }
            0x8012B31C => {
                p.cycles += 5;
                p.r[18] = 0u32 | 0x4F;
                p.r[19] = 0u32 | 0x6E;
                p.r[30] = 0u32 | 0xEF;
                p.r[23] = 0u32 | 0x6E;
                p.pc = 0x8012B340;
            }
            0x8012B330 => {
                p.cycles += 4;
                p.r[18] = 0u32 | 0x9F;
                p.r[19] = 0u32 | 0x28;
                p.r[30] = 0u32 | 0x9F;
                p.r[23] = 0u32 | 0xA0;
                p.pc = 0x8012B340;
            }
            0x8012B340 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0x2;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B36C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B36C => {
                p.cycles += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E28));
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E24));
                                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[2]);
                let b_taken = (p.r[4] as i32) > 0;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012B39C } else { 0x8012B398 };
            }
            0x8012B398 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012B39C;
            }
            0x8012B39C => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8012B3B8;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x8012B3B8 => {
                p.cycles += 2;
                p.r[31] = 0x8012B3C0;
                p.pc = 0x8012940C;
                return;
            }
            0x8012B3C0 => {
                p.cycles += 5;
                p.r[2] = p.r[16] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012B3FC } else { 0x8012B3D4 };
                if b_taken { return; }
            }
            0x8012B3D4 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00000CF4);
                p.r[31] = 0x8012B3EC;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B3EC => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.pc = 0x8012B41C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b3fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012B3FC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x6;
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00000CF4);
                p.r[31] = 0x8012B410;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B410 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8012B41C;
            }
            0x8012B41C => {
                p.cycles += 4;
                p.r[7] = 0x800D0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF84C);
                p.r[31] = 0x8012B42C;
                p.pc = 0x801136B8;
                return;
            }
            0x8012B42C => {
                p.cycles += 17;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                p.r[5] = 0u32 | 0x1C;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x63;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B470;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B470 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B47C;
                p.pc = 0x80160428;
                return;
            }
            0x8012B47C => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B4A4;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B4A4 => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[22] = p.r[20] << 1;
                p.r[7] = 0x800D0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF874);
                p.r[31] = 0x8012B4C0;
                p.r[6] = p.r[19].wrapping_add(p.r[22]);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B4C0 => {
                p.cycles += 41;
                p.r[6] = 0x51EB0000;
                p.r[6] = p.r[6] | 0x851F;
                p.r[2] = p.r[17] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[6]);
                p.r[21] = 0x80190000;
                p.r[21] = p.r[21].wrapping_add(0x00001074);
                p.r[9] = p.hi;
                p.r[3] = ((p.r[9] as i32) >> 5) as u32;
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF868);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.r[9] << 16;
                p.r[16] = ((p.r[7] as i32) >> 16) as u32;
                p.op_mult(p.r[16], p.r[6]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = p.r[17].wrapping_sub(p.r[2]);
                p.r[17] = p.r[17] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = ((p.r[7] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[3] = ((p.r[9] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[7]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x8012B564;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801388B8;
                return;
            }
            0x8012B564 => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[20] = p.r[22].wrapping_add(p.r[20]);
                p.r[6] = p.r[19].wrapping_add(p.r[20]);
                p.r[31] = 0x8012B57C;
                p.r[7] = p.r[21].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B57C => {
                p.cycles += 8;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[19] = p.r[30].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[18] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0x800D0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFF874);
                p.r[31] = 0x8012B59C;
                p.r[6] = p.r[18].wrapping_add(p.r[22]);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B59C => {
                p.cycles += 6;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF868);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8012B5B4;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801388B8;
                return;
            }
            0x8012B5B4 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[18].wrapping_add(p.r[20]);
                p.r[31] = 0x8012B5C8;
                p.r[7] = p.r[21].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B5C8 => {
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
            0x8012B5FC => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[31] = 0x8012B640;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.pc = 0x8012940C;
                return;
            }
            0x8012B640 => {
                p.cycles += 17;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                p.r[5] = 0u32 | 0x1C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[21] = 0u32 | 0x63;
                p.r[20] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B684;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B684 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B690;
                p.pc = 0x80160428;
                return;
            }
            0x8012B690 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B6B8;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b6b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012B6B8 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8012B6CC;
                p.r[7] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B6CC => {
                p.cycles += 2;
                let b_taken = p.r[22] == 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x8012B764 } else { 0x8012B6D4 };
            }
            0x8012B6D4 => {
                p.cycles += 2;
                p.r[31] = 0x8012B6DC;
                p.r[5] = 0u32 | 0x1E;
                p.pc = 0x801290CC;
                return;
            }
            0x8012B6DC => {
                p.cycles += 16;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[5] = 0u32 | 0x1C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B71C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B71C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B728;
                p.pc = 0x80160428;
                return;
            }
            0x8012B728 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B750;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B750 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[31] = 0x8012B764;
                p.r[7] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B764 => {
                p.cycles += 2;
                let b_taken = p.r[23] == 0u32;
                p.r[4] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x8012B7FC } else { 0x8012B76C };
            }
            0x8012B76C => {
                p.cycles += 2;
                p.r[31] = 0x8012B774;
                p.r[5] = 0u32 | 0x1E;
                p.pc = 0x801290CC;
                return;
            }
            0x8012B774 => {
                p.cycles += 16;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[5] = 0u32 | 0x1C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B7B4;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B7B4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B7C0;
                p.pc = 0x80160428;
                return;
            }
            0x8012B7C0 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B7E8;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8012B7E8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[31] = 0x8012B7FC;
                p.r[7] = p.r[23].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x8012B7FC => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8012B82C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012B840;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80150E00;
                return;
            }
            0x8012B840 => {
                p.cycles += 3;
                p.r[16] = if (p.r[16] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012B884 } else { 0x8012B84C };
                if b_taken { return; }
            }
            0x8012B84C => {
                p.cycles += 4;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32 | 0xA;
                p.r[31] = 0x8012B85C;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80150CFC;
                return;
            }
            0x8012B85C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x8;
                p.pc = if b_taken { 0x8012B87C } else { 0x8012B868 };
                if b_taken { return; }
            }
            0x8012B868 => {
                p.cycles += 2;
                p.r[31] = 0x8012B870;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80150CFC;
                return;
            }
            0x8012B870 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012B884 } else { 0x8012B87C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

