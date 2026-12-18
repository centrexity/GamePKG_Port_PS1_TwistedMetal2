// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80161448 {
        if v_pc >= 0x80160650 && v_pc <= 0x80160860 { f_80160650(p); return; }
        if v_pc >= 0x80160878 && v_pc <= 0x801609E4 { f_80160878(p); return; }
        if v_pc >= 0x801609EC && v_pc <= 0x80160C7C { f_801609ec(p); return; }
        if v_pc >= 0x80160C80 && v_pc <= 0x80160D98 { f_80160c80(p); return; }
        if v_pc >= 0x80160DB4 && v_pc <= 0x80160F74 { f_80160db4(p); return; }
        if v_pc >= 0x80160FA8 && v_pc <= 0x80161198 { f_80160fa8(p); return; }
        if v_pc >= 0x801611AC && v_pc <= 0x801612EC { f_801611ac(p); return; }
        if v_pc >= 0x80161300 && v_pc <= 0x80161430 { f_80161300(p); return; }
    } else {
        if v_pc >= 0x80161448 && v_pc <= 0x80161548 { f_80161448(p); return; }
        if v_pc >= 0x80161554 && v_pc <= 0x801616B0 { f_80161554(p); return; }
        if v_pc >= 0x801616E8 && v_pc <= 0x80161870 { f_801616e8(p); return; }
        if v_pc >= 0x8016187C && v_pc <= 0x80161A0C { f_8016187c(p); return; }
        if v_pc >= 0x80161A44 && v_pc <= 0x80161CE8 { f_80161a44(p); return; }
        if v_pc >= 0x80161CF8 && v_pc <= 0x80161DFC { f_80161cf8(p); return; }
        if v_pc >= 0x80161E04 && v_pc <= 0x80161F18 { f_80161e04(p); return; }
        if v_pc >= 0x80161F20 && v_pc <= 0x80162010 { f_80161f20(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80160650(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80160650 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x000000B8), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000000C0), 0u32);
                p.r[31] = 0x80160668;
                p.pc = 0x80160428;
                return;
            }
            0x80160668 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80160688;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80160688 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8016069C => {
                p.cycles += 15;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x18;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF570);
                p.r[2] = 0u32 | 0x22;
                p.w32(p.r[28].wrapping_add(0x00000508), p.r[2]);
                p.r[2] = 0u32 | 0x23;
                p.w32(p.r[28].wrapping_add(0x00000504), p.r[2]);
                p.r[2] = 0u32 | 0x18;
                p.w32(p.r[28].wrapping_add(0x0000050C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000500), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004FC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004F8), 0u32);
                p.pc = 0x801606D8;
            }
            0x801606D8 => {
                p.cycles += 5;
                p.w32(p.r[3].wrapping_add(0x00000000), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801606D8 } else { 0x801606EC };
                if p.cycles >= p.next_event { return; }
            }
            0x801606EC => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x000004E8), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801606F8 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x22;
                p.w32(p.r[28].wrapping_add(0x00000508), p.r[2]);
                p.r[2] = 0u32 | 0x23;
                p.w32(p.r[28].wrapping_add(0x00000504), p.r[2]);
                p.r[2] = 0u32 | 0x18;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x0000050C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000500), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004FC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000004F8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004F4), 0u32);
                p.pc = 0x80160738;
            }
            0x80160738 => {
                p.cycles += 3;
                p.r[4] = p.r[16] << 16;
                p.r[31] = 0x80160744;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8015CBC8;
                return;
            }
            0x80160744 => {
                p.cycles += 2;
                p.r[31] = 0x8016074C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801619B0;
                return;
            }
            0x8016074C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80160738 } else { 0x80160760 };
                if p.cycles >= p.next_event { return; }
            }
            0x80160760 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x80160764;
            }
            0x80160764 => {
                p.cycles += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF600), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF604), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF608), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF60C), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFF624), 0u32);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000084);
                p.pc = if b_taken { 0x80160764 } else { 0x801607B0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801607B0 => {
                p.cycles += 8;
                p.w32(p.r[28].wrapping_add(0x000004E8), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004E4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004E0), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801607D0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000504));
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801608DC } else { 0x801607E0 };
                if b_taken { return; }
            }
            0x801607E0 => {
                p.cycles += 6;
                p.r[7] = p.r32(p.r[28].wrapping_add(0x0000050C));
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000508));
                                p.r[2] = if (p.r[6] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801608DC } else { 0x801607F8 };
                if b_taken { return; }
            }
            0x801607F8 => {
                p.cycles += 8;
                p.r[8] = 0u32 | 0x1;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF5D0);
                p.r[2] = p.r[7] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80160818;
            }
            0x80160818 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF610));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801608C4 } else { 0x80160830 };
                if b_taken { return; }
            }
            0x80160830 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000050C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000504));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x00000504), p.r[2]);
                p.r[2] = if (p.r[6] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160888 } else { 0x80160850 };
                if b_taken { return; }
            }
            0x80160850 => {
                p.cycles += 4;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000508));
                p.r[2] = p.r[3] << 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[2] << 2;
                p.pc = 0x80160860;
            }
            0x80160860 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF610));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801608B8 } else { 0x80160878 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160878(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80160878 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000084);
                p.pc = if b_taken { 0x80160860 } else { 0x80160888 };
                if b_taken { return; }
            }
            0x80160888 => {
                p.cycles += 12;
                p.w8(p.r[5].wrapping_add(0x00000025), p.r[7] as u8);
                p.w32(p.r[5].wrapping_add(0x00000040), p.r[8]);
                p.w32(p.r[5].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[5].wrapping_add(0x0000003C), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000054), 0u32);
                p.w32(p.r[5].wrapping_add(0x0000006C), 0u32);
                p.w16(p.r[5].wrapping_add(0x00000052), 0u32 as u16);
                p.w32(p.r[5].wrapping_add(0x00000078), 0u32);
                p.pc = 0x801608DC;
            }
            0x801608B8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x0000050C), p.r[3]);
                p.pc = 0x80160888;
                if p.cycles >= p.next_event { return; }
            }
            0x801608C4 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000508));
                p.r[4] = p.r[4].wrapping_add(0x00000084);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000084);
                p.pc = if b_taken { 0x80160818 } else { 0x801608DC };
                if b_taken { return; }
            }
            0x801608DC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x801608E4 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80160950 } else { 0x801608EC };
            }
            0x801608EC => {
                p.cycles += 8;
                p.w32(p.r[4].wrapping_add(0x00000040), 0u32);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000025)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000050C));
                p.r[2] = p.r[2] << 24;
                p.r[5] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160910 } else { 0x8016090C };
            }
            0x8016090C => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80160910;
            }
            0x80160910 => {
                p.cycles += 8;
                p.w32(p.r[28].wrapping_add(0x0000050C), p.r[3]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000025)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000508));
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160940 } else { 0x80160930 };
            }
            0x80160930 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000025)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[3] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = 0x80160940;
            }
            0x80160940 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000504));
                p.w32(p.r[28].wrapping_add(0x00000508), p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000504), p.r[2]);
                p.pc = 0x80160950;
            }
            0x80160950 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160958 => {
                p.cycles += 3;
                p.r[3] = p.r[5].wrapping_add(0u32);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160968 } else { 0x80160964 };
            }
            0x80160964 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80160968;
            }
            0x80160968 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160978 } else { 0x80160974 };
            }
            0x80160974 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x63;
                p.pc = 0x80160978;
            }
            0x80160978 => {
                p.cycles += 23;
                p.r[5] = p.r16(p.r[6].wrapping_add(0x0000005C)) as u32;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000060)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                p.r[3] = 0xA57E0000;
                p.r[3] = p.r[3] | 0xB503;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000DF4));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[7] = p.hi;
                p.r[3] = p.r[7].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 6) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.op_div(p.r[5], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x801609D8 } else { 0x801609D4 };
            }
            0x801609D4 => {
                p.cycles += 1;
                p.on_break(0x801609D4);
                return;
            }
            0x801609D8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x801609F0 } else { 0x801609E4 };
                if b_taken { return; }
            }
            0x801609E4 => {
                p.cycles += 2;
                let b_taken = p.r[5] != p.r[1];
                p.pc = if b_taken { 0x801609F0 } else { 0x801609EC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801609ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801609EC => {
                p.cycles += 1;
                p.on_break(0x801609EC);
                return;
            }
            0x801609F0 => {
                p.cycles += 15;
                p.r[4] = p.lo;
                                p.w8(p.r[6].wrapping_add(0x00000006), p.r[4] as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000DF4));
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000006)) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[6].wrapping_add(0x00000007), p.r[5] as u8);
                p.w16(p.r[6].wrapping_add(0x00000058), p.r[2] as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160A2C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F0));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160A4C } else { 0x80160A3C };
            }
            0x80160A3C => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000004F0), p.r[4]);
                p.w32(p.r[28].wrapping_add(0x000004EC), p.r[4]);
                p.pc = 0x80160A5C;
            }
            0x80160A4C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004EC));
                p.w32(p.r[28].wrapping_add(0x000004EC), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000038), p.r[4]);
                p.w32(p.r[4].wrapping_add(0x0000003C), p.r[2]);
                p.pc = 0x80160A5C;
            }
            0x80160A5C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000004F4), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160A74 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160AA4 } else { 0x80160A84 };
            }
            0x80160A84 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160AA4 } else { 0x80160A94 };
            }
            0x80160A94 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000004F0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000004EC), 0u32);
                p.pc = 0x80160B20;
            }
            0x80160AA4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160ACC } else { 0x80160AB4 };
            }
            0x80160AB4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000038));
                p.w32(p.r[28].wrapping_add(0x000004F0), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x0000003C), 0u32);
                p.pc = 0x80160B1C;
            }
            0x80160ACC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160AF8 } else { 0x80160ADC };
            }
            0x80160ADC => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.w32(p.r[28].wrapping_add(0x000004EC), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[4].wrapping_add(0x0000003C), 0u32);
                p.pc = 0x80160B20;
            }
            0x80160AF8 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                                p.w32(p.r[3].wrapping_add(0x00000038), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                                p.w32(p.r[3].wrapping_add(0x0000003C), p.r[2]);
                p.w32(p.r[4].wrapping_add(0x0000003C), 0u32);
                p.pc = 0x80160B1C;
            }
            0x80160B1C => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000038), 0u32);
                p.pc = 0x80160B20;
            }
            0x80160B20 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F4));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x000004F4), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160B38 => {
                p.cycles += 24;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w8(p.r[16].wrapping_add(0x00000022), p.r[5] as u8);
                p.w8(p.r[16].wrapping_add(0x00000023), p.r[6] as u8);
                p.w8(p.r[16].wrapping_add(0x00000024), p.r[7] as u8);
                p.w32(p.r[16].wrapping_add(0x0000007C), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000080), p.r[3]);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000023)) as u32;
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[7] = p.r[16].wrapping_add(0x00000002);
                p.r[4] = p.r[4] << 24;
                p.r[5] = p.r[5] << 24;
                p.r[6] = p.r[6] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.r[31] = 0x80160B98;
                p.r[6] = ((p.r[6] as i32) >> 24) as u32;
                p.pc = 0x80161A0C;
                return;
            }
            0x80160B98 => {
                p.cycles += 45;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000DF8));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000080));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.lo;
                p.w16(p.r[16].wrapping_add(0x0000005A), p.r[8] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000009)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000DF8));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_mult(p.r[5], p.r[3]);
                p.r[8] = p.lo;
                p.w16(p.r[16].wrapping_add(0x0000005E), p.r[8] as u16);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000080));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[5], p.r[3]);
                p.r[8] = p.lo;
                p.w16(p.r[16].wrapping_add(0x0000005C), p.r[8] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000005E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000005C)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000060), p.r[2] as u16);
                p.w32(p.r[16].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160C4C => {
                p.cycles += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000DF4));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000078));
                p.r[7] = p.lo;
                p.r[2] = p.r[7].wrapping_add(p.r[2]);
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x80160C80 } else { 0x80160C7C };
                if b_taken { return; }
            }
            0x80160C7C => {
                p.cycles += 1;
                p.on_break(0x80160C7C);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160c80(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80160C80 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x80160C98 } else { 0x80160C8C };
            }
            0x80160C8C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x80160C98 } else { 0x80160C94 };
            }
            0x80160C94 => {
                p.cycles += 1;
                p.on_break(0x80160C94);
                return;
            }
            0x80160C98 => {
                p.cycles += 13;
                p.r[3] = p.lo;
                                p.w8(p.r[5].wrapping_add(0x00000000), p.r[3] as u8);
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000DF4));
                p.r[3] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                                p.op_mult(p.r[3], p.r[4]);
                p.r[7] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.w8(p.r[6].wrapping_add(0x00000000), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160CCC => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160D04 } else { 0x80160CEC };
            }
            0x80160CEC => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                p.pc = if b_taken { 0x80160D2C } else { 0x80160CF4 };
            }
            0x80160CF4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160D2C } else { 0x80160CFC };
            }
            0x80160CFC => {
                p.cycles += 2;
                p.pc = 0x80160D24;
            }
            0x80160D04 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80160D24 } else { 0x80160D14 };
            }
            0x80160D14 => {
                p.cycles += 2;
                p.r[31] = 0x80160D1C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80161104;
                return;
            }
            0x80160D1C => {
                p.cycles += 2;
                p.pc = 0x80160D2C;
            }
            0x80160D24 => {
                p.cycles += 2;
                p.r[31] = 0x80160D2C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80160F20;
                return;
            }
            0x80160D2C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000058)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160E34 } else { 0x80160D3C };
                if b_taken { return; }
            }
            0x80160D3C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80160E34 } else { 0x80160D4C };
                if b_taken { return; }
            }
            0x80160D4C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000007C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160D80 } else { 0x80160D5C };
            }
            0x80160D5C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000078));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160D80 } else { 0x80160D6C };
            }
            0x80160D6C => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80160D78;
                p.r[6] = p.r[29].wrapping_add(0x00000011);
                p.pc = 0x80160C4C;
                return;
            }
            0x80160D78 => {
                p.cycles += 2;
                p.pc = 0x80160D98;
            }
            0x80160D80 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000010), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000011), p.r[2] as u8);
                p.pc = 0x80160D98;
            }
            0x80160D98 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E00));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80160DB8 } else { 0x80160DB4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160db4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80160DB4 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80160DB8;
            }
            0x80160DB8 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000011)) as u32;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000DF0));
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[6] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[3] as u8);
                p.pc = if b_taken { 0x80160DD8 } else { 0x80160DD4 };
            }
            0x80160DD4 => {
                p.cycles += 1;
                p.r[6] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80160DD8;
            }
            0x80160DD8 => {
                p.cycles += 22;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0u32 | 0x60;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF4BC), p.r[2]);
                p.r[2] = p.r[3] & 0xFF;
                p.r[2] = p.r[2] << 8;
                p.r[3] = p.r[6] & 0xFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0xFFFFF4B8);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFF4CE), p.r[2] as u16);
                p.r[2] = 0u32 | 0x1;
                p.r[2] = p.r[2] << (p.r[5] & 31);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000080));
                p.w8(p.r[29].wrapping_add(0x00000011), p.r[6] as u8);
                p.r[2] = p.r[2] << 8;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFF4D0), p.r[2] as u16);
                p.r[31] = 0x80160E30;
                p.pc = 0x80161C48;
                return;
            }
            0x80160E30 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000058), 0u32 as u16);
                p.pc = 0x80160E34;
            }
            0x80160E34 => {
                p.cycles += 9;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E28));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160E5C } else { 0x80160E58 };
            }
            0x80160E58 => {
                p.cycles += 1;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                p.pc = 0x80160E5C;
            }
            0x80160E5C => {
                p.cycles += 11;
                                p.w16(p.r[16].wrapping_add(0x00000062), p.r[3] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E2C));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160E8C } else { 0x80160E88 };
            }
            0x80160E88 => {
                p.cycles += 1;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                p.pc = 0x80160E8C;
            }
            0x80160E8C => {
                p.cycles += 9;
                                p.w16(p.r[16].wrapping_add(0x00000062), p.r[5] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160EB4 } else { 0x80160EB0 };
            }
            0x80160EB0 => {
                p.cycles += 1;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                p.pc = 0x80160EB4;
            }
            0x80160EB4 => {
                p.cycles += 9;
                                p.w16(p.r[16].wrapping_add(0x00000064), p.r[5] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160EDC } else { 0x80160ED8 };
            }
            0x80160ED8 => {
                p.cycles += 1;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                p.pc = 0x80160EDC;
            }
            0x80160EDC => {
                p.cycles += 12;
                                p.w16(p.r[16].wrapping_add(0x00000064), p.r[4] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000062)) as u32;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000064)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x80160F0C;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x8015D09C;
                return;
            }
            0x80160F0C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80160F20 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000054));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80160F5C } else { 0x80160F4C };
            }
            0x80160F4C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801610E4 } else { 0x80160F5C };
                if b_taken { return; }
            }
            0x80160F5C => {
                p.cycles += 2;
                p.r[31] = 0x80160F64;
                p.pc = 0x8016120C;
                return;
            }
            0x80160F64 => {
                p.cycles += 4;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] == p.r[2];
                p.r[19] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801610E4 } else { 0x80160F74 };
                if b_taken { return; }
            }
            0x80160F74 => {
                p.cycles += 13;
                p.r[18] = 0x80180000;
                p.r[18] = p.r[18].wrapping_add(0xFFFFF4B8);
                p.r[2] = p.r[19] << (p.r[17] & 31);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF4BC), p.r[2]);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFF4C8), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFF4CA), 0u32 as u16);
                p.r[31] = 0x80160FA8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80161C48;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80160fa8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80160FA8 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E00));
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160FC8 } else { 0x80160FC4 };
            }
            0x80160FC4 => {
                p.cycles += 1;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.pc = 0x80160FC8;
            }
            0x80160FC8 => {
                p.cycles += 9;
                                p.w8(p.r[16].wrapping_add(0x00000006), p.r[4] as u8);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000DF0));
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80160FF0 } else { 0x80160FEC };
            }
            0x80160FEC => {
                p.cycles += 1;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.pc = 0x80160FF0;
            }
            0x80160FF0 => {
                p.cycles += 20;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[4] as u8);
                p.r[5] = p.r8(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[6] = p.r8(p.r[16].wrapping_add(0x00000023)) as u32;
                p.r[7] = p.r8(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r[17] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                p.r[5] = p.r[5] << 24;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.r[6] = p.r[6] << 24;
                p.r[7] = p.r[7] << 24;
                p.r[6] = ((p.r[6] as i32) >> 24) as u32;
                p.r[7] = ((p.r[7] as i32) >> 24) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.r[31] = 0x80161040;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x8015C7D0;
                return;
            }
            0x80161040 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x80161054;
                p.pc = 0x801619CC;
                return;
            }
            0x80161054 => {
                p.cycles += 24;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0u32 | 0x60;
                p.r[17] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFF4BC), p.r[2]);
                p.r[3] = p.r[17] << (p.r[3] & 31);
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[3]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3] << 8;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFF4CE), p.r[3] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2] | p.r[3];
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFF4CE), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000080));
                                p.r[2] = p.r[2] << 8;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0xFFFFF4D0), p.r[2] as u16);
                p.r[31] = 0x801610B4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80161C48;
                return;
            }
            0x801610B4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] != p.r[17];
                p.pc = if b_taken { 0x801610D4 } else { 0x801610C4 };
            }
            0x801610C4 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = 0u32 | 0x1;
                p.r[31] = 0x801610D4;
                p.r[5] = p.r[17] << (p.r[5] & 31);
                p.pc = 0x8015D518;
                return;
            }
            0x801610D4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F8));
                p.w32(p.r[16].wrapping_add(0x00000054), p.r[19]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000004F8), p.r[2]);
                p.pc = 0x801610E4;
            }
            0x801610E4 => {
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
            0x80161104 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8016112C } else { 0x80161124 };
            }
            0x80161124 => {
                p.cycles += 2;
                p.r[31] = 0x8016112C;
                p.pc = 0x80161148;
                return;
            }
            0x8016112C => {
                p.cycles += 2;
                p.r[31] = 0x80161134;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80160F20;
                return;
            }
            0x80161134 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80161148 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[4] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[4];
                p.pc = if b_taken { 0x80161178 } else { 0x80161168 };
            }
            0x80161168 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000054));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801611C8 } else { 0x80161178 };
                if b_taken { return; }
            }
            0x80161178 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000006C));
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80161198 } else { 0x80161188 };
            }
            0x80161188 => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80161198;
                p.r[5] = p.r[2] << (p.r[5] & 31);
                p.pc = 0x8015D518;
                return;
            }
            0x80161198 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801611AC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8015CBC8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801611ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801611AC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[31] = 0x801611B8;
                p.pc = 0x801619B0;
                return;
            }
            0x801611B8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004F8));
                p.w32(p.r[16].wrapping_add(0x00000054), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x000004F8), p.r[2]);
                p.pc = 0x801611C8;
            }
            0x801611C8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801611DC => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x801611F0;
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80160A74;
                return;
            }
            0x801611F0 => {
                p.cycles += 2;
                p.r[31] = 0x801611F8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80161148;
                return;
            }
            0x801611F8 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8016120C => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.pc = if b_taken { 0x80161284 } else { 0x80161234 };
            }
            0x80161234 => {
                p.cycles += 3;
                p.r[19] = 0u32 | 0x1;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFF570);
                p.pc = 0x80161240;
            }
            0x80161240 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80161270 } else { 0x80161250 };
            }
            0x80161250 => {
                p.cycles += 2;
                p.r[31] = 0x80161258;
                p.r[4] = p.r[19] << (p.r[16] & 31);
                p.pc = 0x801622D8;
                return;
            }
            0x80161258 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80161270 } else { 0x80161260 };
            }
            0x80161260 => {
                p.cycles += 4;
                p.r[18] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[19]);
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80161288;
            }
            0x80161270 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80161240 } else { 0x80161284 };
                if p.cycles >= p.next_event { return; }
            }
            0x80161284 => {
                p.cycles += 1;
                p.r[2] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80161288;
            }
            0x80161288 => {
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
            0x801612A8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.pc = if b_taken { 0x80161300 } else { 0x801612C4 };
                if b_taken { return; }
            }
            0x801612C4 => {
                p.cycles += 2;
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFF570);
                p.pc = 0x801612CC;
            }
            0x801612CC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16] << 16;
                p.pc = if b_taken { 0x801612EC } else { 0x801612DC };
            }
            0x801612DC => {
                p.cycles += 4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801612EC;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015D09C;
                return;
            }
            0x801612EC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801612CC } else { 0x80161300 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161300(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80161300 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80161318 => {
                p.cycles += 12;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004F0));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x000004E8), 0u32);
                let b_taken = p.r[4] == 0u32;
                p.r[21] = 0x1F800000;
                p.pc = if b_taken { 0x80161624 } else { 0x80161348 };
                if b_taken { return; }
            }
            0x80161348 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x00000500), 0u32);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[19] = 0u32 | 0x1;
                p.r[20] = 0u32 | 0x2;
                p.pc = 0x80161358;
            }
            0x80161358 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x801614EC } else { 0x80161360 };
                if b_taken { return; }
            }
            0x80161360 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000068));
                                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80161498 } else { 0x80161370 };
                if b_taken { return; }
            }
            0x80161370 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000054));
                                let b_taken = p.r[2] != p.r[19];
                p.pc = if b_taken { 0x80161498 } else { 0x80161380 };
                if b_taken { return; }
            }
            0x80161380 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x8016138C;
                p.r[4] = p.r[19] << (p.r[4] & 31);
                p.pc = 0x801622D8;
                return;
            }
            0x8016138C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801613B0 } else { 0x80161394 };
            }
            0x80161394 => {
                p.cycles += 2;
                p.r[31] = 0x8016139C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80161148;
                return;
            }
            0x8016139C => {
                p.cycles += 2;
                p.r[31] = 0x801613A4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8016164C;
                return;
            }
            0x801613A4 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.pc = 0x80161480;
                return;
            }
            0x801613B0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000052)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8016140C } else { 0x801613C0 };
            }
            0x801613C0 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000050)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x00000050), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000050)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x80161400 } else { 0x801613E4 };
            }
            0x801613E4 => {
                p.cycles += 2;
                p.r[31] = 0x801613EC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80161148;
                return;
            }
            0x801613EC => {
                p.cycles += 2;
                p.r[31] = 0x801613F4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8016164C;
                return;
            }
            0x801613F4 => {
                p.cycles += 3;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.pc = 0x80161480;
                return;
            }
            0x80161400 => {
                p.cycles += 3;
                p.w32(p.r[17].wrapping_add(0x00000068), p.r[19]);
                p.pc = 0x80161498;
                return;
            }
            0x8016140C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80161430 } else { 0x80161420 };
            }
            0x80161420 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                let b_taken = p.r[2] != p.r[20];
                p.pc = if b_taken { 0x80161498 } else { 0x80161430 };
                if b_taken { return; }
            }
            0x80161430 => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000004E8));
                                p.r[5] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 29 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x80161468 } else { 0x80161448 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161448(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80161448 => {
                p.cycles += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4F8);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[17]);
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.w32(p.r[28].wrapping_add(0x000004E8), p.r[5]);
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x80161498;
            }
            0x80161468 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80161478;
                p.pc = 0x80161148;
                return;
            }
            0x80161478 => {
                p.cycles += 2;
                p.r[31] = 0x80161480;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8016164C;
                return;
            }
            0x80161480 => {
                p.cycles += 2;
                p.r[31] = 0x80161488;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80160A74;
                return;
            }
            0x80161488 => {
                p.cycles += 2;
                p.r[31] = 0x80161490;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801608E4;
                return;
            }
            0x80161490 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x1;
                p.r[17] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80161498;
            }
            0x80161498 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.pc = if b_taken { 0x80161358 } else { 0x801614A0 };
                if b_taken { return; }
            }
            0x801614A0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000068));
                                let b_taken = p.r[2] != p.r[20];
                p.pc = if b_taken { 0x801614B4 } else { 0x801614B0 };
            }
            0x801614B0 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x00000068), p.r[19]);
                p.pc = 0x801614B4;
            }
            0x801614B4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000068));
                                let b_taken = p.r[2] != p.r[19];
                p.pc = if b_taken { 0x801614E0 } else { 0x801614C4 };
            }
            0x801614C4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000500));
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.w32(p.r[28].wrapping_add(0x00000500), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[17]);
                p.pc = 0x801614E0;
            }
            0x801614E0 => {
                p.cycles += 3;
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.pc = 0x80161358;
                return;
            }
            0x801614EC => {
                p.cycles += 4;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000500));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801614FC;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFFF);
                p.pc = 0x801618C8;
                return;
            }
            0x801614FC => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000500));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000004FC));
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8016157C } else { 0x80161514 };
                if b_taken { return; }
            }
            0x80161514 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 2;
                p.pc = if b_taken { 0x80161568 } else { 0x80161520 };
                if b_taken { return; }
            }
            0x80161520 => {
                p.cycles += 1;
                p.r[16] = p.r[2].wrapping_add(p.r[21]);
                p.pc = 0x80161524;
            }
            0x80161524 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x80161530;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80161148;
                return;
            }
            0x80161530 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x8016153C;
                p.pc = 0x8016164C;
                return;
            }
            0x8016153C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x80161548;
                p.pc = 0x80160A74;
                return;
            }
            0x80161548 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x80161554;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x801608E4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161554(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80161554 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000500));
                                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80161524 } else { 0x80161568 };
                if b_taken { return; }
            }
            0x80161568 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004FC));
                                p.w32(p.r[28].wrapping_add(0x00000500), p.r[2]);
                p.pc = 0x8016159C;
            }
            0x8016157C => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000004E8));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80161594 } else { 0x80161590 };
            }
            0x80161590 => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80161594;
            }
            0x80161594 => {
                p.cycles += 2;
                p.w32(p.r[28].wrapping_add(0x000004E4), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000004E0), p.r[3]);
                p.pc = 0x8016159C;
            }
            0x8016159C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004E8));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80161610 } else { 0x801615AC };
            }
            0x801615AC => {
                p.cycles += 5;
                p.r[17] = p.r32(p.r[28].wrapping_add(0x000004E0));
                                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 2;
                p.pc = if b_taken { 0x80161610 } else { 0x801615C0 };
            }
            0x801615C0 => {
                p.cycles += 3;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0xFFFFF4F8);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x801615CC;
            }
            0x801615CC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x801615D8;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80161148;
                return;
            }
            0x801615D8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x801615E4;
                p.pc = 0x8016164C;
                return;
            }
            0x801615E4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x801615F0;
                p.pc = 0x80160A74;
                return;
            }
            0x801615F0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x801615FC;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = 0x801608E4;
                return;
            }
            0x801615FC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004E8));
                                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801615CC } else { 0x80161610 };
                if p.cycles >= p.next_event { return; }
            }
            0x80161610 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000004E4));
                                p.w32(p.r[28].wrapping_add(0x000004E8), p.r[2]);
                p.r[31] = 0x80161624;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80161918;
                return;
            }
            0x80161624 => {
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
            0x8016164C => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000002C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80161674 } else { 0x80161668 };
            }
            0x80161668 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[5].wrapping_add(0x0000002C));
                p.r[31] = 0x80161674;
                p.pc = 0x8015FDA0;
                return;
            }
            0x80161674 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80161684 => {
                p.cycles += 11;
                p.r[5] = p.r[5] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[6] = p.r[6] << 2;
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                                p.w32(p.r[5].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[3]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801616B0 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.r[2] = if (p.r[20] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80161790 } else { 0x801616E8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801616e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801616E8 => {
                p.cycles += 5;
                p.r[6] = p.r[20].wrapping_add(p.r[21]);
                p.r[2] = p.r[6] >> 31;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[31] = 0x801616FC;
                p.r[6] = ((p.r[6] as i32) >> 1) as u32;
                p.pc = 0x80161684;
                return;
            }
            0x801616FC => {
                p.cycles += 5;
                p.r[17] = p.r[20].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80161764 } else { 0x80161710 };
            }
            0x80161710 => {
                p.cycles += 4;
                p.r[2] = p.r[17] << 2;
                p.r[22] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[16] << 2;
                p.r[18] = p.r[2].wrapping_add(p.r[19]);
                p.pc = 0x80161720;
            }
            0x80161720 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000070));
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000070));
                                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80161750 } else { 0x80161740 };
            }
            0x80161740 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80161750;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80161684;
                return;
            }
            0x80161750 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80161720 } else { 0x80161760 };
                if p.cycles >= p.next_event { return; }
            }
            0x80161760 => {
                p.cycles += 1;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80161764;
            }
            0x80161764 => {
                p.cycles += 3;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80161770;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80161684;
                return;
            }
            0x80161770 => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80161780;
                p.r[6] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.pc = 0x801616B0;
                return;
            }
            0x80161780 => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x80161790;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.pc = 0x801616B0;
                return;
            }
            0x80161790 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x801617BC => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[6].wrapping_add(0u32);
                p.r[2] = if (p.r[20] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8016189C } else { 0x801617F4 };
                if b_taken { return; }
            }
            0x801617F4 => {
                p.cycles += 5;
                p.r[6] = p.r[20].wrapping_add(p.r[21]);
                p.r[2] = p.r[6] >> 31;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                p.r[31] = 0x80161808;
                p.r[6] = ((p.r[6] as i32) >> 1) as u32;
                p.pc = 0x80161684;
                return;
            }
            0x80161808 => {
                p.cycles += 5;
                p.r[17] = p.r[20].wrapping_add(0u32);
                p.r[16] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80161870 } else { 0x8016181C };
            }
            0x8016181C => {
                p.cycles += 4;
                p.r[2] = p.r[17] << 2;
                p.r[22] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[16] << 2;
                p.r[18] = p.r[2].wrapping_add(p.r[19]);
                p.pc = 0x8016182C;
            }
            0x8016182C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[4] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = if p.r[2] < p.r[4] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8016185C } else { 0x8016184C };
            }
            0x8016184C => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8016185C;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80161684;
                return;
            }
            0x8016185C => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[21] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8016182C } else { 0x8016186C };
                if p.cycles >= p.next_event { return; }
            }
            0x8016186C => {
                p.cycles += 1;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80161870;
            }
            0x80161870 => {
                p.cycles += 3;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8016187C;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80161684;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8016187c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8016187C => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x8016188C;
                p.r[6] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.pc = 0x801617BC;
                return;
            }
            0x8016188C => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0x00000001);
                p.r[31] = 0x8016189C;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.pc = 0x801617BC;
                return;
            }
            0x8016189C => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x801618C8 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x801618EC;
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.pc = 0x801616B0;
                return;
            }
            0x801618EC => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801618FC;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801617BC;
                return;
            }
            0x801618FC => {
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
            0x80161918 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000500));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.pc = if b_taken { 0x80161960 } else { 0x8016193C };
            }
            0x8016193C => {
                p.cycles += 1;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80161940;
            }
            0x80161940 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[31] = 0x8016194C;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = 0x80160CCC;
                return;
            }
            0x8016194C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000500));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80161940 } else { 0x80161960 };
                if p.cycles >= p.next_event { return; }
            }
            0x80161960 => {
                p.cycles += 2;
                p.r[31] = 0x80161968;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = 0x801612A8;
                return;
            }
            0x80161968 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000500));
                                let b_taken = (p.r[3] as i32) <= 0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80161994 } else { 0x80161978 };
            }
            0x80161978 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.w32(p.r[2].wrapping_add(0x00000068), 0u32);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80161978 } else { 0x80161994 };
                if p.cycles >= p.next_event { return; }
            }
            0x80161994 => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801619B0 => {
                p.cycles += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFF570);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801619CC => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFEB10));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x801619FC } else { 0x801619E4 };
            }
            0x801619E4 => {
                p.cycles += 4;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), p.r[3]);
                p.r[31] = 0x801619F4;
                p.pc = 0x8015AD64;
                return;
            }
            0x801619F4 => {
                p.cycles += 2;
                p.r[1] = 0x801B0000;
                p.w32(p.r[1].wrapping_add(0xFFFFEB10), 0u32);
                p.pc = 0x801619FC;
            }
            0x801619FC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.pc = j_tgt;
                return;
            }
            0x80161A0C => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(0x00002D70);
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x80161A4C } else { 0x80161A44 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161a44(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80161A44 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80161C34;
            }
            0x80161A4C => {
                p.cycles += 3;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80161A58;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8015D334;
                return;
            }
            0x80161A58 => {
                p.cycles += 48;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D57)) as u32;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[17].wrapping_add(p.r[3]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000000), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000004)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000005)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.pc = 0x80161B18;
            }
            0x80161B18 => {
                p.cycles += 71;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000007)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000008), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000009)) as u32;
                                p.w8(p.r[16].wrapping_add(0x00000009), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000A), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000B)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000B), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000C)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000D)) as u32;
                                p.w8(p.r[16].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = 0x801B0000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00002B1C));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000010)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000012)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000014)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[3] = p.r16(p.r[3].wrapping_add(0x00000016)) as u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[3] as u16);
                p.pc = 0x80161C34;
            }
            0x80161C34 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                p.pc = j_tgt;
                return;
            }
            0x80161C48 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x17;
                p.r[31] = 0x80161C60;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80161C70;
                return;
            }
            0x80161C60 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80161C70 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[30] = p.r[7].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[18] = if p.r[17] < 0x00000001 { 1 } else { 0 };
                p.pc = if b_taken { 0x80161CB8 } else { 0x80161CB4 };
            }
            0x80161CB4 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80161CB8;
            }
            0x80161CB8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 24 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[23] as i32) < 24 { 1 } else { 0 };
                p.pc = if b_taken { 0x80161CE0 } else { 0x80161CC4 };
            }
            0x80161CC4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80161CD0 } else { 0x80161CCC };
            }
            0x80161CCC => {
                p.cycles += 1;
                p.r[23] = 0u32 | 0x17;
                p.pc = 0x80161CD0;
            }
            0x80161CD0 => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) < 0;
                p.r[2] = if (p.r[23] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x80161CE0 } else { 0x80161CD8 };
            }
            0x80161CD8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80161CE8 } else { 0x80161CE0 };
            }
            0x80161CE0 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFD);
                p.pc = 0x801622A4;
                return;
            }
            0x80161CE8 => {
                p.cycles += 4;
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[2] = if (p.r[20] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80162240 } else { 0x80161CF8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161cf8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80161CF8 => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << (p.r[20] & 31);
                p.r[2] = p.r[2] & p.r[3];
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80162230 } else { 0x80161D0C };
                if b_taken { return; }
            }
            0x80161D0C => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[19] = p.r[20] << 3;
                p.pc = if b_taken { 0x80161D20 } else { 0x80161D14 };
            }
            0x80161D14 => {
                p.cycles += 3;
                p.r[2] = p.r[17] & 0x10;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80161D38 } else { 0x80161D20 };
            }
            0x80161D20 => {
                p.cycles += 6;
                p.r[2] = p.r[20] << 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0xFFFFE0DC));
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[2].wrapping_add(0x00000004), p.r[4] as u16);
                p.pc = 0x80161D38;
            }
            0x80161D38 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x40;
                p.pc = if b_taken { 0x80161D48 } else { 0x80161D40 };
            }
            0x80161D40 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80161D60 } else { 0x80161D48 };
            }
            0x80161D48 => {
                p.cycles += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[20] << 1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFE15C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00000000), p.r[3] as u16);
                p.pc = 0x80161D60;
            }
            0x80161D60 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[20] << 1;
                p.pc = if b_taken { 0x80161D74 } else { 0x80161D68 };
            }
            0x80161D68 => {
                p.cycles += 3;
                p.r[2] = p.r[17] & 0x20;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] << 1;
                p.pc = if b_taken { 0x80161DB0 } else { 0x80161D74 };
            }
            0x80161D74 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(0xFFFFE15C);
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r16(p.r[1].wrapping_add(0x00000000)) as u32;
                p.r[7] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r[5] >> 8;
                p.r[5] = p.r[5] & 0xFF;
                p.r[6] = p.r[7] >> 8;
                p.r[31] = 0x80161D9C;
                p.r[7] = p.r[7] & 0xFF;
                p.pc = 0x8016236C;
                return;
            }
            0x80161D9C => {
                p.cycles += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0xFFFFE0DC));
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w16(p.r[3].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x80161DB0;
            }
            0x80161DB0 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x80;
                p.pc = if b_taken { 0x80161DC0 } else { 0x80161DB8 };
            }
            0x80161DB8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80161DCC } else { 0x80161DC0 };
            }
            0x80161DC0 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80161DCC;
                p.r[4] = p.r[19] | 0x3;
                p.pc = 0x80147B30;
                return;
            }
            0x80161DCC => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x800;
                p.pc = if b_taken { 0x80161DE4 } else { 0x80161DD4 };
            }
            0x80161DD4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x100;
                p.pc = if b_taken { 0x80161E4C } else { 0x80161DDC };
                if b_taken { return; }
            }
            0x80161DDC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80161E08 } else { 0x80161DE4 };
                if b_taken { return; }
            }
            0x80161DE4 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x80161E04 } else { 0x80161DF4 };
                if b_taken { return; }
            }
            0x80161DF4 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80161E08 } else { 0x80161DFC };
                if b_taken { return; }
            }
            0x80161DFC => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x80;
                p.pc = 0x80161E08;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161e04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80161E04 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80161E08;
            }
            0x80161E08 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000030)) as u32;
                                p.r[2] = if p.r[2] < 0x00000080 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0x7F;
                p.pc = if b_taken { 0x80161E20 } else { 0x80161E1C };
            }
            0x80161E1C => {
                p.cycles += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000030)) as u32;
                p.pc = 0x80161E20;
            }
            0x80161E20 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                                p.r[4] = p.r[2] & 0xFF;
                p.r[2] = p.r[6] | p.r[5];
                p.r[2] = p.r[2] << 8;
                p.r[2] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.pc = 0x80161E4C;
            }
            0x80161E4C => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x1000;
                p.pc = if b_taken { 0x80161E5C } else { 0x80161E54 };
            }
            0x80161E54 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80161E9C } else { 0x80161E5C };
            }
            0x80161E5C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000032)) as u32;
                                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0xF;
                p.pc = if b_taken { 0x80161E74 } else { 0x80161E70 };
            }
            0x80161E70 => {
                p.cycles += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000032)) as u32;
                p.pc = 0x80161E74;
            }
            0x80161E74 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                                p.r[4] = p.r[2] & 0xFF0F;
                p.r[2] = p.r[6] << 4;
                p.r[2] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.pc = 0x80161E9C;
            }
            0x80161E9C => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x8000;
                p.pc = if b_taken { 0x80161EAC } else { 0x80161EA4 };
            }
            0x80161EA4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80161EE8 } else { 0x80161EAC };
            }
            0x80161EAC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000038)) as u32;
                                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0xF;
                p.pc = if b_taken { 0x80161EC4 } else { 0x80161EC0 };
            }
            0x80161EC0 => {
                p.cycles += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000038)) as u32;
                p.pc = 0x80161EC4;
            }
            0x80161EC4 => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] & 0xFFF0;
                p.r[2] = p.r[6] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x00000008), p.r[2] as u16);
                p.pc = 0x80161EE8;
            }
            0x80161EE8 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x2000;
                p.pc = if b_taken { 0x80161F00 } else { 0x80161EF0 };
            }
            0x80161EF0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x200;
                p.pc = if b_taken { 0x80161F94 } else { 0x80161EF8 };
                if b_taken { return; }
            }
            0x80161EF8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80161F50 } else { 0x80161F00 };
                if b_taken { return; }
            }
            0x80161F00 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                p.pc = if b_taken { 0x80161F4C } else { 0x80161F10 };
                if b_taken { return; }
            }
            0x80161F10 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80161F28 } else { 0x80161F18 };
                if b_taken { return; }
            }
            0x80161F18 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80161F50 } else { 0x80161F20 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80161f20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80161F20 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x100;
                p.pc = 0x80161F50;
            }
            0x80161F28 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x5;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x80161F44 } else { 0x80161F34 };
            }
            0x80161F34 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[5] = 0u32 | 0x300;
                p.pc = if b_taken { 0x80161F50 } else { 0x80161F3C };
            }
            0x80161F3C => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x100;
                p.pc = 0x80161F50;
            }
            0x80161F44 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x200;
                p.pc = 0x80161F50;
            }
            0x80161F4C => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x100;
                p.pc = 0x80161F50;
            }
            0x80161F50 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000034)) as u32;
                                p.r[2] = if p.r[2] < 0x00000080 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0x7F;
                p.pc = if b_taken { 0x80161F68 } else { 0x80161F64 };
            }
            0x80161F64 => {
                p.cycles += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000034)) as u32;
                p.pc = 0x80161F68;
            }
            0x80161F68 => {
                p.cycles += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000A)) as u32;
                                p.r[4] = p.r[2] & 0x3F;
                p.r[2] = p.r[6] | p.r[5];
                p.r[2] = p.r[2] << 6;
                p.r[2] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x80161F94;
            }
            0x80161F94 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[17] & 0x4000;
                p.pc = if b_taken { 0x80161FAC } else { 0x80161F9C };
            }
            0x80161F9C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0x400;
                p.pc = if b_taken { 0x80162010 } else { 0x80161FA4 };
            }
            0x80161FA4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80161FD0 } else { 0x80161FAC };
            }
            0x80161FAC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x80161FCC } else { 0x80161FBC };
            }
            0x80161FBC => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80161FD0 } else { 0x80161FC4 };
            }
            0x80161FC4 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x20;
                p.pc = 0x80161FD0;
            }
            0x80161FCC => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80161FD0;
            }
            0x80161FD0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000036)) as u32;
                                p.r[2] = if p.r[2] < 0x00000020 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = 0u32 | 0x1F;
                p.pc = if b_taken { 0x80161FE8 } else { 0x80161FE4 };
            }
            0x80161FE4 => {
                p.cycles += 1;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000036)) as u32;
                p.pc = 0x80161FE8;
            }
            0x80161FE8 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0xFFFFE0DC));
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000A)) as u32;
                                p.r[4] = p.r[2] & 0xFFC0;
                p.r[2] = p.r[6] | p.r[5];
                p.r[2] = p.r[4] | p.r[2];
                p.w16(p.r[3].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x80162010;
            }
            0x80162010 => {
                p.cycles += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[2] = p.r[19] << 1;
                p.pc = if b_taken { 0x80162028 } else { 0x80162018 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

