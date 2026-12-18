// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80126904 {
        if v_pc >= 0x801256D4 && v_pc <= 0x801257F0 { f_801256d4(p); return; }
        if v_pc >= 0x80125800 && v_pc <= 0x80125A04 { f_80125800(p); return; }
        if v_pc >= 0x80125A18 && v_pc <= 0x80125CA4 { f_80125a18(p); return; }
        if v_pc >= 0x80125CAC && v_pc <= 0x80125F60 { f_80125cac(p); return; }
        if v_pc >= 0x80125F70 && v_pc <= 0x80126184 { f_80125f70(p); return; }
        if v_pc >= 0x801261C8 && v_pc <= 0x80126454 { f_801261c8(p); return; }
        if v_pc >= 0x80126464 && v_pc <= 0x8012663C { f_80126464(p); return; }
        if v_pc >= 0x80126654 && v_pc <= 0x801268EC { f_80126654(p); return; }
    } else {
        if v_pc >= 0x80126904 && v_pc <= 0x80126AA8 { f_80126904(p); return; }
        if v_pc >= 0x80126AC0 && v_pc <= 0x80126BAC { f_80126ac0(p); return; }
        if v_pc >= 0x80126BB8 && v_pc <= 0x80126D14 { f_80126bb8(p); return; }
        if v_pc >= 0x80126D6C && v_pc <= 0x80126E54 { f_80126d6c(p); return; }
        if v_pc >= 0x80126E5C && v_pc <= 0x80126F58 { f_80126e5c(p); return; }
        if v_pc >= 0x80126F60 && v_pc <= 0x80127090 { f_80126f60(p); return; }
        if v_pc >= 0x801270A8 && v_pc <= 0x801272A8 { f_801270a8(p); return; }
        if v_pc >= 0x801272B0 && v_pc <= 0x8012742C { f_801272b0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801256d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801256D4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801256F4 } else { 0x801256E0 };
            }
            0x801256E0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x801256EC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x801256EC => {
                p.cycles += 2;
                p.pc = 0x80125700;
            }
            0x801256F4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x80125700;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801117B4;
                return;
            }
            0x80125700 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[31] = 0x8012570C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x8012570C => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000006BC));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[31] = 0x8012571C;
                p.r[4] = 0u32 | 0x4;
                p.pc = 0x80112C90;
                return;
            }
            0x8012571C => {
                p.cycles += 3;
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801256B4 } else { 0x80125728 };
                if b_taken { return; }
            }
            0x80125728 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1FA;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801257A8 } else { 0x80125740 };
            }
            0x80125740 => {
                p.cycles += 2;
                p.r[31] = 0x80125748;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80118F38;
                return;
            }
            0x80125748 => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32 | 0x4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80125764;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x80125764 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = 0x80125770;
            }
            0x80125770 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x199;
                p.r[6] = 0u32 | 0x199;
                p.r[31] = 0x80125780;
                p.r[7] = 0u32 | 0x199;
                p.pc = 0x8010BDE8;
                return;
            }
            0x80125780 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[2]);
                p.r[4] = 0u32 | 0x4;
                p.r[31] = 0x80125790;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80112C90;
                return;
            }
            0x80125790 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x80125770 } else { 0x801257A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801257A0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80125824;
                return;
            }
            0x801257A8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1FB;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80125824 } else { 0x801257C0 };
                if b_taken { return; }
            }
            0x801257C0 => {
                p.cycles += 2;
                p.r[31] = 0x801257C8;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80118F38;
                return;
            }
            0x801257C8 => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32 | 0x5;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801257E4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x801257E4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = 0x801257F0;
            }
            0x801257F0 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x199;
                p.r[6] = 0u32 | 0x199;
                p.r[31] = 0x80125800;
                p.r[7] = 0u32 | 0x199;
                p.pc = 0x8010BDE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125800(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80125800 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000006BC), p.r[2]);
                p.r[4] = 0u32 | 0x4;
                p.r[31] = 0x80125810;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80112C90;
                return;
            }
            0x80125810 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000008);
                p.pc = if b_taken { 0x801257F0 } else { 0x80125820 };
                if b_taken { return; }
            }
            0x80125820 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80125824;
            }
            0x80125824 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80125844 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80125850;
            }
            0x80125850 => {
                p.cycles += 10;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00000E58), p.r[5] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00000E8C), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x80125850 } else { 0x80125878 };
                if p.cycles >= p.next_event { return; }
            }
            0x80125878 => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x000001E4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000001E8), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80125888 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001E4));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[20].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = if (p.r[4] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80125980 } else { 0x801258C0 };
            }
            0x801258C0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x9;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[4] << 4;
                p.pc = if b_taken { 0x80125980 } else { 0x801258D4 };
            }
            0x801258D4 => {
                p.cycles += 6;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x00000E54);
                p.r[31] = 0x801258EC;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x8014952C;
                return;
            }
            0x801258EC => {
                p.cycles += 5;
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80125980 } else { 0x80125900 };
            }
            0x80125900 => {
                p.cycles += 6;
                p.w16(p.r[16].wrapping_add(0x00000004), p.r[19] as u16);
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[18] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[31] = 0x80125918;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801495A8;
                return;
            }
            0x80125918 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[31] = 0x80125924;
                p.pc = 0x80149444;
                return;
            }
            0x80125924 => {
                p.cycles += 14;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001E4));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00001770);
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.r[31] = 0x8012595C;
                p.pc = 0x80125A18;
                return;
            }
            0x8012595C => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[20] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80125970;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80124384;
                return;
            }
            0x80125970 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001E4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000001E4), p.r[2]);
                p.pc = 0x80125980;
            }
            0x80125980 => {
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
            0x801259A4 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4] << 4;
                p.r[16] = p.r[16].wrapping_sub(p.r[4]);
                p.r[16] = p.r[16] << 2;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00000E54);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.r[31] = 0x801259E4;
                p.pc = 0x80125A18;
                return;
            }
            0x801259E4 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0u32 | 0x1;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80125A04;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x80125A04 => {
                p.cycles += 5;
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

pub fn f_80125a18(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80125A18 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80125A3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80129AF8;
                return;
            }
            0x80125A3C => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x0000000B { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80126434 } else { 0x80125A4C };
                if b_taken { return; }
            }
            0x80125A4C => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF5C8));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80125A64 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80125A94 } else { 0x80125A7C };
            }
            0x80125A7C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80125BB8 } else { 0x80125A94 };
            }
            0x80125A94 => {
                p.cycles += 2;
                p.r[31] = 0x80125A9C;
                p.pc = 0x80138888;
                return;
            }
            0x80125A9C => {
                p.cycles += 3;
                p.r[5] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80125AAC } else { 0x80125AA8 };
            }
            0x80125AA8 => {
                p.cycles += 1;
                p.r[2] = p.r[5].wrapping_add(0x00000003);
                p.pc = 0x80125AAC;
            }
            0x80125AAC => {
                p.cycles += 4;
                p.r[19] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = p.r[19] << 2;
                p.r[31] = 0x80125ABC;
                p.r[19] = p.r[5].wrapping_sub(p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x80125ABC => {
                p.cycles += 19;
                p.r[17] = 0xA03C0000;
                p.r[17] = p.r[17] | 0x1689;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003DB8));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x80125B08;
                p.pc = 0x80138888;
                return;
            }
            0x80125B08 => {
                p.cycles += 44;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003DBC));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DC0));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DC4));
                                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DC8));
                                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DCC));
                                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80126424;
                return;
            }
            0x80125BB8 => {
                p.cycles += 2;
                p.r[31] = 0x80125BC0;
                p.pc = 0x80138888;
                return;
            }
            0x80125BC0 => {
                p.cycles += 3;
                p.r[5] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80125BD0 } else { 0x80125BCC };
            }
            0x80125BCC => {
                p.cycles += 1;
                p.r[2] = p.r[5].wrapping_add(0x00000003);
                p.pc = 0x80125BD0;
            }
            0x80125BD0 => {
                p.cycles += 4;
                p.r[19] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = p.r[19] << 2;
                p.r[31] = 0x80125BE0;
                p.r[19] = p.r[5].wrapping_sub(p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x80125BE0 => {
                p.cycles += 19;
                p.r[17] = 0xA03C0000;
                p.r[17] = p.r[17] | 0x1689;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003E18));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x80125C2C;
                p.pc = 0x80138888;
                return;
            }
            0x80125C2C => {
                p.cycles += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003E1C));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E20));
                p.pc = 0x801263F4;
                return;
            }
            0x80125C74 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80125CA4 } else { 0x80125C8C };
            }
            0x80125C8C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80125D8C } else { 0x80125CA4 };
                if b_taken { return; }
            }
            0x80125CA4 => {
                p.cycles += 2;
                p.r[31] = 0x80125CAC;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125cac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80125CAC => {
                p.cycles += 48;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[6] = p.hi;
                p.r[19] = p.r[6].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E48));
                                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E4C));
                                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E50));
                                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E54));
                                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E58));
                                p.pc = 0x80125D6C;
            }
            0x80125D6C => {
                p.cycles += 8;
                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E5C));
                                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80126424;
                return;
            }
            0x80125D8C => {
                p.cycles += 2;
                p.r[31] = 0x80125D94;
                p.r[17] = 0xA03C0000;
                p.pc = 0x80138888;
                return;
            }
            0x80125D94 => {
                p.cycles += 12;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[17] = p.r[17] | 0x1689;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = ((p.r[6] as i32) >> 1) as u32;
                p.r[19] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[31] = 0x80125DC4;
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x80125DC4 => {
                p.cycles += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003E90));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x80125E08;
                p.pc = 0x80138888;
                return;
            }
            0x80125E08 => {
                p.cycles += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003E94));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E98));
                p.pc = 0x801263F4;
                return;
            }
            0x80125E50 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80125E80 } else { 0x80125E68 };
            }
            0x80125E68 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80125F48 } else { 0x80125E80 };
            }
            0x80125E80 => {
                p.cycles += 2;
                p.r[31] = 0x80125E88;
                p.pc = 0x80138888;
                return;
            }
            0x80125E88 => {
                p.cycles += 48;
                p.r[19] = p.r[2] & 0x1;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[3] = p.r[19] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ECC));
                                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED0));
                                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED4));
                                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED8));
                                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003EDC));
                                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003EE0));
                                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80126424;
                return;
            }
            0x80125F48 => {
                p.cycles += 2;
                p.r[31] = 0x80125F50;
                p.pc = 0x80138888;
                return;
            }
            0x80125F50 => {
                p.cycles += 3;
                p.r[5] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80125F60 } else { 0x80125F5C };
            }
            0x80125F5C => {
                p.cycles += 1;
                p.r[2] = p.r[5].wrapping_add(0x00000003);
                p.pc = 0x80125F60;
            }
            0x80125F60 => {
                p.cycles += 4;
                p.r[19] = ((p.r[2] as i32) >> 2) as u32;
                p.r[2] = p.r[19] << 2;
                p.r[31] = 0x80125F70;
                p.r[19] = p.r[5].wrapping_sub(p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80125f70(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80125F70 => {
                p.cycles += 19;
                p.r[17] = 0xA03C0000;
                p.r[17] = p.r[17] | 0x1689;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003EFC));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x80125FBC;
                p.pc = 0x80138888;
                return;
            }
            0x80125FBC => {
                p.cycles += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F00));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F04));
                p.pc = 0x801263F4;
                return;
            }
            0x80126004 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80126058 } else { 0x8012601C };
            }
            0x8012601C => {
                p.cycles += 15;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F38));
                                p.w32(p.r[3].wrapping_add(0x000000A8), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F3C));
                                p.w32(p.r[3].wrapping_add(0x000000AC), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[2] = 0x80160000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00003F40));
                p.pc = 0x801263F4;
                return;
            }
            0x80126058 => {
                p.cycles += 2;
                p.r[31] = 0x80126060;
                p.r[17] = 0xA03C0000;
                p.pc = 0x80138888;
                return;
            }
            0x80126060 => {
                p.cycles += 12;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[17] = p.r[17] | 0x1689;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = ((p.r[6] as i32) >> 1) as u32;
                p.r[19] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[31] = 0x80126090;
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x80126090 => {
                p.cycles += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F50));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x801260D4;
                p.pc = 0x80138888;
                return;
            }
            0x801260D4 => {
                p.cycles += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F54));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F58));
                p.pc = 0x801263F4;
                return;
            }
            0x8012611C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012614C } else { 0x80126134 };
            }
            0x80126134 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80126278 } else { 0x8012614C };
                if b_taken { return; }
            }
            0x8012614C => {
                p.cycles += 2;
                p.r[31] = 0x80126154;
                p.r[17] = 0xA03C0000;
                p.pc = 0x80138888;
                return;
            }
            0x80126154 => {
                p.cycles += 12;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[17] = p.r[17] | 0x1689;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = ((p.r[6] as i32) >> 1) as u32;
                p.r[19] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[31] = 0x80126184;
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x80126184 => {
                p.cycles += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F8C));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x801261C8;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801261c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801261C8 => {
                p.cycles += 44;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00003F90));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F94));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F98));
                                p.w32(p.r[18].wrapping_add(0x0000000C), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F9C));
                                p.w32(p.r[18].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003FA0));
                                p.w32(p.r[18].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80126424;
            }
            0x80126278 => {
                p.cycles += 2;
                p.r[31] = 0x80126280;
                p.r[17] = 0xA03C0000;
                p.pc = 0x80138888;
                return;
            }
            0x80126280 => {
                p.cycles += 13;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[17] = p.r[17] | 0x1689;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[4] = ((p.r[6] as i32) >> 2) as u32;
                p.r[19] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[19] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[19]);
                p.r[3] = p.r[3] << 1;
                p.r[31] = 0x801262B4;
                p.r[19] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80138888;
                return;
            }
            0x801262B4 => {
                p.cycles += 17;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004004));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x801262F8;
                p.pc = 0x80138888;
                return;
            }
            0x801262F8 => {
                p.cycles += 18;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004008));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x0000400C));
                p.pc = 0x801263F4;
            }
            0x80126340 => {
                p.cycles += 2;
                p.r[31] = 0x80126348;
                p.pc = 0x80138888;
                return;
            }
            0x80126348 => {
                p.cycles += 3;
                p.r[5] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) >= 0;
                p.pc = if b_taken { 0x80126358 } else { 0x80126354 };
            }
            0x80126354 => {
                p.cycles += 1;
                p.r[2] = p.r[5].wrapping_add(0x00000007);
                p.pc = 0x80126358;
            }
            0x80126358 => {
                p.cycles += 4;
                p.r[19] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = p.r[19] << 3;
                p.r[31] = 0x80126368;
                p.r[19] = p.r[5].wrapping_sub(p.r[2]);
                p.pc = 0x80138888;
                return;
            }
            0x80126368 => {
                p.cycles += 19;
                p.r[17] = 0xA03C0000;
                p.r[17] = p.r[17] | 0x1689;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[16] = p.r[19] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x0000407C));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000A8), p.r[4]);
                p.r[31] = 0x801263B4;
                p.pc = 0x80138888;
                return;
            }
            0x801263B4 => {
                p.cycles += 16;
                p.op_mult(p.r[2], p.r[17]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004080));
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[5].wrapping_add(0x000000AC), p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000038));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004084));
                p.pc = 0x801263F4;
            }
            0x801263F4 => {
                p.cycles += 11;
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A0), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000038));
                                p.w16(p.r[2].wrapping_add(0x000000A4), 0u32 as u16);
                p.pc = 0x80126420;
            }
            0x80126420 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x80126424;
            }
            0x80126424 => {
                p.cycles += 4;
                p.w8(p.r[18].wrapping_add(0x00000000), p.r[19] as u8);
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[2] as u8);
                p.w16(p.r[18].wrapping_add(0x00000008), 0u32 as u16);
                p.w8(p.r[18].wrapping_add(0x00000002), 0u32 as u8);
                p.pc = 0x80126434;
            }
            0x80126434 => {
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
            0x80126454 => {
                p.cycles += 4;
                p.r[2] = 0x80190000;
                p.r[2] = p.r[2].wrapping_add(0x00000E54);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126464(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80126464 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001E4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                let b_taken = (p.r[2] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.pc = if b_taken { 0x80127208 } else { 0x80126488 };
                if b_taken { return; }
            }
            0x80126488 => {
                p.cycles += 1;
                p.r[2] = p.r[19] << 4;
                p.pc = 0x8012648C;
            }
            0x8012648C => {
                p.cycles += 8;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x00000E54);
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x801264AC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800EF340;
                return;
            }
            0x801264AC => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < 201 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x801264EC } else { 0x801264CC };
            }
            0x801264CC => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x801264EC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x801264EC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x202;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012651C } else { 0x80126504 };
            }
            0x80126504 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801269F4 } else { 0x8012651C };
                if b_taken { return; }
            }
            0x8012651C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x801269F4 } else { 0x8012652C };
                if b_taken { return; }
            }
            0x8012652C => {
                p.cycles += 8;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8012654C;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x8012654C => {
                p.cycles += 27;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[5].wrapping_sub(p.r[4]);
                p.pc = if b_taken { 0x801265BC } else { 0x801265B8 };
            }
            0x801265B8 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x801265BC;
            }
            0x801265BC => {
                p.cycles += 2;
                p.r[31] = 0x801265C4;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x801265C4 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.r[31] = 0x801265E4;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x801265E4 => {
                p.cycles += 8;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126608 } else { 0x80126604 };
            }
            0x80126604 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126608;
            }
            0x80126608 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801269F4 } else { 0x80126614 };
                if b_taken { return; }
            }
            0x80126614 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126630 } else { 0x8012662C };
            }
            0x8012662C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126630;
            }
            0x80126630 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801269F4 } else { 0x8012663C };
                if b_taken { return; }
            }
            0x8012663C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2] ^ 0x1;
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[31] = 0x80126654;
                p.pc = 0x80129AF8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126654(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80126654 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80127208 } else { 0x80126664 };
                if b_taken { return; }
            }
            0x80126664 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF5F8));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8012667C => {
                p.cycles += 48;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DB8));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DBC));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.pc = 0x8012673C;
            }
            0x8012673C => {
                p.cycles += 6;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003DC0));
                p.pc = 0x801269D4;
                return;
            }
            0x80126754 => {
                p.cycles += 48;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E48));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E4C));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.pc = 0x80126814;
            }
            0x80126814 => {
                p.cycles += 6;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003E50));
                p.pc = 0x801269D4;
                return;
            }
            0x8012682C => {
                p.cycles += 48;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ECC));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED0));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.pc = 0x801268EC;
            }
            0x801268EC => {
                p.cycles += 6;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003ED4));
                p.pc = 0x801269D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126904(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80126904 => {
                p.cycles += 48;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F8C));
                                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F90));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.pc = 0x801269C4;
            }
            0x801269C4 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00003F94));
                p.pc = 0x801269D4;
            }
            0x801269D4 => {
                p.cycles += 2;
                                p.w32(p.r[17].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x801269DC;
            }
            0x801269DC => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w16(p.r[3].wrapping_add(0x000000A4), p.r[2] as u16);
                p.pc = 0x801269F4;
            }
            0x801269F4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80127060 } else { 0x80126A04 };
                if b_taken { return; }
            }
            0x80126A04 => {
                p.cycles += 2;
                p.r[31] = 0x80126A0C;
                p.pc = 0x8011CEDC;
                return;
            }
            0x80126A0C => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80126DB4 } else { 0x80126A18 };
                if b_taken { return; }
            }
            0x80126A18 => {
                p.cycles += 2;
                p.r[31] = 0x80126A20;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8011CA40;
                return;
            }
            0x80126A20 => {
                p.cycles += 10;
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80126A4C } else { 0x80126A48 };
            }
            0x80126A48 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80126A4C;
            }
            0x80126A4C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80126A5C } else { 0x80126A58 };
            }
            0x80126A58 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80126A5C;
            }
            0x80126A5C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126A6C } else { 0x80126A68 };
            }
            0x80126A68 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126A6C;
            }
            0x80126A6C => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80126AA8 } else { 0x80126A78 };
            }
            0x80126A78 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126A94 } else { 0x80126A90 };
            }
            0x80126A90 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126A94;
            }
            0x80126A94 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80126B54 } else { 0x80126AA0 };
                if b_taken { return; }
            }
            0x80126AA0 => {
                p.cycles += 2;
                p.pc = 0x80126AD0;
                return;
            }
            0x80126AA8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126AC4 } else { 0x80126AC0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126ac0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80126AC0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126AC4;
            }
            0x80126AC4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80126B54 } else { 0x80126AD0 };
            }
            0x80126AD0 => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80126AF4 } else { 0x80126AF0 };
            }
            0x80126AF0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80126AF4;
            }
            0x80126AF4 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126B04 } else { 0x80126B00 };
            }
            0x80126B00 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126B04;
            }
            0x80126B04 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80126B20 } else { 0x80126B10 };
            }
            0x80126B10 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80126B30;
            }
            0x80126B20 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80126B30;
            }
            0x80126B30 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126B3C } else { 0x80126B38 };
            }
            0x80126B38 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126B3C;
            }
            0x80126B3C => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80126B84 } else { 0x80126B4C };
            }
            0x80126B4C => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80126A04;
                return;
            }
            0x80126B54 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80126B74 } else { 0x80126B70 };
            }
            0x80126B70 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80126B74;
            }
            0x80126B74 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80126DAC } else { 0x80126B84 };
                if b_taken { return; }
            }
            0x80126B84 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80126BF8 } else { 0x80126B9C };
                if b_taken { return; }
            }
            0x80126B9C => {
                p.cycles += 2;
                p.r[31] = 0x80126BA4;
                p.pc = 0x800D1C18;
                return;
            }
            0x80126BA4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80126BC0 } else { 0x80126BAC };
                if b_taken { return; }
            }
            0x80126BAC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80126BB8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3550;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126bb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80126BB8 => {
                p.cycles += 2;
                p.pc = 0x80126BD0;
            }
            0x80126BC0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80126BD0;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3570;
                return;
            }
            0x80126BD0 => {
                p.cycles += 2;
                p.r[31] = 0x80126BD8;
                p.pc = 0x800D3590;
                return;
            }
            0x80126BD8 => {
                p.cycles += 2;
                p.r[31] = 0x80126BE0;
                p.r[16] = p.r[2] << 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x80126BE0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x19;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80126BF4;
                p.r[7] = 0u32 | 0x32;
                p.pc = 0x800D3334;
                return;
            }
            0x80126BF4 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x3;
                p.pc = 0x80126BF8;
            }
            0x80126BF8 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80126C08;
                p.r[7] = 0u32 | 0x2D;
                p.pc = 0x800D3334;
                return;
            }
            0x80126C08 => {
                p.cycles += 6;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000008), 0u32 as u16);
                p.r[31] = 0x80126C20;
                p.pc = 0x8011CEE8;
                return;
            }
            0x80126C20 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000006E6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126C3C } else { 0x80126C38 };
            }
            0x80126C38 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x80126C3C;
            }
            0x80126C3C => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80126C50;
                p.pc = 0x8011CB50;
                return;
            }
            0x80126C50 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x00000018);
                p.r[5] = p.r[2].wrapping_add(0x00000080);
                p.r[31] = 0x80126C60;
                p.r[6] = 0u32 | 0x20;
                p.pc = 0x80138878;
                return;
            }
            0x80126C60 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0u32 | 0x2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80126C80;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x80126C80 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80126CA4;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80119530;
                return;
            }
            0x80126CA4 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001E8));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x000001E8), p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = 0u32 | 0xA;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80126DAC } else { 0x80126CCC };
                if b_taken { return; }
            }
            0x80126CCC => {
                p.cycles += 2;
                p.r[31] = 0x80126CD4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80126CD4 => {
                p.cycles += 13;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x000007EC)) as u32;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000007EA)) as u32;
                p.r[4] = p.r16(p.r[5].wrapping_add(0x000007DA)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x80126D10 } else { 0x80126D08 };
            }
            0x80126D08 => {
                p.cycles += 2;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.pc = 0x80126D14;
            }
            0x80126D10 => {
                p.cycles += 1;
                p.r[2] = p.r[4].wrapping_add(0x00000005);
                p.pc = 0x80126D14;
            }
            0x80126D14 => {
                p.cycles += 22;
                p.w16(p.r[5].wrapping_add(0x000007DA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000186)) as u32;
                p.r[4] = 0x55550000;
                p.r[4] = p.r[4] | 0x5556;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000001F0));
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x000001F0), p.r[3]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80126D78 } else { 0x80126D6C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126d6c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80126D6C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000001F0));
                p.pc = 0x80126D88;
            }
            0x80126D78 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x80126D88;
            }
            0x80126D88 => {
                p.cycles += 4;
                p.w32(p.r[5].wrapping_add(0x000001F0), p.r[2]);
                p.r[4] = 0u32 | 0x22;
                p.r[31] = 0x80126D98;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800FBBC4;
                return;
            }
            0x80126D98 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x18;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80126DAC;
                p.r[7] = 0u32 | 0x41;
                p.pc = 0x800D3334;
                return;
            }
            0x80126DAC => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80126A04;
                return;
            }
            0x80126DB4 => {
                p.cycles += 1;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x80126DB8;
            }
            0x80126DB8 => {
                p.cycles += 2;
                p.r[31] = 0x80126DC0;
                p.pc = 0x8011D0E0;
                return;
            }
            0x80126DC0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80127060 } else { 0x80126DCC };
                if b_taken { return; }
            }
            0x80126DCC => {
                p.cycles += 2;
                p.r[31] = 0x80126DD4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x8011CA98;
                return;
            }
            0x80126DD4 => {
                p.cycles += 10;
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x80126E00 } else { 0x80126DFC };
            }
            0x80126DFC => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80126E00;
            }
            0x80126E00 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80126E10 } else { 0x80126E0C };
            }
            0x80126E0C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80126E10;
            }
            0x80126E10 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126E20 } else { 0x80126E1C };
            }
            0x80126E1C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126E20;
            }
            0x80126E20 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80126E5C } else { 0x80126E2C };
                if b_taken { return; }
            }
            0x80126E2C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126E48 } else { 0x80126E44 };
            }
            0x80126E44 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126E48;
            }
            0x80126E48 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80126F08 } else { 0x80126E54 };
                if b_taken { return; }
            }
            0x80126E54 => {
                p.cycles += 2;
                p.pc = 0x80126E84;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126e5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80126E5C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126E78 } else { 0x80126E74 };
            }
            0x80126E74 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126E78;
            }
            0x80126E78 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80126F08 } else { 0x80126E84 };
            }
            0x80126E84 => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80126EA8 } else { 0x80126EA4 };
            }
            0x80126EA4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80126EA8;
            }
            0x80126EA8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126EB8 } else { 0x80126EB4 };
            }
            0x80126EB4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126EB8;
            }
            0x80126EB8 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80126ED4 } else { 0x80126EC4 };
            }
            0x80126EC4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80126EE4;
            }
            0x80126ED4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x80126EE4;
            }
            0x80126EE4 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80126EF0 } else { 0x80126EEC };
            }
            0x80126EEC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80126EF0;
            }
            0x80126EF0 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80126F38 } else { 0x80126F00 };
            }
            0x80126F00 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80126DB8;
                return;
            }
            0x80126F08 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80126F28 } else { 0x80126F24 };
            }
            0x80126F24 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80126F28;
            }
            0x80126F28 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80127058 } else { 0x80126F38 };
                if b_taken { return; }
            }
            0x80126F38 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80126FAC } else { 0x80126F50 };
                if b_taken { return; }
            }
            0x80126F50 => {
                p.cycles += 2;
                p.r[31] = 0x80126F58;
                p.pc = 0x800D1C18;
                return;
            }
            0x80126F58 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80126F74 } else { 0x80126F60 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80126f60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80126F60 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80126F6C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3550;
                return;
            }
            0x80126F6C => {
                p.cycles += 2;
                p.pc = 0x80126F84;
            }
            0x80126F74 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80126F84;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3570;
                return;
            }
            0x80126F84 => {
                p.cycles += 2;
                p.r[31] = 0x80126F8C;
                p.pc = 0x800D3590;
                return;
            }
            0x80126F8C => {
                p.cycles += 2;
                p.r[31] = 0x80126F94;
                p.r[16] = p.r[2] << 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x80126F94 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x19;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80126FA8;
                p.r[7] = 0u32 | 0x32;
                p.pc = 0x800D3334;
                return;
            }
            0x80126FA8 => {
                p.cycles += 1;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80126FAC;
            }
            0x80126FAC => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000008), 0u32 as u16);
                p.r[31] = 0x80126FC0;
                p.pc = 0x8011D0EC;
                return;
            }
            0x80126FC0 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x80126FDC } else { 0x80126FD8 };
            }
            0x80126FD8 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                p.pc = 0x80126FDC;
            }
            0x80126FDC => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80126FEC;
                p.pc = 0x8011CB70;
                return;
            }
            0x80126FEC => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0x00000018);
                p.r[5] = p.r[2].wrapping_add(0x00000080);
                p.r[31] = 0x80126FFC;
                p.r[6] = 0u32 | 0x20;
                p.pc = 0x80138878;
                return;
            }
            0x80126FFC => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0u32 | 0x2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8012701C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x8012701C => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80127040;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80119530;
                return;
            }
            0x80127040 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x80127058;
            }
            0x80127058 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80126DB8;
                return;
            }
            0x80127060 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[16] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x801271B0 } else { 0x8012707C };
                if b_taken { return; }
            }
            0x8012707C => {
                p.cycles += 2;
                p.r[31] = 0x80127084;
                p.pc = 0x80129AF8;
                return;
            }
            0x80127084 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801270BC } else { 0x80127090 };
                if b_taken { return; }
            }
            0x80127090 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[16];
                p.pc = if b_taken { 0x801270BC } else { 0x801270A8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801270a8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801270A8 => {
                p.cycles += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x801270EC;
            }
            0x801270BC => {
                p.cycles += 12;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000018);
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[31] = 0x801270EC;
                p.pc = 0x80154118;
                return;
            }
            0x801270EC => {
                p.cycles += 20;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                p.r[31] = 0x8012713C;
                p.pc = 0x80129AF8;
                return;
            }
            0x8012713C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80127188 } else { 0x80127148 };
            }
            0x80127148 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80127188 } else { 0x80127160 };
            }
            0x80127160 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = 0u32 | 0xA;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80127188 } else { 0x80127178 };
            }
            0x80127178 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x00003F44);
                p.r[31] = 0x80127188;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80119174;
                return;
            }
            0x80127188 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 41 { 1 } else { 0 };
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x801271B0 } else { 0x801271AC };
            }
            0x801271AC => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.pc = 0x801271B0;
            }
            0x801271B0 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801271F4 } else { 0x801271C8 };
            }
            0x801271C8 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 301 { 1 } else { 0 };
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801271F4 } else { 0x801271EC };
            }
            0x801271EC => {
                p.cycles += 2;
                p.r[31] = 0x801271F4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801259A4;
                return;
            }
            0x801271F4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001E4));
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] << 4;
                p.pc = if b_taken { 0x8012648C } else { 0x80127208 };
                if b_taken { return; }
            }
            0x80127208 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80127228 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x00000E54);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80127380 } else { 0x80127260 };
                if b_taken { return; }
            }
            0x80127260 => {
                p.cycles += 6;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8012727C } else { 0x80127278 };
            }
            0x80127278 => {
                p.cycles += 1;
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x8012727C;
            }
            0x8012727C => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[31] = 0x8012728C;
                p.pc = 0x80140E04;
                return;
            }
            0x8012728C => {
                p.cycles += 7;
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32 | 0x205;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x80127304 } else { 0x801272A8 };
                if b_taken { return; }
            }
            0x801272A8 => {
                p.cycles += 2;
                p.r[31] = 0x801272B0;
                p.pc = 0x800D1C18;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801272b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801272B0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801272CC } else { 0x801272B8 };
            }
            0x801272B8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x801272C4;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3550;
                return;
            }
            0x801272C4 => {
                p.cycles += 2;
                p.pc = 0x801272DC;
            }
            0x801272CC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x801272DC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x800D3570;
                return;
            }
            0x801272DC => {
                p.cycles += 2;
                p.r[31] = 0x801272E4;
                p.pc = 0x800D3590;
                return;
            }
            0x801272E4 => {
                p.cycles += 2;
                p.r[31] = 0x801272EC;
                p.r[16] = p.r[2] << 1;
                p.pc = 0x800D35A0;
                return;
            }
            0x801272EC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x19;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80127300;
                p.r[7] = 0u32 | 0x32;
                p.pc = 0x800D3334;
                return;
            }
            0x80127300 => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80127304;
            }
            0x80127304 => {
                p.cycles += 8;
                p.r[5] = p.r[17].wrapping_add(0x00000018);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = 0u32 | 0x19;
                p.w16(p.r[17].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80127324;
                p.pc = 0x801409D4;
                return;
            }
            0x80127324 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[6] = 0u32 | 0x2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80127344;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80124384;
                return;
            }
            0x80127344 => {
                p.cycles += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[31] = 0x80127368;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80119530;
                return;
            }
            0x80127368 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000038));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x80127380;
            }
            0x80127380 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80127398 => {
                p.cycles += 27;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x14;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DBE), p.r[2] as u16);
                p.r[2] = 0u32 | 0x32;
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DC0), p.r[2] as u16);
                p.r[2] = 0u32.wrapping_add(0xFFFFB848);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000DC8), p.r[2]);
                p.r[2] = 0u32 | 0x32F0;
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000DCC), p.r[2]);
                p.r[2] = 0u32 | 0x730;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00000DB8), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w8(p.r[1].wrapping_add(0x00000DB9), 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w16(p.r[1].wrapping_add(0x00000DBC), 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000DC4), p.r[4]);
                p.r[1] = 0x80190000;
                p.w32(p.r[1].wrapping_add(0x00000DD0), p.r[2]);
                p.r[31] = 0x80127404;
                p.pc = 0x80138888;
                return;
            }
            0x80127404 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80127420 } else { 0x80127410 };
            }
            0x80127410 => {
                p.cycles += 2;
                p.r[31] = 0x80127418;
                p.pc = 0x80138888;
                return;
            }
            0x80127418 => {
                p.cycles += 2;
                p.pc = 0x8012742C;
            }
            0x80127420 => {
                p.cycles += 2;
                p.r[31] = 0x80127428;
                p.pc = 0x80138888;
                return;
            }
            0x80127428 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8012742C;
            }
            0x8012742C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80127438 } else { 0x80127434 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

