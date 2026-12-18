// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80114540 {
        if v_pc >= 0x801135B0 && v_pc <= 0x80113690 { f_801135b0(p); return; }
        if v_pc >= 0x801136B8 && v_pc <= 0x80113848 { f_801136b8(p); return; }
        if v_pc >= 0x80113850 && v_pc <= 0x80113A94 { f_80113850(p); return; }
        if v_pc >= 0x80113A9C && v_pc <= 0x80113B8C { f_80113a9c(p); return; }
        if v_pc >= 0x80113B9C && v_pc <= 0x80113D68 { f_80113b9c(p); return; }
        if v_pc >= 0x80113D78 && v_pc <= 0x80113F30 { f_80113d78(p); return; }
        if v_pc >= 0x80113FF0 && v_pc <= 0x80114284 { f_80113ff0(p); return; }
        if v_pc >= 0x801142B0 && v_pc <= 0x801144F8 { f_801142b0(p); return; }
    } else {
        if v_pc >= 0x80114540 && v_pc <= 0x80114728 { f_80114540(p); return; }
        if v_pc >= 0x80114748 && v_pc <= 0x80114940 { f_80114748(p); return; }
        if v_pc >= 0x8011495C && v_pc <= 0x80114A90 { f_8011495c(p); return; }
        if v_pc >= 0x80114AA0 && v_pc <= 0x80114BA8 { f_80114aa0(p); return; }
        if v_pc >= 0x80114BB0 && v_pc <= 0x80114C8C { f_80114bb0(p); return; }
        if v_pc >= 0x80114C9C && v_pc <= 0x80114DDC { f_80114c9c(p); return; }
        if v_pc >= 0x80114DE4 && v_pc <= 0x80114F60 { f_80114de4(p); return; }
        if v_pc >= 0x80114F74 && v_pc <= 0x801151D0 { f_80114f74(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801135b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801135B0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                p.pc = if b_taken { 0x801135F0 } else { 0x801135BC };
            }
            0x801135BC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x801135D4 } else { 0x801135C4 };
            }
            0x801135C4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x8011360C } else { 0x801135CC };
            }
            0x801135CC => {
                p.cycles += 2;
                p.pc = 0x80113614;
            }
            0x801135D4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x8011367C } else { 0x801135E0 };
            }
            0x801135E0 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x801135F8 } else { 0x801135E8 };
            }
            0x801135E8 => {
                p.cycles += 2;
                p.pc = 0x80113614;
            }
            0x801135F0 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011367C;
            }
            0x801135F8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000011C)) as u32;
                p.pc = 0x8011366C;
            }
            0x8011360C => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8011367C;
            }
            0x80113614 => {
                p.cycles += 2;
                p.r[31] = 0x8011361C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x8011361C => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x80113654 } else { 0x8011362C };
            }
            0x8011362C => {
                p.cycles += 2;
                p.r[31] = 0x80113634;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113634 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x0000007D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x80113654 } else { 0x80113644 };
            }
            0x80113644 => {
                p.cycles += 2;
                p.r[31] = 0x8011364C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x8011364C => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.pc = 0x80113654;
            }
            0x80113654 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000000));
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                p.pc = 0x8011366C;
            }
            0x8011366C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.pc = 0x8011367C;
            }
            0x8011367C => {
                p.cycles += 5;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[4] != 0u32;
                p.r[3] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x801135B0 } else { 0x80113690 };
                if p.cycles >= p.next_event { return; }
            }
            0x80113690 => {
                p.cycles += 10;
                p.r[2] = p.r[17].wrapping_add(0u32);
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801136b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801136B8 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801136E8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011355C;
                return;
            }
            0x801136E8 => {
                p.cycles += 7;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[19]);
                p.r[31] = 0x80113704;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80113724;
                return;
            }
            0x80113704 => {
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
            0x80113724 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80113760;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801414CC;
                return;
            }
            0x80113760 => {
                p.cycles += 7;
                p.r[4] = p.r[19] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000071E4);
                p.r[31] = 0x8011377C;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.pc = 0x801419D0;
                return;
            }
            0x8011377C => {
                p.cycles += 4;
                p.r[4] = p.r8(p.r[20].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[4] == 0u32;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80113998 } else { 0x8011378C };
                if b_taken { return; }
            }
            0x8011378C => {
                p.cycles += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000072E0);
                p.r[23] = p.r[19] << 2;
                p.r[18] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000072C4);
                p.r[22] = p.r[23].wrapping_add(p.r[2]);
                p.r[30] = 0x80180000;
                p.r[30] = p.r[30].wrapping_add(0x00007238);
                p.pc = 0x801137B0;
            }
            0x801137B0 => {
                p.cycles += 4;
                p.r[3] = p.r[4] & 0xFF;
                p.r[2] = 0u32 | 0xA;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                p.pc = if b_taken { 0x801137F4 } else { 0x801137C0 };
            }
            0x801137C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x801137D8 } else { 0x801137C8 };
            }
            0x801137C8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x8011383C } else { 0x801137D0 };
            }
            0x801137D0 => {
                p.cycles += 2;
                p.pc = 0x80113848;
            }
            0x801137D8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x80113808 } else { 0x801137E4 };
            }
            0x801137E4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x80113828 } else { 0x801137EC };
            }
            0x801137EC => {
                p.cycles += 2;
                p.pc = 0x80113848;
            }
            0x801137F4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                p.pc = 0x80113810;
            }
            0x80113808 => {
                p.cycles += 2;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.pc = 0x80113810;
            }
            0x80113810 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000105)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[2]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.pc = 0x80113988;
                return;
            }
            0x80113828 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000011C)) as u32;
                p.pc = 0x80113970;
                return;
            }
            0x8011383C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.pc = 0x80113980;
                return;
            }
            0x80113848 => {
                p.cycles += 2;
                p.r[31] = 0x80113850;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113850(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80113850 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x80113888 } else { 0x80113860 };
            }
            0x80113860 => {
                p.cycles += 2;
                p.r[31] = 0x80113868;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113868 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x0000007D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x80113888 } else { 0x80113878 };
            }
            0x80113878 => {
                p.cycles += 2;
                p.r[31] = 0x80113880;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113880 => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[17] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.pc = 0x80113888;
            }
            0x80113888 => {
                p.cycles += 2;
                p.r[31] = 0x80113890;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x80113890 => {
                p.cycles += 48;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[16] = p.r[17] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 1;
                p.r[5] = p.r[19] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00002944));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[23].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[30]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[4].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00002948));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[4].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[4].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[4].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.pc = 0x80113950;
            }
            0x80113950 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[4].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80113960;
                p.pc = 0x801419D0;
                return;
            }
            0x80113960 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                p.pc = 0x80113970;
            }
            0x80113970 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80113980;
            }
            0x80113980 => {
                p.cycles += 2;
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[2]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.pc = 0x80113988;
            }
            0x80113988 => {
                p.cycles += 4;
                p.r[4] = p.r8(p.r[20].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[4] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x801137B0 } else { 0x80113998 };
                if b_taken { return; }
            }
            0x80113998 => {
                p.cycles += 2;
                p.r[31] = 0x801139A0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x801139A0 => {
                p.cycles += 14;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000030));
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
            0x801139D8 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[5]);
                p.r[5] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80113A04;
                p.pc = 0x80113C00;
                return;
            }
            0x80113A04 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80113A14 => {
                p.cycles += 21;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000194), 0u32);
                p.r[4] = p.r8(p.r[20].wrapping_add(0x00000000)) as u32;
                p.r[22] = p.r[6].wrapping_add(0u32);
                p.r[30] = p.r[7].wrapping_add(0u32);
                let b_taken = p.r[4] == 0u32;
                p.r[18] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x80113B9C } else { 0x80113A68 };
                if b_taken { return; }
            }
            0x80113A68 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000072E0);
                p.r[3] = p.r[21] << 2;
                p.r[17] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000072C4);
                p.r[19] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[4] & 0xFF;
                p.pc = 0x80113A88;
            }
            0x80113A88 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xA;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                p.pc = if b_taken { 0x80113AC8 } else { 0x80113A94 };
                if b_taken { return; }
            }
            0x80113A94 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x80113AAC } else { 0x80113A9C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113a9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80113A9C => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x80113B10 } else { 0x80113AA4 };
            }
            0x80113AA4 => {
                p.cycles += 2;
                p.pc = 0x80113B1C;
            }
            0x80113AAC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x80113ADC } else { 0x80113AB8 };
            }
            0x80113AB8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x80113AFC } else { 0x80113AC0 };
            }
            0x80113AC0 => {
                p.cycles += 2;
                p.pc = 0x80113B1C;
            }
            0x80113AC8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                p.pc = 0x80113AE4;
            }
            0x80113ADC => {
                p.cycles += 2;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.pc = 0x80113AE4;
            }
            0x80113AE4 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000105)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[2]);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80113B8C;
            }
            0x80113AFC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000000));
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000011C)) as u32;
                p.pc = 0x80113B74;
            }
            0x80113B10 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.pc = 0x80113B84;
            }
            0x80113B1C => {
                p.cycles += 2;
                p.r[31] = 0x80113B24;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113B24 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x80113B5C } else { 0x80113B34 };
            }
            0x80113B34 => {
                p.cycles += 2;
                p.r[31] = 0x80113B3C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113B3C => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x0000007D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x80113B5C } else { 0x80113B4C };
            }
            0x80113B4C => {
                p.cycles += 2;
                p.r[31] = 0x80113B54;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113B54 => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[4] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.pc = 0x80113B5C;
            }
            0x80113B5C => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                p.pc = 0x80113B74;
            }
            0x80113B74 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80113B84;
            }
            0x80113B84 => {
                p.cycles += 2;
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[2]);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x80113B8C;
            }
            0x80113B8C => {
                p.cycles += 4;
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[4] != 0u32;
                p.r[3] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x80113A88 } else { 0x80113B9C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113b9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80113B9C => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[22]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[23].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[2]);
                p.r[31] = 0x80113BCC;
                p.r[7] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80113C00;
                return;
            }
            0x80113BCC => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80113C00 => {
                p.cycles += 36;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[8] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000071E4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000071E8));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000071EC));
                p.w32(p.r[9].wrapping_add(0x00000000), p.r[3]);
                p.w32(p.r[9].wrapping_add(0x00000004), p.r[4]);
                p.w32(p.r[9].wrapping_add(0x00000008), p.r[5]);
                p.r[4] = p.r8(p.r[20].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[4] == 0u32;
                p.r[21] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80113EEC } else { 0x80113C90 };
                if b_taken { return; }
            }
            0x80113C90 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000072E0);
                p.r[23] = p.r[19] << 2;
                p.r[18] = p.r[23].wrapping_add(p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000072C4);
                p.r[22] = p.r[23].wrapping_add(p.r[2]);
                p.r[17] = p.r[8].wrapping_add(0u32);
                p.pc = 0x80113CB0;
            }
            0x80113CB0 => {
                p.cycles += 4;
                p.r[3] = p.r[4] & 0xFF;
                p.r[2] = 0u32 | 0xA;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 11 { 1 } else { 0 };
                p.pc = if b_taken { 0x80113CF4 } else { 0x80113CC0 };
            }
            0x80113CC0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x80113CD8 } else { 0x80113CC8 };
            }
            0x80113CC8 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x80113D3C } else { 0x80113CD0 };
            }
            0x80113CD0 => {
                p.cycles += 2;
                p.pc = 0x80113D48;
            }
            0x80113CD8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xD;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x80113D08 } else { 0x80113CE4 };
            }
            0x80113CE4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[4] & 0xFF;
                p.pc = if b_taken { 0x80113D28 } else { 0x80113CEC };
            }
            0x80113CEC => {
                p.cycles += 2;
                p.pc = 0x80113D48;
            }
            0x80113CF4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                p.pc = 0x80113D10;
            }
            0x80113D08 => {
                p.cycles += 2;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.pc = 0x80113D10;
            }
            0x80113D10 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000105)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000194), p.r[2]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.pc = 0x80113EDC;
                return;
            }
            0x80113D28 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000011C)) as u32;
                p.pc = 0x80113EC4;
                return;
            }
            0x80113D3C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.pc = 0x80113ED4;
                return;
            }
            0x80113D48 => {
                p.cycles += 2;
                p.r[31] = 0x80113D50;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113D50 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000030 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x80113D88 } else { 0x80113D60 };
                if b_taken { return; }
            }
            0x80113D60 => {
                p.cycles += 2;
                p.r[31] = 0x80113D68;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113D68 => {
                p.cycles += 4;
                p.r[2] = p.r[2] & 0xFF;
                p.r[2] = if p.r[2] < 0x0000007D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[7] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x80113D88 } else { 0x80113D78 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113d78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80113D78 => {
                p.cycles += 2;
                p.r[31] = 0x80113D80;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80113500;
                return;
            }
            0x80113D80 => {
                p.cycles += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[7] = p.r[2].wrapping_add(0xFFFFFFD0);
                p.pc = 0x80113D88;
            }
            0x80113D88 => {
                p.cycles += 48;
                p.r[2] = p.r[23].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007238));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x0000723C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00007240));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x00007244));
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[4]);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[5]);
                p.w32(p.r[17].wrapping_add(0x0000000C), p.r[6]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00007248));
                                p.w32(p.r[17].wrapping_add(0x00000010), p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[16] = p.r[7] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[7]);
                p.r[16] = p.r[16] << 1;
                p.r[4] = p.r[19] << 3;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00002944));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[17].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00002948));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.pc = 0x80113E48;
            }
            0x80113E48 => {
                p.cycles += 27;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[2] = p.r[2] & 0xFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[6] = p.r8(p.r[2].wrapping_add(0x00000003)) as u32;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000194));
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x80113EB4;
                p.pc = 0x80144BA0;
                return;
            }
            0x80113EB4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000002)) as u32;
                p.pc = 0x80113EC4;
            }
            0x80113EC4 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000190));
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x80113ED4;
            }
            0x80113ED4 => {
                p.cycles += 2;
                p.w32(p.r[28].wrapping_add(0x00000190), p.r[2]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.pc = 0x80113EDC;
            }
            0x80113EDC => {
                p.cycles += 4;
                p.r[4] = p.r8(p.r[20].wrapping_add(0x00000000)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                let b_taken = p.r[4] != 0u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80113CB0 } else { 0x80113EEC };
                if b_taken { return; }
            }
            0x80113EEC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = 0x80113EF8;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80144BA0;
                return;
            }
            0x80113EF8 => {
                p.cycles += 14;
                p.r[2] = p.r[21].wrapping_add(0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80113F30 => {
                p.cycles += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF40);
                p.w32(p.r[29].wrapping_add(0x000000BC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[16]);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF1F4);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[4]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000001C));
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[3]);
                p.r[2] = p.r[29].wrapping_add(0x00000040);
                p.r[3] = p.r[29].wrapping_add(0x00000050);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[4]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[5]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[2]);
                p.pc = 0x80113FF0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80113ff0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80113FF0 => {
                p.cycles += 51;
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[4]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[22] = p.r[29].wrapping_add(0x00000018);
                p.r[16] = p.r[22].wrapping_add(0u32);
                p.r[21] = 0u32.wrapping_add(0u32);
                p.r[17] = 0x80180000;
                p.r[17] = p.r[17].wrapping_add(0x00007238);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x0000297C);
                p.r[4] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002D1C);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072F0), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072D4), p.r[2]);
                p.r[2] = 0u32 | 0x7;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072D8), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002B4C);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072F8), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x00002D58);
                p.w32(p.r[28].wrapping_add(0x00000190), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000194), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072E0), p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072C4), p.r[4]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072E4), p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072C8), p.r[4]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072F4), p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072DC), p.r[4]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072EC), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072D0), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072E8), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072CC), 0u32);
                p.pc = 0x801140BC;
            }
            0x801140BC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x8011419C } else { 0x801140D4 };
            }
            0x801140D4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x801140EC;
                p.pc = 0x8014DA30;
                return;
            }
            0x801140EC => {
                p.cycles += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000D58));
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x80114100;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x8013E8B0;
                return;
            }
            0x80114100 => {
                p.cycles += 17;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00002944));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x0000002A)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x000003C0);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00002948));
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[6] as u16);
                p.r[2] = p.r[2].wrapping_add(0x00000100);
                p.r[31] = 0x80114144;
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[2] as u16);
                p.pc = 0x801416F4;
                return;
            }
            0x80114144 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x00000018)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x0000001A)) as i16 as i32) as u32;
                p.r[31] = 0x80114158;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144978;
                return;
            }
            0x80114158 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[2] = p.r[2] & 0xFFFF;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = p.r[4] == 0u32;
                p.r[5] = 0u32 | 0x3C0;
                p.pc = if b_taken { 0x8011418C } else { 0x80114174 };
            }
            0x80114174 => {
                p.cycles += 3;
                p.r[6] = 0u32 | 0x1FF;
                p.r[31] = 0x80114180;
                p.r[6] = p.r[6].wrapping_sub(p.r[18]);
                p.pc = 0x8014DC7C;
                return;
            }
            0x80114180 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[2] = p.r[2] & 0xFFFF;
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.pc = 0x8011418C;
            }
            0x8011418C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x8011419C;
            }
            0x8011419C => {
                p.cycles += 9;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x801141E0 } else { 0x801141C0 };
            }
            0x801141C0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w16(p.r[1].wrapping_add(0x00007246), p.r[2] as u16);
                p.pc = 0x801141EC;
            }
            0x801141E0 => {
                p.cycles += 3;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w16(p.r[1].wrapping_add(0x00007246), 0u32 as u16);
                p.pc = 0x801141EC;
            }
            0x801141EC => {
                p.cycles += 2;
                p.r[31] = 0x801141F4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x801142B0;
                return;
            }
            0x801141F4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80114200;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80144C7C;
                return;
            }
            0x80114200 => {
                p.cycles += 17;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x000071E4);
                p.r[4] = p.r[21].wrapping_add(p.r[4]);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x0000000C), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000000D), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[21] = p.r[21].wrapping_add(0x0000000C);
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[20] = p.r[20].wrapping_add(0x00000014);
                p.r[19] = p.r[19].wrapping_add(0x00000008);
                p.r[31] = 0x80114244;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8014215C;
                return;
            }
            0x80114244 => {
                p.cycles += 2;
                p.r[31] = 0x8011424C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x801414CC;
                return;
            }
            0x8011424C => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801140BC } else { 0x80114258 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114258 => {
                p.cycles += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[29] = p.r[29].wrapping_add(0x000000C0);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114284 => {
                p.cycles += 11;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007238);
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w8(p.r[2].wrapping_add(0x00000004), p.r[5] as u8);
                p.w8(p.r[2].wrapping_add(0x00000005), p.r[6] as u8);
                p.w8(p.r[2].wrapping_add(0x00000006), p.r[7] as u8);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801142b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801142B0 => {
                p.cycles += 8;
                p.r[5] = p.r[4] << 2;
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007238);
                p.r[4] = if p.r[4] < 0x00000007 { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.pc = if b_taken { 0x80114378 } else { 0x801142D0 };
            }
            0x801142D0 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF214));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x801142E8 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x5D;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1E;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0u32 | 0x17;
                p.pc = 0x80114374;
            }
            0x80114300 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x73;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x3D;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1B;
                p.pc = 0x80114374;
            }
            0x80114318 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x73;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x19;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0u32 | 0x8;
                p.pc = 0x80114374;
            }
            0x80114330 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x80;
                p.pc = 0x8011436C;
            }
            0x80114338 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x64;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1E;
                p.w8(p.r[3].wrapping_add(0x00000005), 0u32 as u8);
                p.pc = 0x80114374;
            }
            0x80114350 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x73;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x54;
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0u32 | 0x23;
                p.pc = 0x80114374;
            }
            0x80114368 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x32;
                p.pc = 0x8011436C;
            }
            0x8011436C => {
                p.cycles += 2;
                p.w8(p.r[3].wrapping_add(0x00000004), p.r[2] as u8);
                p.w8(p.r[3].wrapping_add(0x00000005), p.r[2] as u8);
                p.pc = 0x80114374;
            }
            0x80114374 => {
                p.cycles += 1;
                p.w8(p.r[3].wrapping_add(0x00000006), p.r[2] as u8);
                p.pc = 0x80114378;
            }
            0x80114378 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114380 => {
                p.cycles += 43;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x0000740C);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x000073D0);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x000072FC), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007300), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007304), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007308), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000730C), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007310), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007314), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007318), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000731C), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007320), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007324), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007328), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000732C), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007330), 0u32);
                p.w32(p.r[28].wrapping_add(0x0000057C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000580), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007334), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007338), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x0000733C), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00007340), 0u32);
                p.pc = 0x8011442C;
            }
            0x8011442C => {
                p.cycles += 7;
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000000), 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011442C } else { 0x80114448 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114448 => {
                p.cycles += 16;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[7] = 0x80180000;
                p.r[7] = p.r[7].wrapping_add(0x000079E8);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x000079D4);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x000079C0);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x000079AC);
                p.r[2] = 0u32 | 0xB;
                p.w32(p.r[28].wrapping_add(0x000005A0), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005A4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005A8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000005AC), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000005B4), 0u32);
                p.w32(p.r[28].wrapping_add(0x000005BC), 0u32);
                p.pc = 0x80114488;
            }
            0x80114488 => {
                p.cycles += 11;
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[6].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[7].wrapping_add(0x00000000), 0u32);
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80114488 } else { 0x801144B4 };
                if p.cycles >= p.next_event { return; }
            }
            0x801144B4 => {
                p.cycles += 5;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[28].wrapping_add(0x00000198), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x0000019C), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001A0), p.r[2]);
                p.pc = 0x801144C8;
            }
            0x801144C8 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007380), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007384), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                p.r[2] = if (p.r[3] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801144C8 } else { 0x801144F0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801144F0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801144F8 => {
                p.cycles += 18;
                p.r[2] = 0x92490000;
                p.r[2] = p.r[2] | 0x2493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001A4));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001A4), p.r[3]);
                p.pc = 0x80114540;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114540(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80114540 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80114548;
            }
            0x80114548 => {
                p.cycles += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80114548 } else { 0x80114568 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114568 => {
                p.cycles += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                p.pc = if b_taken { 0x80114540 } else { 0x80114580 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114580 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001A4));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x000072FC);
                p.r[31] = 0x8011459C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80140C64;
                return;
            }
            0x8011459C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801145C0 } else { 0x801145AC };
            }
            0x801145AC => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32 | 0x5;
                p.r[31] = 0x801145C0;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x8015465C;
                return;
            }
            0x801145C0 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011459C } else { 0x801145D0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801145D0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801145E8 => {
                p.cycles += 18;
                p.r[2] = 0x92490000;
                p.r[2] = p.r[2] | 0x2493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001A8));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001A8), p.r[3]);
                p.pc = 0x80114630;
            }
            0x80114630 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80114638;
            }
            0x80114638 => {
                p.cycles += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80114638 } else { 0x80114658 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114658 => {
                p.cycles += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                p.pc = if b_taken { 0x80114630 } else { 0x80114670 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114670 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001A8));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x0000731C);
                p.r[31] = 0x8011468C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80140C64;
                return;
            }
            0x8011468C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801146B0 } else { 0x8011469C };
            }
            0x8011469C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32 | 0x5;
                p.r[31] = 0x801146B0;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x8015465C;
                return;
            }
            0x801146B0 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011468C } else { 0x801146C0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801146C0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801146D8 => {
                p.cycles += 18;
                p.r[2] = 0x92490000;
                p.r[2] = p.r[2] | 0x2493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001AC));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001AC), p.r[3]);
                p.pc = 0x80114720;
            }
            0x80114720 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80114728;
            }
            0x80114728 => {
                p.cycles += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80114728 } else { 0x80114748 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114748(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80114748 => {
                p.cycles += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                p.pc = if b_taken { 0x80114720 } else { 0x80114760 };
                if b_taken { return; }
            }
            0x80114760 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001AC));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x0000730C);
                p.r[31] = 0x8011477C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80140C64;
                return;
            }
            0x8011477C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801147A0 } else { 0x8011478C };
            }
            0x8011478C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32 | 0x5;
                p.r[31] = 0x801147A0;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x8015465C;
                return;
            }
            0x801147A0 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011477C } else { 0x801147B0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801147B0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801147C8 => {
                p.cycles += 18;
                p.r[2] = 0x92490000;
                p.r[2] = p.r[2] | 0x2493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001B0));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001B0), p.r[3]);
                p.pc = 0x80114810;
            }
            0x80114810 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80114818;
            }
            0x80114818 => {
                p.cycles += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80114818 } else { 0x80114838 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114838 => {
                p.cycles += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                p.pc = if b_taken { 0x80114810 } else { 0x80114850 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114850 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001B0));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00007334);
                p.r[31] = 0x8011486C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80140C64;
                return;
            }
            0x8011486C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80114890 } else { 0x8011487C };
            }
            0x8011487C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32 | 0x5;
                p.r[31] = 0x80114890;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x8015465C;
                return;
            }
            0x80114890 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011486C } else { 0x801148A0 };
                if p.cycles >= p.next_event { return; }
            }
            0x801148A0 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801148B8 => {
                p.cycles += 18;
                p.r[2] = 0x92490000;
                p.r[2] = p.r[2] | 0x2493;
                p.op_mult(p.r[4], p.r[2]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001B4));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[7] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000001B4), p.r[3]);
                p.pc = 0x80114900;
            }
            0x80114900 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[7].wrapping_add(0u32);
                p.pc = 0x80114908;
            }
            0x80114908 => {
                p.cycles += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4].wrapping_add(0x00000000), p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80114908 } else { 0x80114928 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114928 => {
                p.cycles += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                p.pc = if b_taken { 0x80114900 } else { 0x80114940 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114940 => {
                p.cycles += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001B4));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00000F50);
                p.r[31] = 0x8011495C;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x80140C64;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8011495c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8011495C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80114980 } else { 0x8011496C };
            }
            0x8011496C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = 0u32 | 0x5;
                p.r[31] = 0x80114980;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = 0x8015465C;
                return;
            }
            0x80114980 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8011495C } else { 0x80114990 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114990 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801149A8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801149B0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801149B8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80114A00 } else { 0x801149C0 };
            }
            0x801149C0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80114A00 } else { 0x801149D4 };
            }
            0x801149D4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80114A00 } else { 0x801149F0 };
            }
            0x801149F0 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000072F8);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80114A00;
            }
            0x80114A00 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114A08 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80114A50 } else { 0x80114A10 };
            }
            0x80114A10 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80114A50 } else { 0x80114A24 };
            }
            0x80114A24 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000006 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80114A50 } else { 0x80114A40 };
            }
            0x80114A40 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007318);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80114A50;
            }
            0x80114A50 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114A58 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80114AA0 } else { 0x80114A60 };
                if b_taken { return; }
            }
            0x80114A60 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80114AA0 } else { 0x80114A74 };
                if b_taken { return; }
            }
            0x80114A74 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80114AA0 } else { 0x80114A90 };
                if b_taken { return; }
            }
            0x80114A90 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007308);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80114AA0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114aa0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80114AA0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114AA8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80114AF0 } else { 0x80114AB0 };
            }
            0x80114AB0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80114AF0 } else { 0x80114AC4 };
            }
            0x80114AC4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80114AF0 } else { 0x80114AE0 };
            }
            0x80114AE0 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007330);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80114AF0;
            }
            0x80114AF0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114AF8 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80114B40 } else { 0x80114B00 };
            }
            0x80114B00 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80114B40 } else { 0x80114B14 };
            }
            0x80114B14 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000024)) as u32;
                                p.r[5] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                p.pc = if b_taken { 0x80114B40 } else { 0x80114B30 };
            }
            0x80114B30 => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000F4C);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[4]);
                p.pc = 0x80114B40;
            }
            0x80114B40 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114B48 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80114B58;
                p.pc = 0x801149A8;
                return;
            }
            0x80114B58 => {
                p.cycles += 2;
                p.r[31] = 0x80114B60;
                p.pc = 0x80114D08;
                return;
            }
            0x80114B60 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114B70 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x20;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x80114B94 } else { 0x80114B84 };
            }
            0x80114B84 => {
                p.cycles += 2;
                p.r[31] = 0x80114B8C;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801144F8;
                return;
            }
            0x80114B8C => {
                p.cycles += 2;
                p.pc = 0x80114C48;
                return;
            }
            0x80114B94 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0xC0;
                p.pc = if b_taken { 0x80114BB0 } else { 0x80114BA0 };
                if b_taken { return; }
            }
            0x80114BA0 => {
                p.cycles += 2;
                p.r[31] = 0x80114BA8;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801148B8;
                return;
            }
            0x80114BA8 => {
                p.cycles += 2;
                p.pc = 0x80114C48;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114bb0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80114BB0 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0xE0;
                p.pc = if b_taken { 0x80114BC8 } else { 0x80114BB8 };
            }
            0x80114BB8 => {
                p.cycles += 2;
                p.r[31] = 0x80114BC0;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801146D8;
                return;
            }
            0x80114BC0 => {
                p.cycles += 2;
                p.pc = 0x80114C48;
            }
            0x80114BC8 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x80114BE0 } else { 0x80114BD0 };
            }
            0x80114BD0 => {
                p.cycles += 2;
                p.r[31] = 0x80114BD8;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801145E8;
                return;
            }
            0x80114BD8 => {
                p.cycles += 2;
                p.pc = 0x80114C48;
            }
            0x80114BE0 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.pc = if b_taken { 0x80114BF8 } else { 0x80114BE8 };
            }
            0x80114BE8 => {
                p.cycles += 2;
                p.r[31] = 0x80114BF0;
                p.r[4] = p.r[5].wrapping_add(0u32);
                p.pc = 0x801147C8;
                return;
            }
            0x80114BF0 => {
                p.cycles += 2;
                p.pc = 0x80114C48;
            }
            0x80114BF8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x80114C48 } else { 0x80114C04 };
            }
            0x80114C04 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007344);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80114C20 } else { 0x80114C1C };
            }
            0x80114C1C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80114C20;
            }
            0x80114C20 => {
                p.cycles += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[2] as i32) < 321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80114C48 } else { 0x80114C3C };
            }
            0x80114C3C => {
                p.cycles += 2;
                p.r[31] = 0x80114C44;
                p.pc = 0x80124800;
                return;
            }
            0x80114C44 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80114C48;
            }
            0x80114C48 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114C5C => {
                p.cycles += 3;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80114C68;
            }
            0x80114C68 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80114CA8 } else { 0x80114C74 };
                if b_taken { return; }
            }
            0x80114C74 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007384));
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80114C9C } else { 0x80114C8C };
                if b_taken { return; }
            }
            0x80114C8C => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007380), p.r[5]);
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x80114C9C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114c9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80114C9C => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                let b_taken = p.r[7] == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80114C68 } else { 0x80114CA8 };
                if b_taken { return; }
            }
            0x80114CA8 => {
                p.cycles += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80114D00 } else { 0x80114CB0 };
            }
            0x80114CB0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80114CB4;
            }
            0x80114CB4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80114D00 } else { 0x80114CC0 };
            }
            0x80114CC0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007380));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80114CF4 } else { 0x80114CD8 };
            }
            0x80114CD8 => {
                p.cycles += 7;
                p.r[7] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007380), p.r[5]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00007384), p.r[4]);
                p.pc = 0x80114CF4;
            }
            0x80114CF4 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                let b_taken = p.r[7] == 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x80114CB4 } else { 0x80114D00 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114D00 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114D08 => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r[17] << 3;
                p.pc = 0x80114D20;
            }
            0x80114D20 => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00007380);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80114DA8 } else { 0x80114D3C };
            }
            0x80114D3C => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80114D94 } else { 0x80114D60 };
            }
            0x80114D60 => {
                p.cycles += 2;
                p.r[31] = 0x80114D68;
                p.pc = 0x80138888;
                return;
            }
            0x80114D68 => {
                p.cycles += 10;
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[4] = p.r[5].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80114D94 } else { 0x80114D90 };
            }
            0x80114D90 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x80114D94;
            }
            0x80114D94 => {
                p.cycles += 2;
                p.r[31] = 0x80114D9C;
                p.pc = 0x80153E3C;
                return;
            }
            0x80114D9C => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x80114DA8;
            }
            0x80114DA8 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17] << 3;
                p.pc = if b_taken { 0x80114D20 } else { 0x80114DB8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80114DB8 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114DD0 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[6] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80114DE4 } else { 0x80114DDC };
                if b_taken { return; }
            }
            0x80114DDC => {
                p.cycles += 2;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80114DF0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114de4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80114DE4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[6] != p.r[2];
                p.r[6] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80114DF8 } else { 0x80114DF0 };
            }
            0x80114DF0 => {
                p.cycles += 2;
                p.r[31] = 0x80114DF8;
                p.pc = 0x80124384;
                return;
            }
            0x80114DF8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114E08 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114E10 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000073D0);
                p.r[4] = p.r[4] << 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80114E74 } else { 0x80114E40 };
            }
            0x80114E40 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80114E74 } else { 0x80114E5C };
            }
            0x80114E5C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x80114E68;
                p.pc = 0x80151338;
                return;
            }
            0x80114E68 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[31] = 0x80114E74;
                p.pc = 0x801512F8;
                return;
            }
            0x80114E74 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114E88 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000073D0);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80114EDC } else { 0x80114EB4 };
            }
            0x80114EB4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80114EDC } else { 0x80114ED0 };
            }
            0x80114ED0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[31] = 0x80114EDC;
                p.pc = 0x80151338;
                return;
            }
            0x80114EDC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114EEC => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = ((p.r[4] as i32) >> 4) as u32;
                p.pc = if b_taken { 0x80114F1C } else { 0x80114F00 };
            }
            0x80114F00 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x80114F1C } else { 0x80114F0C };
            }
            0x80114F0C => {
                p.cycles += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000073D0);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[5]);
                p.pc = 0x80114F1C;
            }
            0x80114F1C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80114F24 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.pc = if b_taken { 0x80114F60 } else { 0x80114F48 };
            }
            0x80114F48 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[13] = p.r[4].wrapping_add(0x000005A4);
                p.r[18] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r32(p.r[4].wrapping_add(0x00000090));
                p.r[20] = ((p.r[2] as i32) >> 4) as u32;
                p.pc = 0x80114F74;
                return;
            }
            0x80114F60 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                p.r[13] = p.r[4].wrapping_add(0x000005E4);
                p.r[18] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r32(p.r[4].wrapping_add(0x00000030));
                p.r[20] = ((p.r[2] as i32) >> 4) as u32;
                p.pc = 0x80114F74;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80114f74(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80114F74 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000073D0);
                p.r[3] = p.r[20] << 2;
                p.r[19] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80115160 } else { 0x80114F94 };
            }
            0x80114F94 => {
                p.cycles += 48;
                p.r[9] = p.r16(p.r[13].wrapping_add(0x0000003C)) as u32;
                p.r[11] = p.r16(p.r[13].wrapping_add(0x000000CC)) as u32;
                p.r[10] = p.r16(p.r[13].wrapping_add(0x00000084)) as u32;
                p.r[12] = p.r16(p.r[13].wrapping_add(0x00000114)) as u32;
                p.r[2] = p.r32(p.r[13].wrapping_add(0x0000012C));
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000E4));
                p.r[16] = p.r[18].wrapping_add(0x00000050);
                p.r[6] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[13].wrapping_add(0x00000130));
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000E8));
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.r[11] = p.r[11] << 16;
                p.r[11] = ((p.r[11] as i32) >> 16) as u32;
                p.r[9] = p.r[9].wrapping_add(p.r[11]);
                p.r[9] = ((p.r[9] as i32) >> 1) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[10] = ((p.r[10] as i32) >> 16) as u32;
                p.r[12] = p.r[12] << 16;
                p.r[12] = ((p.r[12] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[13].wrapping_add(0x00000114)) as u32;
                p.r[5] = p.r32(p.r[13].wrapping_add(0x00000134));
                p.r[3] = p.r16(p.r[13].wrapping_add(0x000000CC)) as u32;
                p.r[4] = p.r32(p.r[13].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_sub(p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[2] = p.r32(p.r[13].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000E4));
                p.r[10] = p.r[10].wrapping_add(p.r[12]);
                p.r[10] = ((p.r[10] as i32) >> 1) as u32;
                p.r[9] = p.r[9].wrapping_add(p.r[10]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[13].wrapping_add(0x00000058));
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000E8));
                p.r[21] = ((p.r[9] as i32) >> 1) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80115054;
            }
            0x80115054 => {
                p.cycles += 15;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[8] = p.r16(p.r[13].wrapping_add(0x0000003C)) as u32;
                p.r[7] = p.r32(p.r[13].wrapping_add(0x0000005C));
                p.r[2] = p.r16(p.r[13].wrapping_add(0x000000CC)) as u32;
                p.r[3] = p.r32(p.r[13].wrapping_add(0x000000EC));
                p.r[8] = p.r[8] << 16;
                p.r[8] = ((p.r[8] as i32) >> 16) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[8]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[31] = 0x80115090;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[7]);
                p.pc = 0x80153FE4;
                return;
            }
            0x80115090 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x801150A0;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.pc = 0x80153FE4;
                return;
            }
            0x801150A0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x801150B0;
                p.pc = 0x80140E04;
                return;
            }
            0x801150B0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[31] = 0x801150C0;
                p.r[16] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80140E04;
                return;
            }
            0x801150C0 => {
                p.cycles += 9;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[16] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.w16(p.r[29].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801150E4;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x801409D4;
                return;
            }
            0x801150E4 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.w32(p.r[3].wrapping_add(0x00000018), p.r[2]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.w32(p.r[3].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0u32 | 0xA0;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32 | 0xB0;
                p.pc = if b_taken { 0x80115130 } else { 0x80115110 };
            }
            0x80115110 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x80115130 } else { 0x80115118 };
            }
            0x80115118 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32 | 0xC0;
                p.pc = if b_taken { 0x80115130 } else { 0x80115120 };
            }
            0x80115120 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32 | 0x60;
                p.pc = if b_taken { 0x80115130 } else { 0x80115128 };
            }
            0x80115128 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.pc = if b_taken { 0x80115154 } else { 0x80115130 };
            }
            0x80115130 => {
                p.cycles += 9;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000073D0);
                p.r[2] = p.r[20] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r[21].wrapping_add(0x00000003);
                p.w32(p.r[3].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80115160;
            }
            0x80115154 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000020), p.r[21]);
                p.pc = 0x80115160;
            }
            0x80115160 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80115188 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x801151C0 } else { 0x80115198 };
            }
            0x80115198 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x5;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0u32.wrapping_add(0xFFFFFF8F);
                p.pc = if b_taken { 0x801151C0 } else { 0x801151AC };
            }
            0x801151AC => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0xFFFFFF8F);
                p.w32(p.r[28].wrapping_add(0x000005A0), p.r[5]);
                p.w32(p.r[28].wrapping_add(0x000005A8), p.r[2]);
                p.r[31] = 0x801151C0;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.pc = 0x80140C64;
                return;
            }
            0x801151C0 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801151D0 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.pc = if b_taken { 0x80115208 } else { 0x801151E0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

