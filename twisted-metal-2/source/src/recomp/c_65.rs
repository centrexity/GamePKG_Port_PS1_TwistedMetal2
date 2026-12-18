// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801363B0 {
        if v_pc >= 0x801355B0 && v_pc <= 0x8013576C { f_801355b0(p); return; }
        if v_pc >= 0x80135774 && v_pc <= 0x801358D8 { f_80135774(p); return; }
        if v_pc >= 0x801358F0 && v_pc <= 0x80135A20 { f_801358f0(p); return; }
        if v_pc >= 0x80135A2C && v_pc <= 0x80135BC0 { f_80135a2c(p); return; }
        if v_pc >= 0x80135BE0 && v_pc <= 0x80135D68 { f_80135be0(p); return; }
        if v_pc >= 0x80135D84 && v_pc <= 0x80135F84 { f_80135d84(p); return; }
        if v_pc >= 0x80135FA0 && v_pc <= 0x80136164 { f_80135fa0(p); return; }
        if v_pc >= 0x8013617C && v_pc <= 0x8013639C { f_8013617c(p); return; }
    } else {
        if v_pc >= 0x801363B0 && v_pc <= 0x80136574 { f_801363b0(p); return; }
        if v_pc >= 0x80136580 && v_pc <= 0x80136760 { f_80136580(p); return; }
        if v_pc >= 0x80136778 && v_pc <= 0x8013692C { f_80136778(p); return; }
        if v_pc >= 0x80136934 && v_pc <= 0x80136A78 { f_80136934(p); return; }
        if v_pc >= 0x80136A98 && v_pc <= 0x80136BB0 { f_80136a98(p); return; }
        if v_pc >= 0x80136BCC && v_pc <= 0x80136C88 { f_80136bcc(p); return; }
        if v_pc >= 0x80136C90 && v_pc <= 0x80136D68 { f_80136c90(p); return; }
        if v_pc >= 0x80136D74 && v_pc <= 0x80136F0C { f_80136d74(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801355b0(p: &mut Psx) {
    match p.pc {
            0x801355B0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000390));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003B8));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801355CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801355CC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000398));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003A0));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801355E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801355E8 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135600;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x80135600 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80135618;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x80135618 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003C8));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135634;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135634 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013564C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x8013564C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80135664;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x80135664 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003C8));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135680;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135680 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135698;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x80135698 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801356B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x801356B0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003D0));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801356CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801356CC => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801356E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x801356E4 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801356FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x801356FC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003D8));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135718;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135718 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003D0));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135734;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135734 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000040);
                p.r[31] = 0x80135744;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x80135744 => {
                p.cycles += 2;
                p.r[31] = 0x8013574C;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80121FE8;
                return;
            }
            0x8013574C => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[31] = 0x80135760;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137798;
                return;
            }
            0x80135760 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8013576C;
                p.r[5] = p.r[2] & 0xFF;
                p.pc = 0x80137F10;
                return;
            }
            0x8013576C => {
                p.cycles += 2;
                p.r[31] = 0x80135774;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135774(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80135774 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135780;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x80135780 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000380));
                                let b_taken = p.r[2] != p.r[8];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8013579C } else { 0x80135790 };
            }
            0x80135790 => {
                p.cycles += 3;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[31] = 0x8013579C;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x801377AC;
                return;
            }
            0x8013579C => {
                p.cycles += 2;
                p.r[31] = 0x801357A4;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x801357A4 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000388));
                                let b_taken = p.r[2] != p.r[8];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801357C0 } else { 0x801357B4 };
            }
            0x801357B4 => {
                p.cycles += 3;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[31] = 0x801357C0;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x801377AC;
                return;
            }
            0x801357C0 => {
                p.cycles += 2;
                p.r[31] = 0x801357C8;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x801357C8 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000390));
                                let b_taken = p.r[2] != p.r[8];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801357E4 } else { 0x801357D8 };
            }
            0x801357D8 => {
                p.cycles += 3;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[31] = 0x801357E4;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x801377AC;
                return;
            }
            0x801357E4 => {
                p.cycles += 2;
                p.r[31] = 0x801357EC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x801357EC => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000398));
                                let b_taken = p.r[2] != p.r[8];
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80135810 } else { 0x801357FC };
            }
            0x801357FC => {
                p.cycles += 4;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013580C;
                p.r[6] = 0u32 | 0x3;
                p.pc = 0x801377AC;
                return;
            }
            0x8013580C => {
                p.cycles += 1;
                p.r[2] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80135810;
            }
            0x80135810 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000404));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000400));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000003FC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000003F8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000003F4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000003F0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000003EC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000003E8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000003E4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000003E0));
                p.r[29] = p.r[29].wrapping_add(0x00000408);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80135844 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFF818);
                p.r[4] = 0u32 | 0x1B;
                p.w32(p.r[29].wrapping_add(0x000007E4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000007E0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000007DC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000007D8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000007D4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000007D0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000007CC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000007C8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000007C4), p.r[17]);
                p.r[31] = 0x80135878;
                p.w32(p.r[29].wrapping_add(0x000007C0), p.r[16]);
                p.pc = 0x800D3464;
                return;
            }
            0x80135878 => {
                p.cycles += 2;
                p.r[31] = 0x80135880;
                p.pc = 0x800D34C0;
                return;
            }
            0x80135880 => {
                p.cycles += 2;
                p.r[31] = 0x80135888;
                p.pc = 0x800D34E8;
                return;
            }
            0x80135888 => {
                p.cycles += 12;
                p.r[30] = 0x80160000;
                p.r[30] = p.r[30].wrapping_add(0x0000303C);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0x80130000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDF84);
                p.r[16] = 0x80130000;
                p.r[16] = p.r[16].wrapping_add(0x00003C08);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.r[31] = 0x801358B8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x801358B8 => {
                p.cycles += 8;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFB50);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x801358D8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            0x801358D8 => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000050);
                p.r[6] = 0x80040000;
                p.r[31] = 0x801358F0;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801358f0(p: &mut Psx) {
    match p.pc {
            0x801358F0 => {
                p.cycles += 6;
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2329;
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x80135908;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x80135908 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFF908);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013591C;
                p.r[7] = 0u32 | 0x168;
                p.pc = 0x80123E1C;
                return;
            }
            0x8013591C => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80135928;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80135928 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80135934;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80135934 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80135940;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80135940 => {
                p.cycles += 5;
                p.r[21] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232D;
                p.r[31] = 0x80135954;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80135954 => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFB0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135968;
                p.r[7] = 0u32 | 0x168;
                p.pc = 0x80123E1C;
                return;
            }
            0x80135968 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80135974;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80135974 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80135980;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80135980 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x8013598C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x8013598C => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000000C0);
                p.w32(p.r[29].wrapping_add(0x00000738), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0u32 | 0x232E;
                p.r[31] = 0x801359A4;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012D844;
                return;
            }
            0x801359A4 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0u32.wrapping_add(0xFFFFFFB0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801359B8;
                p.r[7] = 0u32 | 0x168;
                p.pc = 0x80123E1C;
                return;
            }
            0x801359B8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x801359C4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x801359C4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x801359D0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x801359D0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x801359DC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x801359DC => {
                p.cycles += 6;
                p.r[17] = p.r[29].wrapping_add(0x000002D8);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232A;
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x801359F4;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x801359F4 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFDB8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135A08;
                p.r[7] = 0u32 | 0xB0;
                p.pc = 0x80123E1C;
                return;
            }
            0x80135A08 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80135A14;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80135A14 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80135A20;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80135A20 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80135A2C;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135a2c(p: &mut Psx) {
    match p.pc {
            0x80135A2C => {
                p.cycles += 5;
                p.r[19] = p.r[29].wrapping_add(0x00000310);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232D;
                p.r[31] = 0x80135A40;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80135A40 => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFB0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135A54;
                p.r[7] = 0u32 | 0xB0;
                p.pc = 0x80123E1C;
                return;
            }
            0x80135A54 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80135A60;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80135A60 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80135A6C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80135A6C => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80135A78;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80135A78 => {
                p.cycles += 5;
                p.r[23] = p.r[29].wrapping_add(0x00000348);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232E;
                p.r[31] = 0x80135A8C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8012D844;
                return;
            }
            0x80135A8C => {
                p.cycles += 5;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFB0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135AA0;
                p.r[7] = 0u32 | 0xB0;
                p.pc = 0x80123E1C;
                return;
            }
            0x80135AA0 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x80135AAC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80135AAC => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x80135AB8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80135AB8 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x80135AC4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80135AC4 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000560);
                p.w32(p.r[29].wrapping_add(0x00000740), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x80135AD8;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B8C;
                return;
            }
            0x80135AD8 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000570);
                p.w32(p.r[29].wrapping_add(0x00000748), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[31] = 0x80135AEC;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B34;
                return;
            }
            0x80135AEC => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000580);
                p.w32(p.r[29].wrapping_add(0x00000750), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135B08;
                p.r[7] = 0u32 | 0x7D0;
                p.pc = 0x80123828;
                return;
            }
            0x80135B08 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000598);
                p.w32(p.r[29].wrapping_add(0x00000758), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135B20;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123870;
                return;
            }
            0x80135B20 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000005B0);
                p.w32(p.r[29].wrapping_add(0x00000760), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135B38;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80123870;
                return;
            }
            0x80135B38 => {
                p.cycles += 9;
                p.r[22] = p.r[29].wrapping_add(0x000005C8);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0xF;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80135B5C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x80135B5C => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000005E8);
                p.w32(p.r[29].wrapping_add(0x00000768), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80135B80;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x80135B80 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000608);
                p.w32(p.r[29].wrapping_add(0x00000770), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80135BA0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80135BA0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000628);
                p.w32(p.r[29].wrapping_add(0x00000778), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80135BC0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80135BC0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000648);
                p.w32(p.r[29].wrapping_add(0x00000780), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80135BE0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135be0(p: &mut Psx) {
    match p.pc {
            0x80135BE0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000668);
                p.w32(p.r[29].wrapping_add(0x00000788), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80135C00;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80135C00 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000688);
                p.w32(p.r[29].wrapping_add(0x00000790), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80135C18;
                p.pc = 0x801375CC;
                return;
            }
            0x80135C18 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000698);
                p.w32(p.r[29].wrapping_add(0x00000798), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80135C30;
                p.pc = 0x80137528;
                return;
            }
            0x80135C30 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x000006A8);
                p.w32(p.r[29].wrapping_add(0x000007A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[31] = 0x80135C44;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.pc = 0x801375CC;
                return;
            }
            0x80135C44 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x000006B8);
                p.w32(p.r[29].wrapping_add(0x000007A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[31] = 0x80135C58;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.pc = 0x80137528;
                return;
            }
            0x80135C58 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000006C8);
                p.w32(p.r[29].wrapping_add(0x000007B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80135C70;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137200;
                return;
            }
            0x80135C70 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000006E0);
                p.w32(p.r[29].wrapping_add(0x000007B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x80135C88;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137200;
                return;
            }
            0x80135C88 => {
                p.cycles += 8;
                p.r[20] = p.r[29].wrapping_add(0x000006F8);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135CA8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x80135CA8 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000718);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135CC8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x80135CC8 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135CD4;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50;
                return;
            }
            0x80135CD4 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135CE0;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80135CE0 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135CEC;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80135CEC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80135CF8;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80135CF8 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135D04;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80135D04 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135D10;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80135D10 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135D1C;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80135D1C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135D34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x80135D34 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135D50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135D50 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135D68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x80135D68 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135D84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135d84(p: &mut Psx) {
    match p.pc {
            0x80135D84 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135D9C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x80135D9C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80135DB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135DB8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135DD4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135DD4 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135DEC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x80135DEC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80135E08;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135E08 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135E24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135E24 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135E3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x80135E3C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80135E58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135E58 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135E74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135E74 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135E8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574;
                return;
            }
            0x80135E8C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135EA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135EA8 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135EC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x80135EC0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135EDC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135EDC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135EF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135EF8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135F14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135F14 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135F30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135F30 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135F4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135F4C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135F68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135F68 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135F84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135F84 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135FA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135fa0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80135FA0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135FBC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135FBC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135FD8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135FD8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135FF4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135FF4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136010;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80136010 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013602C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8013602C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136048;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80136048 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80136064 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136080;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80136080 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013609C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8013609C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801360B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801360B8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801360D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801360D4 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000064);
                p.r[31] = 0x801360E4;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x801360E4 => {
                p.cycles += 2;
                p.r[31] = 0x801360EC;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80121FE8;
                return;
            }
            0x801360EC => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000BCC));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0u32 | 0xB;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013611C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x8013611C => {
                p.cycles += 2;
                p.r[31] = 0x80136124;
                p.pc = 0x800D362C;
                return;
            }
            0x80136124 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80136140 } else { 0x8013613C };
            }
            0x8013613C => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80136140;
            }
            0x80136140 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80136164 } else { 0x80136160 };
            }
            0x80136160 => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80136164;
            }
            0x80136164 => {
                p.cycles += 6;
                p.r[5] = p.r[3] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                p.r[31] = 0x8013617C;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013617c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013617C => {
                p.cycles += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E0C));
                                p.r[5] = p.r[2].wrapping_add(0x00000001);
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80136198 } else { 0x80136194 };
            }
            0x80136194 => {
                p.cycles += 1;
                p.r[5] = p.r[2].wrapping_add(0x00000008);
                p.pc = 0x80136198;
            }
            0x80136198 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = ((p.r[5] as i32) >> 3) as u32;
                p.r[31] = 0x801361A8;
                p.r[5] = p.r[5] & 0xFFFF;
                p.pc = 0x80137614;
                return;
            }
            0x801361A8 => {
                p.cycles += 13;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E18));
                p.r[3] = 0x92490000;
                p.r[3] = p.r[3] | 0x2493;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[8] = p.hi;
                p.r[5] = p.r[8].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 2) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[31] = 0x801361DC;
                p.r[5] = p.r[5] & 0xFFFF;
                p.pc = 0x80137614;
                return;
            }
            0x801361DC => {
                p.cycles += 2;
                p.r[31] = 0x801361E4;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            0x801361E4 => {
                p.cycles += 13;
                p.r[6] = 0x80180000;
                p.r[6] = p.r32(p.r[6].wrapping_add(0x00000BCC));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0xB;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[3];
                p.r[31] = 0x80136218;
                p.r[4] = p.r[6].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80136218 => {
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
                p.pc = if b_taken { 0x80136248 } else { 0x80136244 };
            }
            0x80136244 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80136248;
            }
            0x80136248 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80136264;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x80136264 => {
                p.cycles += 14;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000007E4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000007DC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000007D4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000007CC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000007C4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[29] = p.r[29].wrapping_add(0x000007E8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8013629C => {
                p.cycles += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFD58);
                p.w32(p.r[29].wrapping_add(0x00000280), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000303C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0x80130000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDF84);
                p.r[6] = 0x80130000;
                p.r[6] = p.r[6].wrapping_add(0x00003C08);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.w32(p.r[29].wrapping_add(0x000002A4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000002A0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000029C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000298), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000294), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000290), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000028C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000288), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[17]);
                p.r[31] = 0x801362F4;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x801362F4 => {
                p.cycles += 8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFB50);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80136314;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            0x80136314 => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000074);
                p.r[6] = 0x80040000;
                p.r[31] = 0x8013632C;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            0x8013632C => {
                p.cycles += 7;
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2329;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x000068D8);
                p.r[31] = 0x80136348;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x80136348 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFF908);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013635C;
                p.r[7] = 0u32 | 0x168;
                p.pc = 0x80123E1C;
                return;
            }
            0x8013635C => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80136368;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80136368 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80136374;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80136374 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80136380;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80136380 => {
                p.cycles += 7;
                p.r[19] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232A;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x00006A3C);
                p.r[31] = 0x8013639C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x8013639C => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFDB8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801363B0;
                p.r[7] = 0u32 | 0xB0;
                p.pc = 0x80123E1C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801363b0(p: &mut Psx) {
    match p.pc {
            0x801363B0 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x801363BC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x801363BC => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x801363C8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x801363C8 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x801363D4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x801363D4 => {
                p.cycles += 5;
                p.r[3] = p.r[29].wrapping_add(0x000000C0);
                p.w32(p.r[29].wrapping_add(0x00000240), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000240));
                p.r[31] = 0x801363E8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137B8C;
                return;
            }
            0x801363E8 => {
                p.cycles += 4;
                p.r[23] = p.r[29].wrapping_add(0x000000D0);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x801363F8;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137B34;
                return;
            }
            0x801363F8 => {
                p.cycles += 6;
                p.r[20] = p.r[29].wrapping_add(0x000000E0);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136410;
                p.r[7] = 0u32 | 0x7D0;
                p.pc = 0x80123828;
                return;
            }
            0x80136410 => {
                p.cycles += 6;
                p.r[3] = p.r[29].wrapping_add(0x000000F8);
                p.w32(p.r[29].wrapping_add(0x00000248), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80136428;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123870;
                return;
            }
            0x80136428 => {
                p.cycles += 6;
                p.r[3] = p.r[29].wrapping_add(0x00000110);
                p.w32(p.r[29].wrapping_add(0x00000250), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000250));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80136440;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123870;
                return;
            }
            0x80136440 => {
                p.cycles += 6;
                p.r[3] = p.r[29].wrapping_add(0x00000128);
                p.w32(p.r[29].wrapping_add(0x00000258), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000258));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80136458;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80123870;
                return;
            }
            0x80136458 => {
                p.cycles += 9;
                p.r[22] = p.r[29].wrapping_add(0x00000140);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[17] = 0u32 | 0xF;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013647C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20;
                return;
            }
            0x8013647C => {
                p.cycles += 9;
                p.r[3] = p.r[29].wrapping_add(0x00000160);
                p.w32(p.r[29].wrapping_add(0x00000260), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000260));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801364A0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20;
                return;
            }
            0x801364A0 => {
                p.cycles += 7;
                p.r[30] = p.r[29].wrapping_add(0x00000180);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801364BC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801364BC => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001A0);
                p.w32(p.r[29].wrapping_add(0x00000268), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x801364DC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801364DC => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001C0);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801364FC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801364FC => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001E0);
                p.w32(p.r[29].wrapping_add(0x00000278), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x8013651C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x8013651C => {
                p.cycles += 8;
                p.r[21] = p.r[29].wrapping_add(0x00000200);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013653C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x8013653C => {
                p.cycles += 8;
                p.r[17] = p.r[29].wrapping_add(0x00000220);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013655C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x8013655C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80136568;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50;
                return;
            }
            0x80136568 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80136574;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80136574 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80136580;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80136580(p: &mut Psx) {
    match p.pc {
            0x80136580 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136598;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x80136598 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801365B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801365B0 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801365C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x801365C8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000240));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801365E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x801365E4 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801365FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x801365FC => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80136614;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x80136614 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136630;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x80136630 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136648;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80136648 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80136660;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x80136660 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013667C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8013667C => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136694;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80136694 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801366AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x801366AC => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000250));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801366C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x801366C8 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801366E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x801366E0 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801366F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x801366F8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000258));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136714;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x80136714 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013672C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574;
                return;
            }
            0x8013672C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000260));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136748;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x80136748 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136760;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x80136760 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136778;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80136778(p: &mut Psx) {
    match p.pc {
            0x80136778 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136790;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x80136790 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801367AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x801367AC => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801367C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x801367C8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801367E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x801367E4 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136800;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x80136800 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013681C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x8013681C => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136834;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.pc = 0x80122574;
                return;
            }
            0x80136834 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136850;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x80136850 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136868;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.pc = 0x80122574;
                return;
            }
            0x80136868 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000258));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80136884;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574;
                return;
            }
            0x80136884 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x0000008C);
                p.r[31] = 0x80136894;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x80136894 => {
                p.cycles += 2;
                p.r[31] = 0x8013689C;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80121FE8;
                return;
            }
            0x8013689C => {
                p.cycles += 2;
                p.r[31] = 0x801368A4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            0x801368A4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000002A4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000002A0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000029C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000298));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000294));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000290));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000028C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000288));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[29] = p.r[29].wrapping_add(0x000002A8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801368D8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0u32 | 0x1B;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x801368EC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x800D3464;
                return;
            }
            0x801368EC => {
                p.cycles += 2;
                p.r[31] = 0x801368F4;
                p.pc = 0x800D34C0;
                return;
            }
            0x801368F4 => {
                p.cycles += 2;
                p.r[31] = 0x801368FC;
                p.pc = 0x800D34E8;
                return;
            }
            0x801368FC => {
                p.cycles += 10;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x000000A0);
                p.r[6] = 0u32 | 0x4E5;
                p.r[7] = 0u32 | 0x1;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFD024);
                p.r[31] = 0x80136924;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8012B898;
                return;
            }
            0x80136924 => {
                p.cycles += 2;
                p.r[31] = 0x8013692C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8013692C => {
                p.cycles += 2;
                p.r[31] = 0x80136934;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80136934(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80136934 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x140;
                p.r[31] = 0x80136948;
                p.r[7] = 0u32 | 0xF0;
                p.pc = 0x80121BE4;
                return;
            }
            0x80136948 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136954;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80121D38;
                return;
            }
            0x80136954 => {
                p.cycles += 2;
                p.r[31] = 0x8013695C;
                p.pc = 0x80121BAC;
                return;
            }
            0x8013695C => {
                p.cycles += 4;
                p.r[16] = 0x80180000;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000E18));
                p.r[31] = 0x8013696C;
                p.pc = 0x800D362C;
                return;
            }
            0x8013696C => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80136988 } else { 0x80136984 };
            }
            0x80136984 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80136988;
            }
            0x80136988 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801369AC } else { 0x801369A8 };
            }
            0x801369A8 => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801369AC;
            }
            0x801369AC => {
                p.cycles += 7;
                p.r[4] = 0u32 | 0x1B;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[31] = 0x801369C8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x801369C8 => {
                p.cycles += 2;
                p.r[31] = 0x801369D0;
                p.pc = 0x800D34C0;
                return;
            }
            0x801369D0 => {
                p.cycles += 2;
                p.r[31] = 0x801369D8;
                p.pc = 0x800D34E8;
                return;
            }
            0x801369D8 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801369F4 } else { 0x801369F0 };
            }
            0x801369F0 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x801369F4;
            }
            0x801369F4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[4]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80136A18 } else { 0x80136A14 };
            }
            0x80136A14 => {
                p.cycles += 1;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80136A18;
            }
            0x80136A18 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0x0000629C);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80136A3C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000E18));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x80136A5C;
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.pc = 0x800D362C;
                return;
            }
            0x80136A5C => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80136A78 } else { 0x80136A74 };
            }
            0x80136A74 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80136A78;
            }
            0x80136A78 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80136A9C } else { 0x80136A98 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136a98(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80136A98 => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80136A9C;
            }
            0x80136A9C => {
                p.cycles += 7;
                p.r[4] = 0u32 | 0x1B;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[31] = 0x80136AB8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80136AB8 => {
                p.cycles += 2;
                p.r[31] = 0x80136AC0;
                p.pc = 0x800D34C0;
                return;
            }
            0x80136AC0 => {
                p.cycles += 2;
                p.r[31] = 0x80136AC8;
                p.pc = 0x800D34E8;
                return;
            }
            0x80136AC8 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80136AE4 } else { 0x80136AE0 };
            }
            0x80136AE0 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80136AE4;
            }
            0x80136AE4 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[4]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80136B08 } else { 0x80136B04 };
            }
            0x80136B04 => {
                p.cycles += 1;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80136B08;
            }
            0x80136B08 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[16] = 0u32 | 0x1;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80136B18;
            }
            0x80136B18 => {
                p.cycles += 6;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x000000B8);
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0x000000C4);
                p.r[31] = 0x80136B30;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801388B8;
                return;
            }
            0x80136B30 => {
                p.cycles += 2;
                p.r[31] = 0x80136B38;
                p.pc = 0x80121BAC;
                return;
            }
            0x80136B38 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80136B44;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C64;
                return;
            }
            0x80136B44 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0x80040000;
                p.r[5] = p.r[5] | 0x8270;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136B5C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x80136B5C => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136B68;
                p.r[5] = 0u32 | 0x168;
                p.pc = 0x801290CC;
                return;
            }
            0x80136B68 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80136B80 } else { 0x80136B70 };
            }
            0x80136B70 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80136B18 } else { 0x80136B80 };
                if p.cycles >= p.next_event { return; }
            }
            0x80136B80 => {
                p.cycles += 4;
                p.r[3] = 0x80130000;
                p.r[3] = p.r[3].wrapping_add(0x0000629C);
                let b_taken = p.r[17] == p.r[3];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80136B98 } else { 0x80136B90 };
            }
            0x80136B90 => {
                p.cycles += 2;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFDF84);
                p.pc = 0x80136B98;
            }
            0x80136B98 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80136BB0 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80136BCC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801414CC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136bcc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80136BCC => {
                p.cycles += 2;
                p.r[31] = 0x80136BD4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80136BD4 => {
                p.cycles += 4;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[31] = 0x80136BE4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012BE5C;
                return;
            }
            0x80136BE4 => {
                p.cycles += 4;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80136BF4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x80136BF4 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80136C14 } else { 0x80136C00 };
            }
            0x80136C00 => {
                p.cycles += 2;
                p.r[31] = 0x80136C08;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x80136C08 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80136C18 } else { 0x80136C14 };
            }
            0x80136C14 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x80136C18;
            }
            0x80136C18 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80136D74 } else { 0x80136C20 };
                if b_taken { return; }
            }
            0x80136C20 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                p.pc = if b_taken { 0x80136C38 } else { 0x80136C28 };
            }
            0x80136C28 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80136C50 } else { 0x80136C30 };
            }
            0x80136C30 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80136C54 } else { 0x80136C38 };
            }
            0x80136C38 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80136C48;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137814;
                return;
            }
            0x80136C48 => {
                p.cycles += 2;
                p.pc = 0x80136D74;
                return;
            }
            0x80136C50 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x80136C54;
            }
            0x80136C54 => {
                p.cycles += 4;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[31] = 0x80136C64;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x80136C64 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80136C80 } else { 0x80136C70 };
            }
            0x80136C70 => {
                p.cycles += 2;
                p.r[31] = 0x80136C78;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801377D8;
                return;
            }
            0x80136C78 => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.pc = 0x80136C80;
            }
            0x80136C80 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x80136CA8 } else { 0x80136C88 };
                if b_taken { return; }
            }
            0x80136C88 => {
                p.cycles += 2;
                p.r[31] = 0x80136C90;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136c90(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80136C90 => {
                p.cycles += 2;
                p.r[31] = 0x80136C98;
                p.pc = 0x80121BAC;
                return;
            }
            0x80136C98 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000000D4);
                p.pc = 0x80136D48;
            }
            0x80136CA8 => {
                p.cycles += 2;
                p.r[31] = 0x80136CB0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x80136CB0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80136D0C } else { 0x80136CBC };
            }
            0x80136CBC => {
                p.cycles += 2;
                p.r[31] = 0x80136CC4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x80136CC4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80136CD0;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.pc = 0x80137814;
                return;
            }
            0x80136CD0 => {
                p.cycles += 2;
                p.r[31] = 0x80136CD8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x80136CD8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80136CE4;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8012AFE8;
                return;
            }
            0x80136CE4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80136CF0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            0x80136CF0 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80136CFC;
                p.r[5] = p.r[16].wrapping_sub(p.r[2]);
                p.pc = 0x80137918;
                return;
            }
            0x80136CFC => {
                p.cycles += 4;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0x000034C0);
                p.pc = 0x80136D7C;
                return;
            }
            0x80136D0C => {
                p.cycles += 2;
                p.r[31] = 0x80136D14;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x80136D14 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80136D30 } else { 0x80136D20 };
            }
            0x80136D20 => {
                p.cycles += 4;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0x00006D98);
                p.pc = 0x80136D7C;
                return;
            }
            0x80136D30 => {
                p.cycles += 2;
                p.r[31] = 0x80136D38;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80136D38 => {
                p.cycles += 2;
                p.r[31] = 0x80136D40;
                p.pc = 0x80121BAC;
                return;
            }
            0x80136D40 => {
                p.cycles += 2;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x000000E8);
                p.pc = 0x80136D48;
            }
            0x80136D48 => {
                p.cycles += 2;
                p.r[31] = 0x80136D50;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C64;
                return;
            }
            0x80136D50 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0x80040000;
                p.r[5] = p.r[5] | 0x8270;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136D68;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x80136D68 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x12C;
                p.r[31] = 0x80136D74;
                p.r[5] = 0u32 | 0x258;
                p.pc = 0x801290CC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136d74(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80136D74 => {
                p.cycles += 2;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFDF84);
                p.pc = 0x80136D7C;
            }
            0x80136D7C => {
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
            0x80136D98 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = 0x80160000;
                p.r[19] = p.r[19].wrapping_add(0x0000475C);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x80136DBC;
            }
            0x80136DBC => {
                p.cycles += 2;
                p.r[31] = 0x80136DC4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            0x80136DC4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80136EAC } else { 0x80136DD0 };
            }
            0x80136DD0 => {
                p.cycles += 2;
                p.r[31] = 0x80136DD8;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8013788C;
                return;
            }
            0x80136DD8 => {
                p.cycles += 8;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[17] = p.r[2] << 1;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.r[31] = 0x80136DF8;
                p.r[17] = p.r[17] << 2;
                p.pc = 0x8013788C;
                return;
            }
            0x80136DF8 => {
                p.cycles += 8;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[16] = p.r[2] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[31] = 0x80136E18;
                p.r[16] = p.r[16] << 2;
                p.pc = 0x8013788C;
                return;
            }
            0x80136E18 => {
                p.cycles += 19;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000048C4));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048C8));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x000048CC));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFB82C);
                p.r[31] = 0x80136E64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8012B898;
                return;
            }
            0x80136E64 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80136E70;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8013788C;
                return;
            }
            0x80136E70 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80136EA4 } else { 0x80136E84 };
            }
            0x80136E84 => {
                p.cycles += 8;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFD024);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0x00000240);
                p.r[6] = 0u32 | 0x76;
                p.r[31] = 0x80136EA4;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x8012B898;
                return;
            }
            0x80136EA4 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80136DBC;
                if p.cycles >= p.next_event { return; }
            }
            0x80136EAC => {
                p.cycles += 2;
                p.r[31] = 0x80136EB4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80136EB4 => {
                p.cycles += 2;
                p.r[31] = 0x80136EBC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80136EBC => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x140;
                p.r[31] = 0x80136ED0;
                p.r[7] = 0u32 | 0xF0;
                p.pc = 0x80121BE4;
                return;
            }
            0x80136ED0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80136EDC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80121D38;
                return;
            }
            0x80136EDC => {
                p.cycles += 2;
                p.r[31] = 0x80136EE4;
                p.pc = 0x80121BAC;
                return;
            }
            0x80136EE4 => {
                p.cycles += 10;
                p.r[2] = 0x80130000;
                p.r[2] = p.r[2].wrapping_add(0x00006A3C);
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
            0x80136F0C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80136F28;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8012DD74;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

