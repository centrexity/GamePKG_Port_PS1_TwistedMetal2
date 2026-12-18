// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80129138 {
        if v_pc >= 0x801287F4 && v_pc <= 0x80128940 { f_801287f4(p); return; }
        if v_pc >= 0x80128948 && v_pc <= 0x80128AA8 { f_80128948(p); return; }
        if v_pc >= 0x80128AC8 && v_pc <= 0x80128B98 { f_80128ac8(p); return; }
        if v_pc >= 0x80128BA0 && v_pc <= 0x80128C94 { f_80128ba0(p); return; }
        if v_pc >= 0x80128C9C && v_pc <= 0x80128D48 { f_80128c9c(p); return; }
        if v_pc >= 0x80128D50 && v_pc <= 0x80128E34 { f_80128d50(p); return; }
        if v_pc >= 0x80128E50 && v_pc <= 0x80128FC4 { f_80128e50(p); return; }
        if v_pc >= 0x80128FE0 && v_pc <= 0x80129130 { f_80128fe0(p); return; }
    } else {
        if v_pc >= 0x80129138 && v_pc <= 0x8012922C { f_80129138(p); return; }
        if v_pc >= 0x80129234 && v_pc <= 0x80129384 { f_80129234(p); return; }
        if v_pc >= 0x80129398 && v_pc <= 0x801294F8 { f_80129398(p); return; }
        if v_pc >= 0x80129500 && v_pc <= 0x8012967C { f_80129500(p); return; }
        if v_pc >= 0x80129680 && v_pc <= 0x80129774 { f_80129680(p); return; }
        if v_pc >= 0x8012977C && v_pc <= 0x80129884 { f_8012977c(p); return; }
        if v_pc >= 0x801298C8 && v_pc <= 0x801299E4 { f_801298c8(p); return; }
        if v_pc >= 0x801299EC && v_pc <= 0x80129AC4 { f_801299ec(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801287f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801287F4 => {
                p.cycles += 2;
                p.pc = 0x80128834;
            }
            0x801287FC => {
                p.cycles += 2;
                p.r[31] = 0x80128804;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D38FC;
                return;
            }
            0x80128804 => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0x00000644);
                p.pc = 0x80128828;
            }
            0x8012880C => {
                p.cycles += 2;
                p.r[31] = 0x80128814;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D38E4;
                return;
            }
            0x80128814 => {
                p.cycles += 2;
                p.r[4] = p.r[16].wrapping_add(0x0000061C);
                p.pc = 0x80128828;
            }
            0x8012881C => {
                p.cycles += 2;
                p.r[31] = 0x80128824;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D38CC;
                return;
            }
            0x80128824 => {
                p.cycles += 1;
                p.r[4] = p.r[16].wrapping_add(0x00000680);
                p.pc = 0x80128828;
            }
            0x80128828 => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80128834;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8015E780;
                return;
            }
            0x80128834 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128848 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80128868;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D3908;
                return;
            }
            0x80128868 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0x00000658);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80128878;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8015E780;
                return;
            }
            0x80128878 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128890 => {
                p.cycles += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000040DC));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                let b_taken = p.r[3] == 0u32;
                p.r[21] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x80128980 } else { 0x801288EC };
                if b_taken { return; }
            }
            0x801288EC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80128980 } else { 0x801288F8 };
                if b_taken { return; }
            }
            0x801288F8 => {
                p.cycles += 2;
                p.r[31] = 0x80128900;
                p.pc = 0x8015F194;
                return;
            }
            0x80128900 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x80128980 } else { 0x8012890C };
                if b_taken { return; }
            }
            0x8012890C => {
                p.cycles += 2;
                let b_taken = p.r[19] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012892C } else { 0x80128914 };
            }
            0x80128914 => {
                p.cycles += 6;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x000040DC);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80128940;
            }
            0x8012892C => {
                p.cycles += 5;
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x000040DC);
                p.r[5] = p.r[17].wrapping_add(p.r[5]);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80128940;
            }
            0x80128940 => {
                p.cycles += 2;
                p.r[31] = 0x80128948;
                p.pc = 0x8015F378;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128948(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128948 => {
                p.cycles += 11;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[23]);
                p.r[4] = p.r[18] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[18]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(0x000000CC);
                p.r[4] = p.r[22].wrapping_add(p.r[4]);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80128974;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.pc = 0x8015E57C;
                return;
            }
            0x80128974 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80128980;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800D3744;
                return;
            }
            0x80128980 => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801289B0 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[7] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[16] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[4] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000040DC));
                                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80128A08 } else { 0x801289E8 };
            }
            0x801289E8 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = p.r[4].wrapping_add(0x000000CC);
                p.pc = if b_taken { 0x80128A08 } else { 0x801289F0 };
            }
            0x801289F0 => {
                p.cycles += 3;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                p.r[31] = 0x801289FC;
                p.r[5] = p.r[7].wrapping_add(0u32);
                p.pc = 0x8015E780;
                return;
            }
            0x801289FC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80128A08;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D3744;
                return;
            }
            0x80128A08 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128A1C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0xCC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = 0x80128A3C;
            }
            0x80128A3C => {
                p.cycles += 2;
                p.r[31] = 0x80128A44;
                p.r[4] = p.r[18].wrapping_add(p.r[16]);
                p.pc = 0x8015E82C;
                return;
            }
            0x80128A44 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 67 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x80128A3C } else { 0x80128A54 };
                if p.cycles >= p.next_event { return; }
            }
            0x80128A54 => {
                p.cycles += 2;
                p.r[31] = 0x80128A5C;
                p.r[4] = p.r[18].wrapping_add(0x00000608);
                p.pc = 0x8015E82C;
                return;
            }
            0x80128A5C => {
                p.cycles += 2;
                p.r[31] = 0x80128A64;
                p.r[4] = p.r[18].wrapping_add(0x0000061C);
                p.pc = 0x8015E82C;
                return;
            }
            0x80128A64 => {
                p.cycles += 2;
                p.r[31] = 0x80128A6C;
                p.r[4] = p.r[18].wrapping_add(0x00000630);
                p.pc = 0x8015E82C;
                return;
            }
            0x80128A6C => {
                p.cycles += 2;
                p.r[31] = 0x80128A74;
                p.r[4] = p.r[18].wrapping_add(0x00000644);
                p.pc = 0x8015E82C;
                return;
            }
            0x80128A74 => {
                p.cycles += 2;
                p.r[31] = 0x80128A7C;
                p.r[4] = p.r[18].wrapping_add(0x00000658);
                p.pc = 0x8015E82C;
                return;
            }
            0x80128A7C => {
                p.cycles += 2;
                p.r[31] = 0x80128A84;
                p.r[4] = p.r[18].wrapping_add(0x00000680);
                p.pc = 0x8015E82C;
                return;
            }
            0x80128A84 => {
                p.cycles += 2;
                p.r[31] = 0x80128A8C;
                p.r[4] = p.r[18].wrapping_add(0x0000066C);
                p.pc = 0x8015E82C;
                return;
            }
            0x80128A8C => {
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
            0x80128AA8 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32 | 0xCC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.pc = 0x80128AC8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128ac8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128AC8 => {
                p.cycles += 2;
                p.r[31] = 0x80128AD0;
                p.r[4] = p.r[18].wrapping_add(p.r[16]);
                p.pc = 0x8015E17C;
                return;
            }
            0x80128AD0 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 67 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x80128AC8 } else { 0x80128AE0 };
                if p.cycles >= p.next_event { return; }
            }
            0x80128AE0 => {
                p.cycles += 2;
                p.r[31] = 0x80128AE8;
                p.r[4] = p.r[18].wrapping_add(0x00000608);
                p.pc = 0x8015E17C;
                return;
            }
            0x80128AE8 => {
                p.cycles += 2;
                p.r[31] = 0x80128AF0;
                p.r[4] = p.r[18].wrapping_add(0x0000061C);
                p.pc = 0x8015E17C;
                return;
            }
            0x80128AF0 => {
                p.cycles += 2;
                p.r[31] = 0x80128AF8;
                p.r[4] = p.r[18].wrapping_add(0x00000630);
                p.pc = 0x8015E17C;
                return;
            }
            0x80128AF8 => {
                p.cycles += 2;
                p.r[31] = 0x80128B00;
                p.r[4] = p.r[18].wrapping_add(0x00000644);
                p.pc = 0x8015E17C;
                return;
            }
            0x80128B00 => {
                p.cycles += 2;
                p.r[31] = 0x80128B08;
                p.r[4] = p.r[18].wrapping_add(0x00000658);
                p.pc = 0x8015E17C;
                return;
            }
            0x80128B08 => {
                p.cycles += 2;
                p.r[31] = 0x80128B10;
                p.r[4] = p.r[18].wrapping_add(0x0000066C);
                p.pc = 0x8015E17C;
                return;
            }
            0x80128B10 => {
                p.cycles += 2;
                p.r[31] = 0x80128B18;
                p.r[4] = p.r[18].wrapping_add(0x00000680);
                p.pc = 0x8015E17C;
                return;
            }
            0x80128B18 => {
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
            0x80128B34 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80128B44;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014102C;
                return;
            }
            0x80128B44 => {
                p.cycles += 2;
                p.r[31] = 0x80128B4C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014129C;
                return;
            }
            0x80128B4C => {
                p.cycles += 2;
                p.r[31] = 0x80128B54;
                p.pc = 0x8013FBC4;
                return;
            }
            0x80128B54 => {
                p.cycles += 2;
                p.r[31] = 0x80128B5C;
                p.pc = 0x8015510C;
                return;
            }
            0x80128B5C => {
                p.cycles += 2;
                p.r[31] = 0x80128B64;
                p.pc = 0x80150B40;
                return;
            }
            0x80128B64 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128B74 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80128B88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80145DE8;
                return;
            }
            0x80128B88 => {
                p.cycles += 2;
                p.r[31] = 0x80128B90;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80141430;
                return;
            }
            0x80128B90 => {
                p.cycles += 2;
                p.r[31] = 0x80128B98;
                p.pc = 0x801452F0;
                return;
            }
            0x80128B98 => {
                p.cycles += 2;
                p.r[31] = 0x80128BA0;
                p.pc = 0x80128B34;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128ba0(p: &mut Psx) {
    match p.pc {
            0x80128BA0 => {
                p.cycles += 2;
                p.r[31] = 0x80128BA8;
                p.pc = 0x800D1A64;
                return;
            }
            0x80128BA8 => {
                p.cycles += 2;
                p.r[31] = 0x80128BB0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D1A74;
                return;
            }
            0x80128BB0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80128BBC;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DAA4;
                return;
            }
            0x80128BBC => {
                p.cycles += 2;
                p.r[31] = 0x80128BC4;
                p.pc = 0x8016069C;
                return;
            }
            0x80128BC4 => {
                p.cycles += 2;
                p.r[31] = 0x80128BCC;
                p.pc = 0x8015F0EC;
                return;
            }
            0x80128BCC => {
                p.cycles += 2;
                p.r[31] = 0x80128BD4;
                p.pc = 0x80156D08;
                return;
            }
            0x80128BD4 => {
                p.cycles += 2;
                p.r[31] = 0x80128BDC;
                p.pc = 0x8015DB68;
                return;
            }
            0x80128BDC => {
                p.cycles += 2;
                p.r[31] = 0x80128BE4;
                p.pc = 0x8015E8EC;
                return;
            }
            0x80128BE4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x80128BF0;
                p.pc = 0x801281EC;
                return;
            }
            0x80128BF0 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80128C18;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80128C18 => {
                p.cycles += 2;
                p.r[31] = 0x80128C20;
                p.pc = 0x80113F30;
                return;
            }
            0x80128C20 => {
                p.cycles += 2;
                p.r[31] = 0x80128C28;
                p.pc = 0x80121B30;
                return;
            }
            0x80128C28 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x140;
                p.r[31] = 0x80128C3C;
                p.r[7] = 0u32 | 0xF0;
                p.pc = 0x80121BE4;
                return;
            }
            0x80128C3C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x140;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x140;
                p.r[31] = 0x80128C50;
                p.r[7] = 0u32 | 0xF0;
                p.pc = 0x80121BE4;
                return;
            }
            0x80128C50 => {
                p.cycles += 2;
                p.r[31] = 0x80128C58;
                p.pc = 0x80121BAC;
                return;
            }
            0x80128C58 => {
                p.cycles += 2;
                p.r[31] = 0x80128C60;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80141430;
                return;
            }
            0x80128C60 => {
                p.cycles += 2;
                p.r[31] = 0x80128C68;
                p.pc = 0x800D1A84;
                return;
            }
            0x80128C68 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128C7C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF638);
                p.r[31] = 0x80128C94;
                p.r[4] = 0x80010000;
                p.pc = 0x8014DA30;
                return;
            }
            0x80128C94 => {
                p.cycles += 2;
                p.r[31] = 0x80128C9C;
                p.r[4] = 0x80010000;
                p.pc = 0x801283F8;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80128c9c(p: &mut Psx) {
    match p.pc {
            0x80128C9C => {
                p.cycles += 2;
                p.r[31] = 0x80128CA4;
                p.pc = 0x801539DC;
                return;
            }
            0x80128CA4 => {
                p.cycles += 2;
                p.r[31] = 0x80128CAC;
                p.pc = 0x801495C0;
                return;
            }
            0x80128CAC => {
                p.cycles += 2;
                p.r[31] = 0x80128CB4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D1B94;
                return;
            }
            0x80128CB4 => {
                p.cycles += 2;
                p.r[31] = 0x80128CBC;
                p.pc = 0x8015580C;
                return;
            }
            0x80128CBC => {
                p.cycles += 2;
                p.r[31] = 0x80128CC4;
                p.pc = 0x8015155C;
                return;
            }
            0x80128CC4 => {
                p.cycles += 2;
                p.r[31] = 0x80128CCC;
                p.pc = 0x80119698;
                return;
            }
            0x80128CCC => {
                p.cycles += 2;
                p.r[31] = 0x80128CD4;
                p.pc = 0x801215EC;
                return;
            }
            0x80128CD4 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128CE4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80128CF8;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80119848;
                return;
            }
            0x80128CF8 => {
                p.cycles += 2;
                p.r[31] = 0x80128D00;
                p.pc = 0x80114380;
                return;
            }
            0x80128D00 => {
                p.cycles += 2;
                p.r[31] = 0x80128D08;
                p.pc = 0x80124A00;
                return;
            }
            0x80128D08 => {
                p.cycles += 2;
                p.r[31] = 0x80128D10;
                p.pc = 0x801495C0;
                return;
            }
            0x80128D10 => {
                p.cycles += 2;
                p.r[31] = 0x80128D18;
                p.pc = 0x8014B328;
                return;
            }
            0x80128D18 => {
                p.cycles += 2;
                p.r[31] = 0x80128D20;
                p.pc = 0x801515C8;
                return;
            }
            0x80128D20 => {
                p.cycles += 2;
                p.r[31] = 0x80128D28;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D1B94;
                return;
            }
            0x80128D28 => {
                p.cycles += 2;
                p.r[31] = 0x80128D30;
                p.pc = 0x8015580C;
                return;
            }
            0x80128D30 => {
                p.cycles += 2;
                p.r[31] = 0x80128D38;
                p.pc = 0x80148660;
                return;
            }
            0x80128D38 => {
                p.cycles += 2;
                p.r[31] = 0x80128D40;
                p.pc = 0x8010AE04;
                return;
            }
            0x80128D40 => {
                p.cycles += 2;
                p.r[31] = 0x80128D48;
                p.pc = 0x80124EF8;
                return;
            }
            0x80128D48 => {
                p.cycles += 2;
                p.r[31] = 0x80128D50;
                p.pc = 0x80125844;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80128d50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128D50 => {
                p.cycles += 2;
                p.r[31] = 0x80128D58;
                p.pc = 0x801539DC;
                return;
            }
            0x80128D58 => {
                p.cycles += 2;
                p.r[31] = 0x80128D60;
                p.pc = 0x800D3198;
                return;
            }
            0x80128D60 => {
                p.cycles += 2;
                p.r[31] = 0x80128D68;
                p.pc = 0x80114E08;
                return;
            }
            0x80128D68 => {
                p.cycles += 2;
                p.r[31] = 0x80128D70;
                p.pc = 0x80108F70;
                return;
            }
            0x80128D70 => {
                p.cycles += 2;
                p.r[31] = 0x80128D78;
                p.pc = 0x800D42E0;
                return;
            }
            0x80128D78 => {
                p.cycles += 2;
                p.r[31] = 0x80128D80;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D1C70;
                return;
            }
            0x80128D80 => {
                p.cycles += 2;
                p.r[31] = 0x80128D88;
                p.pc = 0x800D7A28;
                return;
            }
            0x80128D88 => {
                p.cycles += 2;
                p.r[31] = 0x80128D90;
                p.pc = 0x80112820;
                return;
            }
            0x80128D90 => {
                p.cycles += 2;
                p.r[31] = 0x80128D98;
                p.pc = 0x800D90C0;
                return;
            }
            0x80128D98 => {
                p.cycles += 2;
                p.r[31] = 0x80128DA0;
                p.pc = 0x800D87F0;
                return;
            }
            0x80128DA0 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128DB4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80128DC8;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x8011A024;
                return;
            }
            0x80128DC8 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80128DD8;
                p.pc = 0x8012CC04;
                return;
            }
            0x80128DD8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80128DFC } else { 0x80128DE0 };
            }
            0x80128DE0 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0u32 | 0xA;
                p.pc = 0x80128EB0;
                return;
            }
            0x80128DFC => {
                p.cycles += 2;
                p.r[31] = 0x80128E04;
                p.pc = 0x800D3844;
                return;
            }
            0x80128E04 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA;
                p.pc = if b_taken { 0x80128E2C } else { 0x80128E10 };
            }
            0x80128E10 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0u32 | 0xB;
                p.pc = 0x80128EB0;
                return;
            }
            0x80128E2C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0xB;
                p.pc = if b_taken { 0x80128E50 } else { 0x80128E34 };
                if b_taken { return; }
            }
            0x80128E34 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0u32 | 0x8;
                p.pc = 0x80128EB0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128e50(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128E50 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0u32 | 0xC;
                p.pc = if b_taken { 0x80128E74 } else { 0x80128E58 };
            }
            0x80128E58 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80128EB0;
            }
            0x80128E74 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x80128E98 } else { 0x80128E7C };
            }
            0x80128E7C => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0u32 | 0x6;
                p.pc = 0x80128EB0;
            }
            0x80128E98 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x80128EB0;
            }
            0x80128EB0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80128EC4;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80128EC4 => {
                p.cycles += 2;
                p.r[31] = 0x80128ECC;
                p.pc = 0x800D362C;
                return;
            }
            0x80128ECC => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80128EE8 } else { 0x80128EE4 };
            }
            0x80128EE4 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80128EE8;
            }
            0x80128EE8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[3]);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[6] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80128F0C } else { 0x80128F08 };
            }
            0x80128F08 => {
                p.cycles += 1;
                p.r[5] = p.r[6].wrapping_add(0u32);
                p.pc = 0x80128F0C;
            }
            0x80128F0C => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80128F28;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x80128F28 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128F3C => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80128F4C;
                p.pc = 0x800D3860;
                return;
            }
            0x80128F4C => {
                p.cycles += 2;
                p.r[31] = 0x80128F54;
                p.pc = 0x8011A248;
                return;
            }
            0x80128F54 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80128F64 => {
                p.cycles += 12;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0x2;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80128F94;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80128F94 => {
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
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80128FC4 } else { 0x80128FC0 };
            }
            0x80128FC0 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80128FC4;
            }
            0x80128FC4 => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[6] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[6]);
                p.r[31] = 0x80128FE0;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80128fe0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80128FE0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x80128FEC;
                p.pc = 0x801605B4;
                return;
            }
            0x80128FEC => {
                p.cycles += 2;
                p.r[31] = 0x80128FF4;
                p.pc = 0x800D3860;
                return;
            }
            0x80128FF4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x80129000;
                p.pc = 0x8016016C;
                return;
            }
            0x80129000 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80129010 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.r[31] = 0x80129030;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.pc = 0x801414CC;
                return;
            }
            0x80129030 => {
                p.cycles += 8;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00000BD0);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00000BD8);
                p.r[31] = 0x80129050;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801388B8;
                return;
            }
            0x80129050 => {
                p.cycles += 7;
                p.r[17] = p.r[29].wrapping_add(0x00000038);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x00000BDC);
                p.r[31] = 0x8012906C;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801388B8;
                return;
            }
            0x8012906C => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012907C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x8012907C => {
                p.cycles += 4;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[31] = 0x8012908C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121A2C;
                return;
            }
            0x8012908C => {
                p.cycles += 5;
                p.r[4] = 0x80010000;
                p.r[4] = p.r[4] | 0x9C40;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801290A0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8014DA30;
                return;
            }
            0x801290A0 => {
                p.cycles += 2;
                p.r[31] = 0x801290A8;
                p.pc = 0x800D3198;
                return;
            }
            0x801290A8 => {
                p.cycles += 2;
                p.r[31] = 0x801290B0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D1C70;
                return;
            }
            0x801290B0 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801290CC => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80129104;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.pc = 0x8012CC04;
                return;
            }
            0x80129104 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80129124 } else { 0x80129110 };
            }
            0x80129110 => {
                p.cycles += 2;
                p.r[31] = 0x80129118;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012CC04;
                return;
            }
            0x80129118 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.r[16] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80129128 } else { 0x80129124 };
            }
            0x80129124 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129128;
            }
            0x80129128 => {
                p.cycles += 2;
                p.r[31] = 0x80129130;
                p.pc = 0x80150C7C;
                return;
            }
            0x80129130 => {
                p.cycles += 2;
                p.r[2] = p.r[16] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x80129138;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129138(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80129138 => {
                p.cycles += 2;
                p.r[31] = 0x80129140;
                p.pc = 0x80150E00;
                return;
            }
            0x80129140 => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) < 0;
                p.pc = if b_taken { 0x80129150 } else { 0x80129148 };
            }
            0x80129148 => {
                p.cycles += 2;
                p.r[31] = 0x80129150;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80129150 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80129138 } else { 0x80129160 };
                if p.cycles >= p.next_event { return; }
            }
            0x80129160 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x9;
                p.r[31] = 0x8012916C;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x8012916C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x8;
                p.pc = if b_taken { 0x8012918C } else { 0x80129178 };
            }
            0x80129178 => {
                p.cycles += 2;
                p.r[31] = 0x80129180;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x80129180 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80129190 } else { 0x8012918C };
            }
            0x8012918C => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x80129190;
            }
            0x80129190 => {
                p.cycles += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801291A8 } else { 0x80129198 };
            }
            0x80129198 => {
                p.cycles += 2;
                let b_taken = (p.r[19] as i32) < 0;
                p.r[2] = if (p.r[19] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x80129138 } else { 0x801291A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801291A0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80129138 } else { 0x801291A8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801291A8 => {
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
            0x801291CC => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80129200;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012CC04;
                return;
            }
            0x80129200 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80129220 } else { 0x8012920C };
            }
            0x8012920C => {
                p.cycles += 2;
                p.r[31] = 0x80129214;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8012CC04;
                return;
            }
            0x80129214 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.r[17] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80129224 } else { 0x80129220 };
            }
            0x80129220 => {
                p.cycles += 1;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129224;
            }
            0x80129224 => {
                p.cycles += 2;
                p.r[31] = 0x8012922C;
                p.r[17] = p.r[17] << 16;
                p.pc = 0x80150C7C;
                return;
            }
            0x8012922C => {
                p.cycles += 2;
                p.r[31] = 0x80129234;
                p.pc = 0x80150E00;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129234(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80129234 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) < 0;
                p.pc = if b_taken { 0x80129244 } else { 0x8012923C };
            }
            0x8012923C => {
                p.cycles += 2;
                p.r[31] = 0x80129244;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80129244 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8012922C } else { 0x80129254 };
                if b_taken { return; }
            }
            0x80129254 => {
                p.cycles += 2;
                p.r[31] = 0x8012925C;
                p.r[4] = ((p.r[17] as i32) >> 16) as u32;
                p.pc = 0x80150CD8;
                return;
            }
            0x8012925C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80129280 } else { 0x80129268 };
            }
            0x80129268 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) < 0;
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8012922C } else { 0x80129270 };
                if b_taken { return; }
            }
            0x80129270 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8012922C } else { 0x80129278 };
                if b_taken { return; }
            }
            0x80129278 => {
                p.cycles += 2;
                p.pc = 0x80129284;
            }
            0x80129280 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80129284;
            }
            0x80129284 => {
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
            0x801292A4 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x801292C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8012CB90;
                return;
            }
            0x801292C8 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801292D8;
                p.r[18] = p.r[2] & 0xFFFF;
                p.pc = 0x8012CBD4;
                return;
            }
            0x801292D8 => {
                p.cycles += 5;
                p.r[16] = p.r[2] << 24;
                p.r[16] = ((p.r[16] as i32) >> 24) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801292EC;
                p.r[16] = p.r[16] & 0xFFFF;
                p.pc = 0x8012CB84;
                return;
            }
            0x801292EC => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2] & 0xFF;
                p.r[31] = 0x80129300;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012CE04;
                return;
            }
            0x80129300 => {
                p.cycles += 4;
                p.r[4] = p.r[2] & 0xFFFF;
                p.r[5] = 0u32 | 0xA;
                p.r[31] = 0x80129310;
                p.r[6] = 0u32 | 0x5;
                p.pc = 0x8012CF94;
                return;
            }
            0x80129310 => {
                p.cycles += 7;
                p.r[16] = 0x80190000;
                p.r[16] = p.r[16].wrapping_add(0x00001074);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00000BE0);
                p.r[31] = 0x8012932C;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801388B8;
                return;
            }
            0x8012932C => {
                p.cycles += 9;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[11] = 0x800D0000;
                p.r[11] = p.r[11].wrapping_add(0xFFFFFB20);
                p.r[10] = 0u32 | 0x5F;
                p.r[9] = 0u32 | 0x3C;
                p.r[8] = 0u32 | 0x40;
                p.r[7] = 0u32 | 0x3E;
                p.r[6] = 0u32 | 0x3D;
                p.r[5] = p.r[16].wrapping_add(0x00000007);
                p.pc = 0x80129350;
            }
            0x80129350 => {
                p.cycles += 8;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001074)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.r[2] = if p.r[3] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x801293E0 } else { 0x80129370 };
                if b_taken { return; }
            }
            0x80129370 => {
                p.cycles += 5;
                p.r[2] = p.r[2].wrapping_add(p.r[11]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80129384 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[10] as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x801293E4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129398(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80129398 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[9] as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x801293E4;
            }
            0x801293AC => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[8] as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x801293E4;
            }
            0x801293C0 => {
                p.cycles += 5;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[7] as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x801293E4;
            }
            0x801293D4 => {
                p.cycles += 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001074), p.r[6] as u8);
                p.pc = 0x801293E0;
            }
            0x801293E0 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.pc = 0x801293E4;
            }
            0x801293E4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80129350 } else { 0x801293F0 };
                if b_taken { return; }
            }
            0x801293F0 => {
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
            0x8012940C => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF68);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[31]);
                p.r[31] = 0x80129420;
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[16]);
                p.pc = 0x801414CC;
                return;
            }
            0x80129420 => {
                p.cycles += 2;
                p.r[31] = 0x80129428;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80129428 => {
                p.cycles += 2;
                p.r[31] = 0x80129430;
                p.pc = 0x80121BAC;
                return;
            }
            0x80129430 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012943C;
                p.pc = 0x801605B4;
                return;
            }
            0x8012943C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x80129448;
                p.pc = 0x8016016C;
                return;
            }
            0x80129448 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x80129454;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121D38;
                return;
            }
            0x80129454 => {
                p.cycles += 8;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x5;
                p.w8(p.r[29].wrapping_add(0x0000001B), p.r[2] as u8);
                p.r[2] = 0u32 | 0x28;
                p.w8(p.r[29].wrapping_add(0x0000001F), p.r[2] as u8);
                p.r[31] = 0x80129474;
                p.pc = 0x80144C54;
                return;
            }
            0x80129474 => {
                p.cycles += 21;
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x140;
                p.r[3] = 0u32 | 0x140;
                p.r[2] = 0u32 | 0xF0;
                p.w16(p.r[29].wrapping_add(0x0000002A), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x0000002E), p.r[2] as u16);
                p.r[2] = 0u32 | 0xF0;
                p.w16(p.r[29].wrapping_add(0x00000020), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000024), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[3] as u16);
                p.w8(p.r[29].wrapping_add(0x0000001C), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x0000001E), 0u32 as u8);
                p.r[31] = 0x801294C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80143DA4;
                return;
            }
            0x801294C8 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801294DC;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144978;
                return;
            }
            0x801294DC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801294E8;
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[2] as u16);
                p.pc = 0x80141AA4;
                return;
            }
            0x801294E8 => {
                p.cycles += 2;
                p.r[31] = 0x801294F0;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x801419D0;
                return;
            }
            0x801294F0 => {
                p.cycles += 2;
                p.r[31] = 0x801294F8;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x801294F8 => {
                p.cycles += 2;
                p.r[31] = 0x80129500;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129500(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80129500 => {
                p.cycles += 2;
                p.r[31] = 0x80129508;
                p.pc = 0x80121BAC;
                return;
            }
            0x80129508 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80129514;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80121D38;
                return;
            }
            0x80129514 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[29] = p.r[29].wrapping_add(0x00000098);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80129528 => {
                p.cycles += 28;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF66C);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[4]);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[2] = 0u32 | 0x1;
                p.r[21] = 0x800D0000;
                p.r[21] = p.r[21].wrapping_add(0xFFFFF64C);
                p.r[22] = 0x800D0000;
                p.r[22] = p.r[22].wrapping_add(0xFFFFF65C);
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.r[31] = 0x80129598;
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.pc = 0x8012CC04;
                return;
            }
            0x80129598 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x8;
                p.pc = if b_taken { 0x80129ACC } else { 0x801295A0 };
                if b_taken { return; }
            }
            0x801295A0 => {
                p.cycles += 2;
                p.r[31] = 0x801295A8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x801295A8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801295DC } else { 0x801295B4 };
            }
            0x801295B4 => {
                p.cycles += 2;
                p.r[31] = 0x801295BC;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D1C18;
                return;
            }
            0x801295BC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x8;
                p.pc = if b_taken { 0x801295D4 } else { 0x801295C4 };
            }
            0x801295C4 => {
                p.cycles += 2;
                p.r[31] = 0x801295CC;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80150CFC;
                return;
            }
            0x801295CC => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.pc = 0x801295D4;
            }
            0x801295D4 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[20] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80129ACC } else { 0x801295DC };
                if b_taken { return; }
            }
            0x801295DC => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0u32 | 0x2;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80129608;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80129608 => {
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
                p.pc = if b_taken { 0x80129638 } else { 0x80129634 };
            }
            0x80129634 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80129638;
            }
            0x80129638 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80129654;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x80129654 => {
                p.cycles += 2;
                p.r[31] = 0x8012965C;
                p.pc = 0x8012940C;
                return;
            }
            0x8012965C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = 0u32 | 0x9F;
                p.r[6] = 0u32 | 0x3C;
                p.r[31] = 0x80129670;
                p.r[7] = p.r[21].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x80129670 => {
                p.cycles += 3;
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                let b_taken = p.r[17] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80129680 } else { 0x8012967C };
                if b_taken { return; }
            }
            0x8012967C => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000034);
                p.pc = 0x80129680;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80129680(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80129680 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0u32 | 0x9F;
                p.r[31] = 0x80129694;
                p.r[6] = 0u32 | 0x8C;
                p.pc = 0x801136B8;
                return;
            }
            0x80129694 => {
                p.cycles += 3;
                p.r[19] = 0u32 | 0x1;
                let b_taken = p.r[17] != p.r[19];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x801296A4 } else { 0x801296A0 };
            }
            0x801296A0 => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000034);
                p.pc = 0x801296A4;
            }
            0x801296A4 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[5] = 0u32 | 0x9F;
                p.r[6] = 0u32 | 0xA0;
                p.r[31] = 0x801296BC;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x801296BC => {
                p.cycles += 4;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[31] = 0x801296CC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012CC04;
                return;
            }
            0x801296CC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[19];
                p.pc = if b_taken { 0x8012971C } else { 0x801296D4 };
            }
            0x801296D4 => {
                p.cycles += 2;
                p.r[31] = 0x801296DC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8012CB90;
                return;
            }
            0x801296DC => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012971C } else { 0x801296E8 };
            }
            0x801296E8 => {
                p.cycles += 2;
                p.r[31] = 0x801296F0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012CBD4;
                return;
            }
            0x801296F0 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = 0u32 | 0xC;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012971C } else { 0x80129704 };
            }
            0x80129704 => {
                p.cycles += 2;
                p.r[31] = 0x8012970C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8012CBD4;
                return;
            }
            0x8012970C => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[2] ^ 0xD;
                p.r[18] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.pc = 0x8012971C;
            }
            0x8012971C => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[16] = p.r[20] << 16;
                p.pc = if b_taken { 0x80129760 } else { 0x80129724 };
            }
            0x80129724 => {
                p.cycles += 2;
                p.r[31] = 0x8012972C;
                p.pc = 0x801292A4;
                return;
            }
            0x8012972C => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = 0u32 | 0xFF;
                p.r[6] = 0u32 | 0xA1;
                p.r[31] = 0x80129740;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80114284;
                return;
            }
            0x80129740 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x5;
                p.r[5] = 0u32 | 0x9F;
                p.r[7] = 0x80190000;
                p.r[7] = p.r[7].wrapping_add(0x00001074);
                p.r[31] = 0x80129758;
                p.r[6] = 0u32 | 0xDE;
                p.pc = 0x801136B8;
                return;
            }
            0x80129758 => {
                p.cycles += 2;
                p.r[31] = 0x80129760;
                p.r[4] = 0u32 | 0x5;
                p.pc = 0x801142B0;
                return;
            }
            0x80129760 => {
                p.cycles += 2;
                p.r[31] = 0x80129768;
                p.r[4] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x80150CD8;
                return;
            }
            0x80129768 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80129784 } else { 0x80129774 };
                if b_taken { return; }
            }
            0x80129774 => {
                p.cycles += 2;
                p.r[31] = 0x8012977C;
                p.pc = 0x80150E00;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012977c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8012977C => {
                p.cycles += 2;
                p.pc = 0x80129760;
                return;
            }
            0x80129784 => {
                p.cycles += 2;
                p.r[31] = 0x8012978C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80150C50;
                return;
            }
            0x8012978C => {
                p.cycles += 2;
                p.r[18] = p.r[20] << 16;
                p.r[19] = ((p.r[18] as i32) >> 16) as u32;
                p.pc = 0x80129794;
            }
            0x80129794 => {
                p.cycles += 2;
                p.r[31] = 0x8012979C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x8012979C => {
                p.cycles += 2;
                p.r[31] = 0x801297A4;
                p.r[16] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80150E00;
                return;
            }
            0x801297A4 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801297B0;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x801297B0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801297CC } else { 0x801297BC };
            }
            0x801297BC => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x801297EC } else { 0x801297C4 };
            }
            0x801297C4 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x801297EC;
            }
            0x801297CC => {
                p.cycles += 2;
                p.r[31] = 0x801297D4;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x801297D4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012986C } else { 0x801297E0 };
            }
            0x801297E0 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801297EC } else { 0x801297E8 };
            }
            0x801297E8 => {
                p.cycles += 1;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x801297EC;
            }
            0x801297EC => {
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
                p.r[31] = 0x80129830;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80129830 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012983C;
                p.pc = 0x80160428;
                return;
            }
            0x8012983C => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80129864;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80129864 => {
                p.cycles += 2;
                p.pc = 0x80129A58;
                return;
            }
            0x8012986C => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x8;
                p.r[31] = 0x80129878;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80150CFC;
                return;
            }
            0x80129878 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32 | 0x1D;
                p.pc = if b_taken { 0x80129A58 } else { 0x80129884 };
                if b_taken { return; }
            }
            0x80129884 => {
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
                p.r[31] = 0x801298C8;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801298c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801298C8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x801298D4;
                p.pc = 0x80160428;
                return;
            }
            0x801298D4 => {
                p.cycles += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801298FC;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x801298FC => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80129914 } else { 0x80129904 };
            }
            0x80129904 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.pc = if b_taken { 0x801299EC } else { 0x8012990C };
                if b_taken { return; }
            }
            0x8012990C => {
                p.cycles += 2;
                p.pc = 0x80129A58;
                return;
            }
            0x80129914 => {
                p.cycles += 2;
                p.r[31] = 0x8012991C;
                p.pc = 0x80129AF8;
                return;
            }
            0x8012991C => {
                p.cycles += 11;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000020)) as u32;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000024));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80129948;
                p.r[4] = p.r[6].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80129948 => {
                p.cycles += 2;
                p.r[31] = 0x80129950;
                p.pc = 0x800D362C;
                return;
            }
            0x80129950 => {
                p.cycles += 6;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8012996C } else { 0x80129968 };
            }
            0x80129968 => {
                p.cycles += 1;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = 0x8012996C;
            }
            0x8012996C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[4]);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80129990 } else { 0x8012998C };
            }
            0x8012998C => {
                p.cycles += 1;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80129990;
            }
            0x80129990 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E0C), p.r[5]);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x801299AC;
                p.r[6] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80145F8C;
                return;
            }
            0x801299AC => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801299B8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80121D38;
                return;
            }
            0x801299B8 => {
                p.cycles += 2;
                p.r[31] = 0x801299C0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x801299C0 => {
                p.cycles += 2;
                p.r[31] = 0x801299C8;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80150C50;
                return;
            }
            0x801299C8 => {
                p.cycles += 2;
                p.r[31] = 0x801299D0;
                p.r[4] = ((p.r[18] as i32) >> 16) as u32;
                p.pc = 0x80150CD8;
                return;
            }
            0x801299D0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80129ACC } else { 0x801299DC };
                if b_taken { return; }
            }
            0x801299DC => {
                p.cycles += 2;
                p.r[31] = 0x801299E4;
                p.pc = 0x80150E00;
                return;
            }
            0x801299E4 => {
                p.cycles += 2;
                p.pc = 0x801299C8;
                if p.cycles >= p.next_event { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801299ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801299EC => {
                p.cycles += 2;
                p.r[31] = 0x801299F4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x801299F4 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80129A00;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80121D38;
                return;
            }
            0x80129A00 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = 0u32 | 0x9F;
                p.r[6] = 0u32 | 0x73;
                p.r[31] = 0x80129A14;
                p.r[7] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x80129A14 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x3C;
                p.r[31] = 0x80129A20;
                p.r[5] = 0u32 | 0x3C;
                p.pc = 0x801290CC;
                return;
            }
            0x80129A20 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x2;
                p.r[31] = 0x80129A2C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D181C;
                return;
            }
            0x80129A2C => {
                p.cycles += 2;
                p.r[31] = 0x80129A34;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80129A34 => {
                p.cycles += 2;
                p.r[31] = 0x80129A3C;
                p.r[4] = ((p.r[18] as i32) >> 16) as u32;
                p.pc = 0x80150CD8;
                return;
            }
            0x80129A3C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80129ACC } else { 0x80129A48 };
                if b_taken { return; }
            }
            0x80129A48 => {
                p.cycles += 2;
                p.r[31] = 0x80129A50;
                p.pc = 0x80150C7C;
                return;
            }
            0x80129A50 => {
                p.cycles += 2;
                p.pc = 0x80129A34;
                if p.cycles >= p.next_event { return; }
            }
            0x80129A58 => {
                p.cycles += 2;
                let b_taken = p.r[16] == p.r[17];
                p.pc = if b_taken { 0x80129794 } else { 0x80129A60 };
                if b_taken { return; }
            }
            0x80129A60 => {
                p.cycles += 2;
                p.r[31] = 0x80129A68;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014510C;
                return;
            }
            0x80129A68 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x6;
                p.r[5] = 0u32 | 0x9F;
                p.r[6] = 0u32 | 0x3C;
                p.r[31] = 0x80129A7C;
                p.r[7] = p.r[21].wrapping_add(0u32);
                p.pc = 0x801136B8;
                return;
            }
            0x80129A7C => {
                p.cycles += 3;
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                let b_taken = p.r[17] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80129A8C } else { 0x80129A88 };
            }
            0x80129A88 => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000034);
                p.pc = 0x80129A8C;
            }
            0x80129A8C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[5] = 0u32 | 0x9F;
                p.r[31] = 0x80129AA0;
                p.r[6] = 0u32 | 0x8C;
                p.pc = 0x801136B8;
                return;
            }
            0x80129AA0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80129AB0 } else { 0x80129AAC };
            }
            0x80129AAC => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000034);
                p.pc = 0x80129AB0;
            }
            0x80129AB0 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[5] = 0u32 | 0x9F;
                p.r[31] = 0x80129AC4;
                p.r[6] = 0u32 | 0xA0;
                p.pc = 0x801136B8;
                return;
            }
            0x80129AC4 => {
                p.cycles += 2;
                p.pc = 0x80129794;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

