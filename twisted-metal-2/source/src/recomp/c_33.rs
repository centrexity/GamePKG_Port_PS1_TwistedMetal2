// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8010408C {
        if v_pc >= 0x801034A0 && v_pc <= 0x801036E0 { f_801034a0(p); return; }
        if v_pc >= 0x801036F0 && v_pc <= 0x801037EC { f_801036f0(p); return; }
        if v_pc >= 0x8010382C && v_pc <= 0x801039E4 { f_8010382c(p); return; }
        if v_pc >= 0x801039E8 && v_pc <= 0x80103AD4 { f_801039e8(p); return; }
        if v_pc >= 0x80103ADC && v_pc <= 0x80103C08 { f_80103adc(p); return; }
        if v_pc >= 0x80103C28 && v_pc <= 0x80103D24 { f_80103c28(p); return; }
        if v_pc >= 0x80103D30 && v_pc <= 0x80103E74 { f_80103d30(p); return; }
        if v_pc >= 0x80103EAC && v_pc <= 0x80104060 { f_80103eac(p); return; }
    } else {
        if v_pc >= 0x8010408C && v_pc <= 0x801041B8 { f_8010408c(p); return; }
        if v_pc >= 0x801041CC && v_pc <= 0x801042EC { f_801041cc(p); return; }
        if v_pc >= 0x801042F4 && v_pc <= 0x801044E8 { f_801042f4(p); return; }
        if v_pc >= 0x801044F0 && v_pc <= 0x80104598 { f_801044f0(p); return; }
        if v_pc >= 0x801045AC && v_pc <= 0x801046C8 { f_801045ac(p); return; }
        if v_pc >= 0x801046FC && v_pc <= 0x801048D0 { f_801046fc(p); return; }
        if v_pc >= 0x801048D8 && v_pc <= 0x80104A30 { f_801048d8(p); return; }
        if v_pc >= 0x80104A48 && v_pc <= 0x80104BDC { f_80104a48(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801034a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801034A0 => {
                p.cycles += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A2)) as i16 as i32) as u32;
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x801034BC;
            }
            0x801034B0 => {
                p.cycles += 3;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A2)) as i16 as i32) as u32;
                p.r[6] = 0u32 | 0x62;
                p.pc = 0x801034BC;
            }
            0x801034BC => {
                p.cycles += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801034C8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x801037A8;
                return;
            }
            0x801034C8 => {
                p.cycles += 6;
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A0)) as i16 as i32) as u32;
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x80103508;
            }
            0x801034E0 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A2)) as i16 as i32) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801034F4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x801037A8;
                return;
            }
            0x801034F4 => {
                p.cycles += 5;
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x000000A0)) as i16 as i32) as u32;
                p.r[6] = 0u32 | 0x28;
                p.pc = 0x80103508;
            }
            0x80103508 => {
                p.cycles += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80103514;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x801037A8;
                return;
            }
            0x80103514 => {
                p.cycles += 10;
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000BC));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000000B8));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000000B4));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000000B0));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[29] = p.r[29].wrapping_add(0x000000C0);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010353C => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000010C));
                p.r[2] = 0u32 | 0x5;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x801035BC } else { 0x80103560 };
            }
            0x80103560 => {
                p.cycles += 2;
                p.r[31] = 0x80103568;
                p.pc = 0x8011D128;
                return;
            }
            0x80103568 => {
                p.cycles += 21;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000748));
                                p.w16(p.r[29].wrapping_add(0x00000020), p.r[3] as u16);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000074C));
                                p.w16(p.r[29].wrapping_add(0x00000022), p.r[3] as u16);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000750));
                                p.w16(p.r[29].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000073C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000740));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000744));
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[3]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000008B)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000072C);
                p.pc = 0x8010360C;
            }
            0x801035BC => {
                p.cycles += 20;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000708));
                                p.w16(p.r[29].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000070C));
                                p.w16(p.r[29].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000710));
                                p.w16(p.r[29].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000BB)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000072C);
                p.pc = 0x8010360C;
            }
            0x8010360C => {
                p.cycles += 4;
                p.r[5] = 0x80160000;
                p.r[5] = p.r[5].wrapping_add(0x00002920);
                p.r[31] = 0x8010361C;
                p.r[6] = p.r[16].wrapping_add(0x00000038);
                p.pc = 0x80154118;
                return;
            }
            0x8010361C => {
                p.cycles += 36;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000002C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[4] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[8] = p.lo;
                p.r[31] = 0x801036AC;
                p.r[4] = p.r[4].wrapping_add(p.r[8]);
                p.pc = 0x8013FC44;
                return;
            }
            0x801036AC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[3] != 0u32;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x801036C4 } else { 0x801036BC };
            }
            0x801036BC => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x801036C4;
            }
            0x801036C4 => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x801036D0 } else { 0x801036CC };
            }
            0x801036CC => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x801036D0;
            }
            0x801036D0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x801036E0;
                p.pc = 0x80140E04;
                return;
            }
            0x801036E0 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801036F0;
                p.w16(p.r[29].wrapping_add(0x00000038), p.r[2] as u16);
                p.pc = 0x80140E04;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801036f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801036F0 => {
                p.cycles += 4;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[31] = 0x80103700;
                p.w16(p.r[29].wrapping_add(0x0000003A), p.r[2] as u16);
                p.pc = 0x80156B1C;
                return;
            }
            0x80103700 => {
                p.cycles += 2;
                p.r[31] = 0x80103708;
                p.r[4] = p.r[29].wrapping_add(0x0000003A);
                p.pc = 0x80156B1C;
                return;
            }
            0x80103708 => {
                p.cycles += 8;
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[3] = (p.r16(p.r[29].wrapping_add(0x00000038)) as i16 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010372C } else { 0x80103728 };
            }
            0x80103728 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010372C;
            }
            0x8010372C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80103750 } else { 0x80103738 };
            }
            0x80103738 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000003A)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[4] as u16);
                p.pc = 0x80103788;
            }
            0x80103750 => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x0000003A)) as i16 as i32) as u32;
                p.r[6] = 0u32 | 0x50;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80103768;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x801037A8;
                return;
            }
            0x80103768 => {
                p.cycles += 7;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000038)) as i16 as i32) as u32;
                p.r[6] = 0u32 | 0x50;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80103784;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x801037A8;
                return;
            }
            0x80103784 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.pc = 0x80103788;
            }
            0x80103788 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801037A0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801037A8 => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[2] = if (p.r[4] as i32) < -1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x801037CC } else { 0x801037B8 };
            }
            0x801037B8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 1025 { 1 } else { 0 };
                p.pc = if b_taken { 0x801037D0 } else { 0x801037C4 };
            }
            0x801037C4 => {
                p.cycles += 2;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF000);
                p.pc = 0x801037E8;
            }
            0x801037CC => {
                p.cycles += 1;
                p.r[2] = if (p.r[4] as i32) < 1025 { 1 } else { 0 };
                p.pc = 0x801037D0;
            }
            0x801037D0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[4], p.r[6]);
                p.pc = if b_taken { 0x801037EC } else { 0x801037D8 };
            }
            0x801037D8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < -1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801037EC } else { 0x801037E4 };
            }
            0x801037E4 => {
                p.cycles += 1;
                p.r[5] = p.r[5].wrapping_add(0x00001000);
                p.pc = 0x801037E8;
            }
            0x801037E8 => {
                p.cycles += 1;
                p.op_mult(p.r[4], p.r[6]);
                p.pc = 0x801037EC;
            }
            0x801037EC => {
                p.cycles += 16;
                p.r[3] = p.lo;
                p.r[2] = 0u32 | 0x64;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = 0x51EB0000;
                p.r[8] = p.lo;
                p.r[2] = p.r[2] | 0x851F;
                p.r[3] = p.r[3].wrapping_add(p.r[8]);
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8010382C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010382c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010382C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80103840 => {
                p.cycles += 16;
                p.op_mult(p.r[4], p.r[6]);
                p.r[7] = p.lo;
                p.r[2] = 0u32 | 0x64;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = 0x51EB0000;
                p.r[9] = p.lo;
                p.r[3] = p.r[3] | 0x851F;
                p.r[2] = p.r[7].wrapping_add(p.r[9]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80103884 } else { 0x80103880 };
            }
            0x80103880 => {
                p.cycles += 1;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80103884;
            }
            0x80103884 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010388C => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x801038D4 } else { 0x801038BC };
            }
            0x801038BC => {
                p.cycles += 2;
                p.r[31] = 0x801038C4;
                p.r[21] = p.r[17].wrapping_add(0x000000D0);
                p.pc = 0x80103C08;
                return;
            }
            0x801038C4 => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0x000007C8);
                p.r[18] = p.r[17].wrapping_add(0x0000009C);
                p.r[19] = p.r[17].wrapping_add(0x000006DC);
                p.pc = 0x801038EC;
            }
            0x801038D4 => {
                p.cycles += 2;
                p.r[31] = 0x801038DC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80103CA0;
                return;
            }
            0x801038DC => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0x00000808);
                p.r[21] = p.r[17].wrapping_add(0x00000044);
                p.r[18] = p.r[17].wrapping_add(0x0000006C);
                p.r[19] = p.r[17].wrapping_add(0x0000071C);
                p.pc = 0x801038EC;
            }
            0x801038EC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x80103904 } else { 0x801038FC };
            }
            0x801038FC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80103938 } else { 0x80103904 };
            }
            0x80103904 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80103910;
            }
            0x80103910 => {
                p.cycles += 5;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[6] as u16);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80103910 } else { 0x80103924 };
                if p.cycles >= p.next_event { return; }
            }
            0x80103924 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x3DE;
                p.w16(p.r[5].wrapping_add(0x0000001E), 0u32 as u16);
                p.w16(p.r[5].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = 0u32 | 0x3E8;
                p.w16(p.r[5].wrapping_add(0x00000030), p.r[2] as u16);
                p.pc = 0x80103938;
            }
            0x80103938 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000002E)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[5].wrapping_add(0x0000002E), p.r[3] as u16);
                p.r[3] = p.r16(p.r[5].wrapping_add(0x0000002C)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801039E8 } else { 0x80103968 };
                if b_taken { return; }
            }
            0x80103968 => {
                p.cycles += 14;
                p.w16(p.r[5].wrapping_add(0x0000002E), 0u32 as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000B)) as u32;
                p.r[3] = p.r16(p.r[5].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801039B4 } else { 0x801039A0 };
            }
            0x801039A0 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000B)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x801039B4;
            }
            0x801039B4 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[5].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801039E8 } else { 0x801039D0 };
                if b_taken { return; }
            }
            0x801039D0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801039E8 } else { 0x801039E4 };
                if b_taken { return; }
            }
            0x801039E4 => {
                p.cycles += 1;
                p.w8(p.r[5].wrapping_add(0x0000000D), 0u32 as u8);
                p.pc = 0x801039E8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801039e8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801039E8 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x00000030)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1001 { 1 } else { 0 };
                p.w16(p.r[5].wrapping_add(0x00000030), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80103A18 } else { 0x80103A0C };
            }
            0x80103A0C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3E8;
                p.w16(p.r[5].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80103A18;
            }
            0x80103A18 => {
                p.cycles += 3;
                p.r[16] = p.r[20] & 0xFF;
                p.r[31] = 0x80103A24;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80103FB8;
                return;
            }
            0x80103A24 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80103A30;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801046FC;
                return;
            }
            0x80103A30 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000001B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x80103B24 } else { 0x80103A40 };
                if b_taken { return; }
            }
            0x80103A40 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x80103B24 } else { 0x80103A50 };
                if b_taken { return; }
            }
            0x80103A50 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x80103B24 } else { 0x80103A60 };
                if b_taken { return; }
            }
            0x80103A60 => {
                p.cycles += 2;
                p.r[31] = 0x80103A68;
                p.pc = 0x800D1C18;
                return;
            }
            0x80103A68 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80103A80 } else { 0x80103A70 };
            }
            0x80103A70 => {
                p.cycles += 2;
                p.r[31] = 0x80103A78;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80103A78 => {
                p.cycles += 2;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = 0x80103A8C;
            }
            0x80103A80 => {
                p.cycles += 2;
                p.r[31] = 0x80103A88;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80103A88 => {
                p.cycles += 1;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = 0x80103A8C;
            }
            0x80103A8C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x9;
                p.pc = if b_taken { 0x80103ABC } else { 0x80103A94 };
            }
            0x80103A94 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80103AB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800D3244;
                return;
            }
            0x80103AB4 => {
                p.cycles += 2;
                p.pc = 0x80103BC0;
                return;
            }
            0x80103ABC => {
                p.cycles += 2;
                p.r[31] = 0x80103AC4;
                p.pc = 0x800D1C18;
                return;
            }
            0x80103AC4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80103AF0 } else { 0x80103ACC };
                if b_taken { return; }
            }
            0x80103ACC => {
                p.cycles += 2;
                p.r[31] = 0x80103AD4;
                p.pc = 0x800D3590;
                return;
            }
            0x80103AD4 => {
                p.cycles += 2;
                p.r[31] = 0x80103ADC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103adc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80103ADC => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80103B08;
            }
            0x80103AF0 => {
                p.cycles += 2;
                p.r[31] = 0x80103AF8;
                p.pc = 0x800D3590;
                return;
            }
            0x80103AF8 => {
                p.cycles += 4;
                p.r[4] = 0u32 | 0x9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80103B08;
            }
            0x80103B08 => {
                p.cycles += 5;
                p.r[7] = 0u32 | 0x63;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[31] = 0x80103B1C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x800D32BC;
                return;
            }
            0x80103B1C => {
                p.cycles += 2;
                p.pc = 0x80103BC0;
            }
            0x80103B24 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103BAC } else { 0x80103B2C };
            }
            0x80103B2C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80103B64 } else { 0x80103B3C };
            }
            0x80103B3C => {
                p.cycles += 2;
                p.r[31] = 0x80103B44;
                p.pc = 0x800D389C;
                return;
            }
            0x80103B44 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103B64 } else { 0x80103B50 };
            }
            0x80103B50 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32 | 0x9;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80103B64;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800D328C;
                return;
            }
            0x80103B64 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80103BC0 } else { 0x80103B7C };
            }
            0x80103B7C => {
                p.cycles += 2;
                p.r[31] = 0x80103B84;
                p.pc = 0x800D38A8;
                return;
            }
            0x80103B84 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103BC0 } else { 0x80103B90 };
            }
            0x80103B90 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[4] = 0u32 | 0x9;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80103BA4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800D328C;
                return;
            }
            0x80103BA4 => {
                p.cycles += 2;
                p.pc = 0x80103BC0;
            }
            0x80103BAC => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[4] = 0u32 | 0x9;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80103BC0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800D3304;
                return;
            }
            0x80103BC0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000001B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103BE0 } else { 0x80103BD0 };
            }
            0x80103BD0 => {
                p.cycles += 4;
                p.w8(p.r[21].wrapping_add(0x0000001B), 0u32 as u8);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80103BE0;
                p.r[5] = p.r[20] & 0xFF;
                p.pc = 0x80104F70;
                return;
            }
            0x80103BE0 => {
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
            0x80103C08 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103C68 } else { 0x80103C28 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103c28(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80103C28 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E7)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000007C8);
                p.pc = if b_taken { 0x80103C40 } else { 0x80103C38 };
            }
            0x80103C38 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80103C54;
            }
            0x80103C40 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000007C8);
                p.pc = if b_taken { 0x80103C8C } else { 0x80103C50 };
            }
            0x80103C50 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80103C54;
            }
            0x80103C54 => {
                p.cycles += 2;
                p.r[31] = 0x80103C5C;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x801073B4;
                return;
            }
            0x80103C5C => {
                p.cycles += 3;
                p.w8(p.r[16].wrapping_add(0x000000E9), 0u32 as u8);
                p.pc = 0x80103C8C;
            }
            0x80103C68 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E7)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80103C8C } else { 0x80103C78 };
            }
            0x80103C78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000E8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80103C8C } else { 0x80103C88 };
            }
            0x80103C88 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x000000E9), p.r[2] as u8);
                p.pc = 0x80103C8C;
            }
            0x80103C8C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80103CA0 => {
                p.cycles += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0u32 | 0x4;
                p.pc = if b_taken { 0x80103F6C } else { 0x80103CC8 };
                if b_taken { return; }
            }
            0x80103CC8 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000037)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103CE0 } else { 0x80103CDC };
            }
            0x80103CDC => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x3;
                p.pc = 0x80103CE0;
            }
            0x80103CE0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000039)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103CF4 } else { 0x80103CF0 };
            }
            0x80103CF0 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x2;
                p.pc = 0x80103CF4;
            }
            0x80103CF4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000003A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103D08 } else { 0x80103D04 };
            }
            0x80103D04 => {
                p.cycles += 1;
                p.r[18] = 0u32 | 0x1;
                p.pc = 0x80103D08;
            }
            0x80103D08 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x80103D24 } else { 0x80103D20 };
            }
            0x80103D20 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80103D24;
            }
            0x80103D24 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 136 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103D58 } else { 0x80103D30 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103d30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80103D30 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103D58 } else { 0x80103D44 };
            }
            0x80103D44 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000075)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80103D58 } else { 0x80103D54 };
            }
            0x80103D54 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x0000005F), p.r[2] as u8);
                p.pc = 0x80103D58;
            }
            0x80103D58 => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[18] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80103D80 } else { 0x80103D7C };
            }
            0x80103D7C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80103D80;
            }
            0x80103D80 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80103E64 } else { 0x80103D8C };
            }
            0x80103D8C => {
                p.cycles += 3;
                p.r[16] = p.r8(p.r[17].wrapping_add(0x00000812)) as u32;
                p.r[31] = 0x80103D98;
                p.r[16] = p.r[16] & 0xFF;
                p.pc = 0x80138888;
                return;
            }
            0x80103D98 => {
                p.cycles += 10;
                p.r[3] = 0x63E70000;
                p.r[3] = p.r[3] | 0x63F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[3] = ((p.r[5] as i32) >> 7) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80103E40 } else { 0x80103DC0 };
            }
            0x80103DC0 => {
                p.cycles += 8;
                p.w8(p.r[17].wrapping_add(0x0000080D), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000815)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80103DF0 } else { 0x80103DE0 };
            }
            0x80103DE0 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x0000005E), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), 0u32 as u8);
                p.pc = 0x80103DF8;
            }
            0x80103DF0 => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x0000005E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), p.r[2] as u8);
                p.pc = 0x80103DF8;
            }
            0x80103DF8 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0x30;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80103E64 } else { 0x80103E08 };
            }
            0x80103E08 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103E24 } else { 0x80103E18 };
            }
            0x80103E18 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), 0u32 as u8);
                p.pc = 0x80103E64;
            }
            0x80103E24 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000815)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80103E64 } else { 0x80103E34 };
            }
            0x80103E34 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.pc = 0x80103E64;
            }
            0x80103E40 => {
                p.cycles += 6;
                p.w8(p.r[17].wrapping_add(0x0000005E), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000082E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x80103E64 } else { 0x80103E58 };
            }
            0x80103E58 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000570));
                                p.w16(p.r[17].wrapping_add(0x0000082E), p.r[2] as u16);
                p.pc = 0x80103E64;
            }
            0x80103E64 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000D4));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[3] = 0xB60B0000;
                p.pc = if b_taken { 0x80103F6C } else { 0x80103E74 };
                if b_taken { return; }
            }
            0x80103E74 => {
                p.cycles += 14;
                p.r[3] = p.r[3] | 0x60B7;
                p.r[2] = p.r[18] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r[2] << 1;
                p.r[4] = 0u32 | 0xB4;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 12;
                p.op_mult(p.r[4], p.r[3]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80103EB0 } else { 0x80103EAC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80103eac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80103EAC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80103EB0;
            }
            0x80103EB0 => {
                p.cycles += 8;
                p.r[5] = p.hi;
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103F6C } else { 0x80103ED0 };
            }
            0x80103ED0 => {
                p.cycles += 3;
                p.r[16] = p.r8(p.r[17].wrapping_add(0x00000812)) as u32;
                p.r[31] = 0x80103EDC;
                p.r[16] = p.r[16] & 0xFF;
                p.pc = 0x80138888;
                return;
            }
            0x80103EDC => {
                p.cycles += 10;
                p.r[3] = 0x63E70000;
                p.r[3] = p.r[3] | 0x63F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.hi;
                p.r[3] = ((p.r[5] as i32) >> 7) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[3] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80103F44 } else { 0x80103F04 };
            }
            0x80103F04 => {
                p.cycles += 8;
                p.w8(p.r[17].wrapping_add(0x0000080D), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000815)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80103F34 } else { 0x80103F24 };
            }
            0x80103F24 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x0000005E), p.r[3] as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), 0u32 as u8);
                p.pc = 0x80103F6C;
            }
            0x80103F34 => {
                p.cycles += 4;
                p.w8(p.r[17].wrapping_add(0x0000005E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), p.r[3] as u8);
                p.pc = 0x80103F6C;
            }
            0x80103F44 => {
                p.cycles += 7;
                p.w8(p.r[17].wrapping_add(0x0000005E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000060), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000082E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x80103F6C } else { 0x80103F60 };
            }
            0x80103F60 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000570));
                                p.w16(p.r[17].wrapping_add(0x0000082E), p.r[2] as u16);
                p.pc = 0x80103F6C;
            }
            0x80103F6C => {
                p.cycles += 2;
                p.r[31] = 0x80103F74;
                p.pc = 0x80129AF8;
                return;
            }
            0x80103F74 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80103F9C } else { 0x80103F80 };
            }
            0x80103F80 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80103F9C } else { 0x80103F90 };
            }
            0x80103F90 => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x0000005F), 0u32 as u8);
                p.r[31] = 0x80103F9C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8010FD44;
                return;
            }
            0x80103F9C => {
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
            0x80103FB8 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.pc = if b_taken { 0x8010402C } else { 0x80103FF4 };
            }
            0x80103FF4 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80104008;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x80104008 => {
                p.cycles += 9;
                p.r[8] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[21] = p.r[17].wrapping_add(0x000006DC);
                p.r[22] = p.r[17].wrapping_add(0x000000D0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[8]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[18] = p.r[17].wrapping_add(0x000007C8);
                p.r[30] = 0u32 | 0x14;
                p.r[8] = p.r[17].wrapping_add(0x0000009C);
                p.pc = 0x80104060;
            }
            0x8010402C => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80104040;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x80104040 => {
                p.cycles += 8;
                p.r[8] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[30] = p.r32(p.r[28].wrapping_add(0x00000570));
                p.r[21] = p.r[17].wrapping_add(0x0000071C);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[8]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[22] = p.r[17].wrapping_add(0x00000044);
                p.r[18] = p.r[17].wrapping_add(0x00000808);
                p.r[8] = p.r[17].wrapping_add(0x0000006C);
                p.pc = 0x80104060;
            }
            0x80104060 => {
                p.cycles += 11;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[19] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000D)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[23] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80104170 } else { 0x8010408C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010408c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010408C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x80104098;
                p.pc = 0x8011D854;
                return;
            }
            0x80104098 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80104170 } else { 0x801040A4 };
            }
            0x801040A4 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801040B8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x801040B8 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x801040D4 } else { 0x801040C8 };
            }
            0x801040C8 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x801040E0;
            }
            0x801040D4 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.pc = 0x801040E0;
            }
            0x801040E0 => {
                p.cycles += 4;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x801040F0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011EBE0;
                return;
            }
            0x801040F0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80104170 } else { 0x801040FC };
            }
            0x801040FC => {
                p.cycles += 2;
                p.r[31] = 0x80104104;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011EBAC;
                return;
            }
            0x80104104 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x00000034));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x80104120 } else { 0x8010411C };
            }
            0x8010411C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x80104120;
            }
            0x80104120 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80104170 } else { 0x8010412C };
            }
            0x8010412C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[3] = p.r[30].wrapping_add(0xFFFFFFF6);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80104170 } else { 0x80104148 };
            }
            0x80104148 => {
                p.cycles += 9;
                p.r[2] = 0u32 | 0x1;
                p.w16(p.r[18].wrapping_add(0x00000026), 0u32 as u16);
                p.w8(p.r[22].wrapping_add(0x0000001A), p.r[2] as u8);
                p.w8(p.r[22].wrapping_add(0x0000001D), p.r[2] as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80104170 } else { 0x8010416C };
            }
            0x8010416C => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x80104170;
            }
            0x80104170 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x801041A0 } else { 0x80104184 };
            }
            0x80104184 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                p.pc = 0x801046C8;
                return;
            }
            0x801041A0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x801041B8 } else { 0x801041B0 };
            }
            0x801041B0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0u32 | 0x8;
                p.pc = if b_taken { 0x801041CC } else { 0x801041B8 };
                if b_taken { return; }
            }
            0x801041B8 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[22].wrapping_add(0x0000001D), p.r[2] as u8);
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x8;
                p.pc = if b_taken { 0x8010425C } else { 0x801041CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801041cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801041CC => {
                p.cycles += 2;
                let b_taken = p.r[23] == p.r[16];
                p.r[2] = p.r[23] << 1;
                p.pc = if b_taken { 0x801041EC } else { 0x801041D4 };
            }
            0x801041D4 => {
                p.cycles += 6;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x8010425C } else { 0x801041EC };
            }
            0x801041EC => {
                p.cycles += 4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x801041FC;
                p.r[6] = 0u32 | 0x8;
                p.pc = 0x801073B4;
                return;
            }
            0x801041FC => {
                p.cycles += 3;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801046C8 } else { 0x80104208 };
                if b_taken { return; }
            }
            0x80104208 => {
                p.cycles += 2;
                let b_taken = p.r[23] != p.r[16];
                p.pc = if b_taken { 0x801046C8 } else { 0x80104210 };
                if b_taken { return; }
            }
            0x80104210 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801046C8 } else { 0x80104220 };
                if b_taken { return; }
            }
            0x80104220 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801046C8 } else { 0x80104230 };
                if b_taken { return; }
            }
            0x80104230 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801046C8 } else { 0x80104248 };
                if b_taken { return; }
            }
            0x80104248 => {
                p.cycles += 2;
                p.r[31] = 0x80104250;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D392C;
                return;
            }
            0x80104250 => {
                p.cycles += 3;
                p.w8(p.r[22].wrapping_add(0x0000001D), 0u32 as u8);
                p.pc = 0x801046C8;
                return;
            }
            0x8010425C => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80104294 } else { 0x80104274 };
            }
            0x80104274 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80104294 } else { 0x80104284 };
            }
            0x80104284 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801042A0 } else { 0x80104294 };
            }
            0x80104294 => {
                p.cycles += 3;
                p.w8(p.r[22].wrapping_add(0x0000001A), 0u32 as u8);
                p.pc = 0x801046C8;
                return;
            }
            0x801042A0 => {
                p.cycles += 4;
                p.w16(p.r[18].wrapping_add(0x00000026), p.r[30] as u16);
                p.r[2] = if p.r[23] < 0x00000009 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] << 2;
                p.pc = if b_taken { 0x80104688 } else { 0x801042B0 };
                if b_taken { return; }
            }
            0x801042B0 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF10C));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x801042C8 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801042D4;
                p.r[5] = p.r[20] & 0xFF;
                p.pc = 0x80105A7C;
                return;
            }
            0x801042D4 => {
                p.cycles += 2;
                p.r[2] = p.r[23] << 1;
                p.pc = 0x8010468C;
                return;
            }
            0x801042DC => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x801042EC;
                p.r[6] = p.r[20] & 0xFF;
                p.pc = 0x801052BC;
                return;
            }
            0x801042EC => {
                p.cycles += 2;
                p.r[2] = p.r[23] << 1;
                p.pc = 0x8010468C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801042f4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801042F4 => {
                p.cycles += 2;
                p.r[31] = 0x801042FC;
                p.pc = 0x80109F14;
                return;
            }
            0x801042FC => {
                p.cycles += 3;
                p.r[17] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[17] as i32) < 0;
                p.r[2] = p.r[23] << 1;
                p.pc = if b_taken { 0x8010468C } else { 0x80104308 };
                if b_taken { return; }
            }
            0x80104308 => {
                p.cycles += 13;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000118));
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x0000488A), p.r[2] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[2] = 0u32 | 0xF0;
                let b_taken = p.r[8] != p.r[2];
                p.r[2] = p.r[17] << 2;
                p.pc = if b_taken { 0x80104358 } else { 0x8010433C };
            }
            0x8010433C => {
                p.cycles += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004860);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000554));
                p.pc = 0x8010436C;
            }
            0x80104358 => {
                p.cycles += 5;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004860);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000558));
                p.pc = 0x8010436C;
            }
            0x8010436C => {
                p.cycles += 16;
                                p.w32(p.r[3].wrapping_add(0x0000011C), p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004860);
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[3] = 0u32 | 0x1;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801043D0 } else { 0x801043AC };
            }
            0x801043AC => {
                p.cycles += 9;
                p.w8(p.r[18].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000002C));
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x801043E0;
            }
            0x801043D0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x0000002C));
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000034));
                p.pc = 0x801043E0;
            }
            0x801043E0 => {
                p.cycles += 11;
                                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00004860);
                p.r[16] = p.r[17] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0u32 | 0x8;
                p.r[31] = 0x8010440C;
                p.r[4] = p.r[4].wrapping_add(0x000000A0);
                p.pc = 0x80138878;
                return;
            }
            0x8010440C => {
                p.cycles += 6;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[19] = p.r[21].wrapping_add(0x00000020);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x80104424;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x80104424 => {
                p.cycles += 27;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = p.r[17] << 1;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 4;
                p.r[3] = 0u32 | 0x190;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000488C), p.r[3] as u16);
                p.r[3] = 0u32 | 0x64;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000488E), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004894), p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000048B4), p.r[4]);
                p.r[31] = 0x80104490;
                p.pc = 0x800D1C18;
                return;
            }
            0x80104490 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x801044A8 } else { 0x80104498 };
            }
            0x80104498 => {
                p.cycles += 2;
                p.r[31] = 0x801044A0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x801044A0 => {
                p.cycles += 2;
                p.pc = 0x801044B0;
            }
            0x801044A8 => {
                p.cycles += 2;
                p.r[31] = 0x801044B0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801044B0 => {
                p.cycles += 2;
                p.r[31] = 0x801044B8;
                p.pc = 0x800D3590;
                return;
            }
            0x801044B8 => {
                p.cycles += 2;
                p.r[31] = 0x801044C0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801044C0 => {
                p.cycles += 8;
                p.r[4] = 0u32 | 0x12;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x63;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x801044E0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800D33FC;
                return;
            }
            0x801044E0 => {
                p.cycles += 2;
                p.r[2] = p.r[23] << 1;
                p.pc = 0x8010468C;
                return;
            }
            0x801044E8 => {
                p.cycles += 2;
                p.r[31] = 0x801044F0;
                p.pc = 0x80129AF8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801044f0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801044F0 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80104518 } else { 0x801044FC };
            }
            0x801044FC => {
                p.cycles += 2;
                p.r[31] = 0x80104504;
                p.pc = 0x800D65EC;
                return;
            }
            0x80104504 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x80104518 } else { 0x80104510 };
            }
            0x80104510 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801045BC } else { 0x80104518 };
                if b_taken { return; }
            }
            0x80104518 => {
                p.cycles += 2;
                p.r[31] = 0x80104520;
                p.pc = 0x80129AF8;
                return;
            }
            0x80104520 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80104558 } else { 0x8010452C };
            }
            0x8010452C => {
                p.cycles += 2;
                p.r[31] = 0x80104534;
                p.pc = 0x80129AF8;
                return;
            }
            0x80104534 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80104558 } else { 0x80104540 };
            }
            0x80104540 => {
                p.cycles += 2;
                p.r[31] = 0x80104548;
                p.pc = 0x80129AF8;
                return;
            }
            0x80104548 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x8;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[20] & 0xFF;
                p.pc = if b_taken { 0x801045B4 } else { 0x80104554 };
                if b_taken { return; }
            }
            0x80104554 => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80104558;
            }
            0x80104558 => {
                p.cycles += 2;
                p.r[31] = 0x80104560;
                p.r[5] = p.r[20] & 0xFF;
                p.pc = 0x80107B00;
                return;
            }
            0x80104560 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] << 1;
                p.pc = if b_taken { 0x8010468C } else { 0x80104568 };
                if b_taken { return; }
            }
            0x80104568 => {
                p.cycles += 2;
                p.r[31] = 0x80104570;
                p.pc = 0x800D1C18;
                return;
            }
            0x80104570 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[21].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80104588 } else { 0x80104578 };
            }
            0x80104578 => {
                p.cycles += 2;
                p.r[31] = 0x80104580;
                p.r[4] = p.r[21].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80104580 => {
                p.cycles += 2;
                p.pc = 0x80104590;
            }
            0x80104588 => {
                p.cycles += 2;
                p.r[31] = 0x80104590;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80104590 => {
                p.cycles += 2;
                p.r[31] = 0x80104598;
                p.pc = 0x800D35A0;
                return;
            }
            0x80104598 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x40;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x801045AC;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801045ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801045AC => {
                p.cycles += 2;
                p.r[2] = p.r[23] << 1;
                p.pc = 0x8010468C;
            }
            0x801045B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] << 1;
                p.pc = if b_taken { 0x8010468C } else { 0x801045BC };
            }
            0x801045BC => {
                p.cycles += 2;
                p.r[31] = 0x801045C4;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D392C;
                return;
            }
            0x801045C4 => {
                p.cycles += 2;
                p.pc = 0x801046C8;
            }
            0x801045CC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8010466C } else { 0x801045DC };
            }
            0x801045DC => {
                p.cycles += 17;
                p.w8(p.r[18].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.r[3] = p.r[23] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[18]);
                p.w16(p.r[18].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                p.r[31] = 0x80104620;
                p.pc = 0x800D1C18;
                return;
            }
            0x80104620 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[21].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80104638 } else { 0x80104628 };
            }
            0x80104628 => {
                p.cycles += 2;
                p.r[31] = 0x80104630;
                p.r[4] = p.r[21].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80104630 => {
                p.cycles += 2;
                p.pc = 0x80104640;
            }
            0x80104638 => {
                p.cycles += 2;
                p.r[31] = 0x80104640;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80104640 => {
                p.cycles += 2;
                p.r[31] = 0x80104648;
                p.pc = 0x800D3590;
                return;
            }
            0x80104648 => {
                p.cycles += 2;
                p.r[31] = 0x80104650;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80104650 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0x13;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80104664;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80104664 => {
                p.cycles += 2;
                p.pc = 0x80104670;
            }
            0x8010466C => {
                p.cycles += 1;
                p.w8(p.r[18].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x80104670;
            }
            0x80104670 => {
                p.cycles += 6;
                p.r[5] = p.r8(p.r[18].wrapping_add(0x0000000D)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[20] & 0xFF;
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x80104688;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.pc = 0x80109518;
                return;
            }
            0x80104688 => {
                p.cycles += 1;
                p.r[2] = p.r[23] << 1;
                p.pc = 0x8010468C;
            }
            0x8010468C => {
                p.cycles += 10;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w8(p.r[22].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[22].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[2].wrapping_add(0x0000000E), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000000E)) as u32;
                let b_taken = p.r[23] == 0u32;
                p.pc = if b_taken { 0x801046C8 } else { 0x801046B4 };
            }
            0x801046B4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                p.pc = 0x801046C8;
            }
            0x801046C8 => {
                p.cycles += 13;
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
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801046fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801046FC => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF50);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000009C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[16]);
                p.pc = if b_taken { 0x80104784 } else { 0x80104738 };
            }
            0x80104738 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[20] = p.r[17].wrapping_add(0x0000014C);
                p.r[16] = p.r[17].wrapping_add(0x000006DC);
                p.r[8] = p.r[17].wrapping_add(0x000000D0);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80104758;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x80104758 => {
                p.cycles += 11;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[18] = p.r[17].wrapping_add(0x000007C8);
                p.r[19] = p.r[17].wrapping_add(0x0000009C);
                p.r[8] = 0u32 | 0x14;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[3] = p.r[3] << 16;
                p.r[21] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = 0x801047CC;
            }
            0x80104784 => {
                p.cycles += 7;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[20] = p.r[17].wrapping_add(0x000004FC);
                p.r[8] = p.r[17].wrapping_add(0x00000044);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x801047A0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x801047A0 => {
                p.cycles += 11;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x00000570));
                p.r[16] = p.r[17].wrapping_add(0x0000071C);
                p.r[18] = p.r[17].wrapping_add(0x00000808);
                p.r[19] = p.r[17].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000032);
                p.r[3] = p.r[3] << 16;
                p.r[21] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[8]);
                p.pc = 0x801047CC;
            }
            0x801047CC => {
                p.cycles += 7;
                p.w16(p.r[29].wrapping_add(0x00000078), p.r[4] as u16);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000026)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 16;
                let b_taken = (p.r[3] as i32) > 0;
                p.r[5] = ((p.r[2] as i32) >> 24) as u32;
                p.pc = if b_taken { 0x80104F3C } else { 0x801047E8 };
                if b_taken { return; }
            }
            0x801047E8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x6B;
                let b_taken = p.r[5] == p.r[2];
                p.pc = if b_taken { 0x80104F3C } else { 0x801047F4 };
                if b_taken { return; }
            }
            0x801047F4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010481C } else { 0x80104804 };
            }
            0x80104804 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x0000001C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80104830 } else { 0x8010481C };
            }
            0x8010481C => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                                p.w8(p.r[8].wrapping_add(0x0000001C), 0u32 as u8);
                p.pc = 0x80104F3C;
                return;
            }
            0x80104830 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[5].wrapping_add(0xFFFFFF9C);
                p.pc = if b_taken { 0x80104F3C } else { 0x80104840 };
                if b_taken { return; }
            }
            0x80104840 => {
                p.cycles += 3;
                p.r[2] = if p.r[3] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80104F04 } else { 0x8010484C };
                if b_taken { return; }
            }
            0x8010484C => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF134));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80104864 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80104EF0 } else { 0x80104880 };
                if b_taken { return; }
            }
            0x80104880 => {
                p.cycles += 2;
                p.r[31] = 0x80104888;
                p.r[6] = p.r[22] & 0xFF;
                p.pc = 0x801052BC;
                return;
            }
            0x80104888 => {
                p.cycles += 2;
                p.pc = 0x80104AC8;
                return;
            }
            0x80104890 => {
                p.cycles += 3;
                p.r[6] = p.r[22] & 0xFF;
                let b_taken = p.r[6] != 0u32;
                p.pc = if b_taken { 0x801048B4 } else { 0x8010489C };
            }
            0x8010489C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80104F04 } else { 0x801048B4 };
                if b_taken { return; }
            }
            0x801048B4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80104928 } else { 0x801048D0 };
                if b_taken { return; }
            }
            0x801048D0 => {
                p.cycles += 2;
                p.r[31] = 0x801048D8;
                p.r[5] = 0u32 | 0x65;
                p.pc = 0x80109518;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801048d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801048D8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[31] = 0x801048F0;
                p.pc = 0x800D1C18;
                return;
            }
            0x801048F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80104908 } else { 0x801048F8 };
            }
            0x801048F8 => {
                p.cycles += 2;
                p.r[31] = 0x80104900;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80104900 => {
                p.cycles += 2;
                p.pc = 0x80104910;
            }
            0x80104908 => {
                p.cycles += 2;
                p.r[31] = 0x80104910;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80104910 => {
                p.cycles += 2;
                p.r[31] = 0x80104918;
                p.pc = 0x800D3590;
                return;
            }
            0x80104918 => {
                p.cycles += 2;
                p.r[31] = 0x80104920;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80104920 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x14;
                p.pc = 0x80104ED8;
                return;
            }
            0x80104928 => {
                p.cycles += 2;
                let b_taken = p.r[6] == 0u32;
                p.pc = if b_taken { 0x80104F04 } else { 0x80104930 };
                if b_taken { return; }
            }
            0x80104930 => {
                p.cycles += 2;
                p.pc = 0x80104EFC;
                return;
            }
            0x80104938 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x80104EF4 } else { 0x80104954 };
                if b_taken { return; }
            }
            0x80104954 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80104AC8 } else { 0x80104964 };
                if b_taken { return; }
            }
            0x80104964 => {
                p.cycles += 2;
                p.r[31] = 0x8010496C;
                p.pc = 0x80109F54;
                return;
            }
            0x8010496C => {
                p.cycles += 3;
                p.r[5] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80104AC8 } else { 0x80104978 };
                if b_taken { return; }
            }
            0x80104978 => {
                p.cycles += 11;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004A68);
                p.w8(p.r[19].wrapping_add(0x0000000E), p.r[2] as u8);
                p.r[2] = p.r[5] << 2;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[22] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801049C0 } else { 0x801049A4 };
            }
            0x801049A4 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00004A7A), p.r[3] as u16);
                p.pc = 0x801049C0;
            }
            0x801049C0 => {
                p.cycles += 17;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004A7C), p.r[8]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[3] = 0u32 | 0x3C;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00004A78), p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004A80), p.r[4]);
                p.pc = 0x80104AC8;
                return;
            }
            0x80104A04 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80104EF0 } else { 0x80104A20 };
                if b_taken { return; }
            }
            0x80104A20 => {
                p.cycles += 4;
                p.r[5] = p.r[22] & 0xFF;
                p.r[6] = 0u32 | 0x7;
                p.r[31] = 0x80104A30;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x80104A30 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[31] = 0x80104A48;
                p.pc = 0x800D1C18;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104a48(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80104A48 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80104A60 } else { 0x80104A50 };
            }
            0x80104A50 => {
                p.cycles += 2;
                p.r[31] = 0x80104A58;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80104A58 => {
                p.cycles += 2;
                p.pc = 0x80104A68;
            }
            0x80104A60 => {
                p.cycles += 2;
                p.r[31] = 0x80104A68;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80104A68 => {
                p.cycles += 2;
                p.r[31] = 0x80104A70;
                p.pc = 0x800D3590;
                return;
            }
            0x80104A70 => {
                p.cycles += 2;
                p.r[31] = 0x80104A78;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80104A78 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x10;
                p.pc = 0x80104ED8;
                return;
            }
            0x80104A80 => {
                p.cycles += 2;
                p.r[31] = 0x80104A88;
                p.pc = 0x8011EDB8;
                return;
            }
            0x80104A88 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80104F04 } else { 0x80104A90 };
                if b_taken { return; }
            }
            0x80104A90 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80104F04 } else { 0x80104AA0 };
                if b_taken { return; }
            }
            0x80104AA0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80104EF0 } else { 0x80104ABC };
                if b_taken { return; }
            }
            0x80104ABC => {
                p.cycles += 3;
                p.w8(p.r[18].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0u32 | 0x78;
                p.w16(p.r[18].wrapping_add(0x00000034), p.r[2] as u16);
                p.pc = 0x80104AC8;
            }
            0x80104AC8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[2] as u16);
                p.pc = 0x80104F04;
                return;
            }
            0x80104AE0 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC7C);
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x80104EF4 } else { 0x80104AFC };
                if b_taken { return; }
            }
            0x80104AFC => {
                p.cycles += 20;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC7C);
                p.w16(p.r[18].wrapping_add(0x00000030), p.r[2] as u16);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DA)) as u32;
                p.r[30] = p.r[16].wrapping_add(0x00000050);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[23] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DC)) as u32;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[19] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80104B4C;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80104B4C => {
                p.cycles += 23;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF9C);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[31] = 0x80104BA8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[3]);
                p.pc = 0x80154118;
                return;
            }
            0x80104BA8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[31] = 0x80104BB4;
                p.pc = 0x8013F260;
                return;
            }
            0x80104BB4 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[31] = 0x80104BC8;
                p.pc = 0x8013F33C;
                return;
            }
            0x80104BC8 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.r[31] = 0x80104BDC;
                p.pc = 0x8013F260;
                return;
            }
            0x80104BDC => {
                p.cycles += 9;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[8] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[8]);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[31] = 0x80104C00;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.pc = 0x80109F94;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

