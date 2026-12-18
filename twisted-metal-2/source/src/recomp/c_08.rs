// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800DD014 {
        if v_pc < 0x800DC8B0 {
            if v_pc >= 0x800DC00C && v_pc <= 0x800DC160 { f_800dc00c(p); return; }
            if v_pc >= 0x800DC168 && v_pc <= 0x800DC340 { f_800dc168(p); return; }
            if v_pc >= 0x800DC348 && v_pc <= 0x800DC57C { f_800dc348(p); return; }
            if v_pc >= 0x800DC590 && v_pc <= 0x800DC784 { f_800dc590(p); return; }
            if v_pc >= 0x800DC78C && v_pc <= 0x800DC8A8 { f_800dc78c(p); return; }
        } else {
            if v_pc >= 0x800DC8B0 && v_pc <= 0x800DCA50 { f_800dc8b0(p); return; }
            if v_pc >= 0x800DCA68 && v_pc <= 0x800DCB88 { f_800dca68(p); return; }
            if v_pc >= 0x800DCB98 && v_pc <= 0x800DCCC4 { f_800dcb98(p); return; }
            if v_pc >= 0x800DCCCC && v_pc <= 0x800DCEA8 { f_800dcccc(p); return; }
            if v_pc >= 0x800DCEB4 && v_pc <= 0x800DD000 { f_800dceb4(p); return; }
        }
    } else {
        if v_pc < 0x800DD874 {
            if v_pc >= 0x800DD014 && v_pc <= 0x800DD1A4 { f_800dd014(p); return; }
            if v_pc >= 0x800DD1AC && v_pc <= 0x800DD388 { f_800dd1ac(p); return; }
            if v_pc >= 0x800DD394 && v_pc <= 0x800DD4E0 { f_800dd394(p); return; }
            if v_pc >= 0x800DD528 && v_pc <= 0x800DD700 { f_800dd528(p); return; }
            if v_pc >= 0x800DD72C && v_pc <= 0x800DD870 { f_800dd72c(p); return; }
        } else {
            if v_pc >= 0x800DD874 && v_pc <= 0x800DDA0C { f_800dd874(p); return; }
            if v_pc >= 0x800DDA14 && v_pc <= 0x800DDB40 { f_800dda14(p); return; }
            if v_pc >= 0x800DDB7C && v_pc <= 0x800DDD44 { f_800ddb7c(p); return; }
            if v_pc >= 0x800DDD58 && v_pc <= 0x800DDEA4 { f_800ddd58(p); return; }
            if v_pc >= 0x800DDEAC && v_pc <= 0x800DDFF8 { f_800ddeac(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800dc00c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DC00C => {
                cyc += 3;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800DC018;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            0x800DC018 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DC078 } else { 0x800DC030 };
            }
            0x800DC030 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DC078 } else { 0x800DC048 };
            }
            0x800DC048 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DC078 } else { 0x800DC060 };
            }
            0x800DC060 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000A;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DC098 } else { 0x800DC078 };
            }
            0x800DC078 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.r8(p.r[17]) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 24;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.r[31] = 0x800DC098;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x800D3490; return;
            }
            0x800DC098 => {
                cyc += 3;
                p.r[20] = p.r[20].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[20] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800DB828; return; }
                cur_pc = 0x800DC0A4;
            }
            0x800DC0A4 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800DC2CC; return; }
                cur_pc = 0x800DC0B4;
            }
            0x800DC0B4 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800DC0D0 } else { 0x800DC0CC };
            }
            0x800DC0CC => {
                cyc += 1;
                p.w32(p.r[3].wrapping_add(0x000000B0), 0u32);
                cur_pc = 0x800DC0D0;
            }
            0x800DC0D0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000E;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800DC168; return; }
                cur_pc = 0x800DC0E8;
            }
            0x800DC0E8 => {
                cyc += 2;
                p.r[31] = 0x800DC0F0;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800DC0F0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = if b_taken { 0x800DC120 } else { 0x800DC0F8 };
            }
            0x800DC0F8 => {
                cyc += 2;
                p.r[31] = 0x800DC100;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800DC100 => {
                cyc += 2;
                p.r[31] = 0x800DC108;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800DC108 => {
                cyc += 2;
                p.r[31] = 0x800DC110;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800DC110 => {
                cyc += 4;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x800DC13C;
            }
            0x800DC120 => {
                cyc += 2;
                p.r[31] = 0x800DC128;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800DC128 => {
                cyc += 2;
                p.r[31] = 0x800DC130;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800DC130 => {
                cyc += 3;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[2];
                p.r[6] = 0x00000000;
                cur_pc = 0x800DC13C;
            }
            0x800DC13C => {
                cyc += 2;
                p.r[31] = 0x800DC144;
                p.r[7] = 0x0000004B;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800DC144 => {
                cyc += 4;
                p.r[16] = p.r[29].wrapping_add(0x00000048);
                p.r[4] = p.r[16];
                p.r[31] = 0x800DC154;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111AB0; return;
            }
            0x800DC154 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DC160;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x800DC160 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800DC1D8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc168(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DC168 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000003D;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DC1C8 } else { 0x800DC180 };
            }
            0x800DC180 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x800DC18C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111B20; return;
            }
            0x800DC18C => {
                cyc += 2;
                p.r[16] = 0x00000000;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = 0x800DC194;
            }
            0x800DC194 => {
                cyc += 4;
                p.r[5] = 0x000000A4;
                p.r[6] = 0x000000A4;
                p.r[31] = 0x800DC1A4;
                p.r[7] = 0x000000A4;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800DC1A4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800DC1B0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801113F4; return;
            }
            0x800DC1B0 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000048);
                cur_pc = if b_taken { 0x800DC194 } else { 0x800DC1C0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800DC1C0 => {
                cyc += 2;
                cur_pc = 0x800DC1D8;
            }
            0x800DC1C8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0x00000000;
                p.r[31] = 0x800DC1D8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800DC1D8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DC23C } else { 0x800DC1F0 };
            }
            0x800DC1F0 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = 0x00000000;
                p.r[31] = 0x800DC218;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800DC218 => {
                cyc += 9;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF88);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[31] = 0x800DC23C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8010C020; return;
            }
            0x800DC23C => {
                cyc += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x800DC248;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D914C; return;
            }
            0x800DC248 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DC290 } else { 0x800DC260 };
            }
            0x800DC260 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DC290 } else { 0x800DC278 };
            }
            0x800DC278 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000A;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DC2CC } else { 0x800DC290 };
            }
            0x800DC290 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[3] = 0x0000000F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DC2CC } else { 0x800DC2A8 };
            }
            0x800DC2A8 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.r8(p.r[17]) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 24;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.r[31] = 0x800DC2C8;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x800D3490; return;
            }
            0x800DC2C8 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800DC2CC;
            }
            0x800DC2CC => {
                cyc += 2;
                p.r[31] = 0x800DC2D4;
                p.r[5] = p.r[30];
                p.cycles = cyc; p.pc = 0x800D9238; return;
            }
            0x800DC2D4 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DC308 => {
                cyc += 3;
                p.r[2] = if p.r[4] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 4;
                cur_pc = if b_taken { 0x800DC33C } else { 0x800DC314 };
            }
            0x800DC314 => {
                cyc += 10;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A5B08;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800DC340;
            }
            0x800DC33C => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x800DC340;
            }
            0x800DC340 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc348(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DC348 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                cur_pc = 0x800DC368;
            }
            0x800DC368 => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[2] as i32) < -11 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DC3A4 } else { 0x800DC380 };
            }
            0x800DC380 => {
                cyc += 4;
                p.r[4] = p.r[17] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x800DC390;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D914C; return;
            }
            0x800DC390 => {
                cyc += 5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < -11 { 1 } else { 0 };
                cur_pc = 0x800DC3A4;
            }
            0x800DC3A4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DC3C4 } else { 0x800DC3AC };
            }
            0x800DC3AC => {
                cyc += 4;
                p.r[4] = 0x801A0000;
                p.r[4] = 0x801A5B08;
                p.r[31] = 0x800DC3BC;
                p.r[4] = p.r[16].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x800DB110; return;
            }
            0x800DC3BC => {
                cyc += 2;
                cur_pc = 0x800DC3D8;
            }
            0x800DC3C4 => {
                cyc += 5;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00005BF8));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x800DC3D8;
            }
            0x800DC3D8 => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x00005B0A)) as i16 as i32) as u32;
                p.r[2] = 0x00000033;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800DC40C } else { 0x800DC3F0 };
            }
            0x800DC3F0 => {
                cyc += 6;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00005B0C)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DC40C } else { 0x800DC408 };
            }
            0x800DC408 => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x800DC40C;
            }
            0x800DC40C => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x000003D4);
                cur_pc = if b_taken { 0x800DC368 } else { 0x800DC41C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800DC41C => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x800DC440 } else { 0x800DC424 };
            }
            0x800DC424 => {
                cyc += 2;
                p.r[31] = 0x800DC42C;
                p.r[4] = 0x00000033;
                p.cycles = cyc; p.pc = 0x800D3638; return;
            }
            0x800DC42C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DC440 } else { 0x800DC438 };
            }
            0x800DC438 => {
                cyc += 2;
                p.r[31] = 0x800DC440;
                p.r[4] = 0x00000033;
                p.cycles = cyc; p.pc = 0x800D3464; return;
            }
            0x800DC440 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DC45C => {
                cyc += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[3] = 0x00000005;
                p.r[2] = 0x00000028;
                p.r[1] = 0x80180000;
                p.w8_ram(0x6077E, 24, p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x6077F, 24, p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60784, 24, p.r[3] as u8);
                p.r[3] = 0x00000140;
                p.r[1] = 0x80180000;
                p.w8_ram(0x60785, 24, p.r[2] as u8);
                p.r[2] = 0x000000F0;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80181DF8;
                p.r[1] = 0x80180000;
                p.w8_ram(0x6077F, 0, p.r[5] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x6077F, 8, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x6077F, 16, p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60785, 0, p.r[5] as u8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60785, 8, p.r[6] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60785, 16, p.r[7] as u8);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60780, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60780, 16, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60781, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60781, 16, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60782, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60782, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60783, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60783, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60786, 0, 0u32 as u16);
                cur_pc = 0x800DC51C;
            }
            0x800DC51C => {
                cyc += 16;
                p.r[1] = 0x80180000;
                p.w16_ram(0x60786, 16, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60787, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60787, 16, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60788, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60788, 16, p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60789, 0, p.r[3] as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x60789, 16, p.r[2] as u16);
                p.r[31] = 0x800DC55C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80144C54; return;
            }
            0x800DC55C => {
                cyc += 2;
                p.r[31] = 0x800DC564;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800DC564 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] << 1;
                cur_pc = if b_taken { 0x800DC578 } else { 0x800DC56C };
            }
            0x800DC56C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000008C), p.r[2]);
                cur_pc = 0x800DC57C;
            }
            0x800DC578 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x0000008C), p.r[16]);
                cur_pc = 0x800DC57C;
            }
            0x800DC57C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc590(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DC590 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000064));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181DF8;
                p.r[31] = 0x800DC5B8;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x800DC5B8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000008C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28].wrapping_add(0x0000008C), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DC64C } else { 0x800DC5D4 };
            }
            0x800DC5D4 => {
                cyc += 30;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6077F] & 0xFF;
                p.r[6] = 0x80180000;
                p.r[6] = (p.ram[0x6077F] >> 8) & 0xFF;
                p.r[5] = 0x80180000;
                p.r[5] = (p.ram[0x6077F] >> 16) & 0xFF;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.r[4] = ((p.r[4] as i32) >> 2) as u32;
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3].wrapping_add(0x00000080);
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(0x00000080);
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.r[1] = 0x80180000;
                p.w8_ram(0x6077F, 0, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x6077F, 8, p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x6077F, 16, p.r[2] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60785, 0, p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60785, 8, p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.w8_ram(0x60785, 16, p.r[2] as u8);
                cur_pc = 0x800DC64C;
            }
            0x800DC64C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DC65C => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.r[20] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.r[19] = p.r[7];
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x0000002C);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.r[31] = 0x800DC6A8;
                p.r[4] = p.r[22];
                p.cycles = cyc; p.pc = 0x8011D2C8; return;
            }
            0x800DC6A8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800DC6F8 } else { 0x800DC6B4 };
            }
            0x800DC6B4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000028)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DC6DC } else { 0x800DC6C4 };
            }
            0x800DC6C4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[31] = 0x800DC6D0;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800DC6D0 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800DC6F4;
            }
            0x800DC6DC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[31] = 0x800DC6E8;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800DC6E8 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800DC6F4;
            }
            0x800DC6F4 => {
                cyc += 1;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DC6F8;
            }
            0x800DC6F8 => {
                cyc += 4;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFE0C);
                p.r[2] = if p.r[2] < 0x0000157C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0xFFFFF251);
                cur_pc = if b_taken { 0x800DC748 } else { 0x800DC708 };
            }
            0x800DC708 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[16];
                cur_pc = if b_taken { 0x800DC75C } else { 0x800DC714 };
            }
            0x800DC714 => {
                cyc += 2;
                p.r[31] = 0x800DC71C;
                p.cycles = cyc; p.pc = 0x801250CC; return;
            }
            0x800DC71C => {
                cyc += 11;
                p.r[3] = p.r[16] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3].wrapping_add(0xFFFFD8F0)) as u32;
                p.r[3] = p.r16(p.r[3].wrapping_add(0xFFFFD8F2)) as u32;
                p.r[16] = 0x00000008;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[20] = ((p.r[3] as i32) >> 16) as u32;
                cur_pc = 0x800DC748;
            }
            0x800DC748 => {
                cyc += 4;
                p.r[2] = p.r[16].wrapping_add(0xFFFFF251);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 6000 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DC760 } else { 0x800DC758 };
            }
            0x800DC758 => {
                cyc += 1;
                p.r[17] = p.r[16];
                cur_pc = 0x800DC75C;
            }
            0x800DC75C => {
                cyc += 1;
                p.r[2] = if (p.r[16] as i32) < 6000 { 1 } else { 0 };
                cur_pc = 0x800DC760;
            }
            0x800DC760 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = if b_taken { 0x800DC778 } else { 0x800DC768 };
            }
            0x800DC768 => {
                cyc += 3;
                p.r[4] = p.r[16].wrapping_add(0xFFFFE890);
                p.r[31] = 0x800DC774;
                p.r[5] = p.r[21];
                p.cycles = cyc; p.pc = 0x80127228; return;
            }
            0x800DC774 => {
                cyc += 1;
                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x800DC778;
            }
            0x800DC778 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000063 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000008;
                if b_taken { p.cycles = cyc; p.pc = 0x800DC7B4; return; }
                cur_pc = 0x800DC784;
            }
            0x800DC784 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = if b_taken { 0x800DC7B4 } else { 0x800DC78C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc78c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DC78C => {
                cyc += 2;
                p.r[31] = 0x800DC794;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x8013FE04; return;
            }
            0x800DC794 => {
                cyc += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.r[4] = p.r[16];
                p.r[5] = p.r[19];
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800DC7AC;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x800DC7AC => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x800DC860;
            }
            0x800DC7B4 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 521 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[17] as i32) < 519 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DC7F0 } else { 0x800DC7C0 };
            }
            0x800DC7C0 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 3005 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x800DC860 } else { 0x800DC7CC };
            }
            0x800DC7CC => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 3007 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[17] as i32) < 3505 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DC828 } else { 0x800DC7D8 };
            }
            0x800DC7D8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 3503 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DC854 } else { 0x800DC7E0 };
            }
            0x800DC7E0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x800DC860 } else { 0x800DC7E8 };
            }
            0x800DC7E8 => {
                cyc += 2;
                p.r[4] = p.r[16].wrapping_add(0xFFFFF251);
                cur_pc = 0x800DC838;
            }
            0x800DC7F0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 511 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DC808 } else { 0x800DC7F8 };
            }
            0x800DC7F8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < 500 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800DC854 } else { 0x800DC800 };
            }
            0x800DC800 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x800DC860 } else { 0x800DC808 };
            }
            0x800DC808 => {
                cyc += 3;
                p.r[2] = if (p.r[22] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DC85C } else { 0x800DC814 };
            }
            0x800DC814 => {
                cyc += 3;
                p.r[5] = p.r[20];
                p.r[31] = 0x800DC820;
                p.r[6] = p.r[19];
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            0x800DC820 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x800DC860;
            }
            0x800DC828 => {
                cyc += 2;
                p.r[31] = 0x800DC830;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x800D6140; return;
            }
            0x800DC830 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x800DC860;
            }
            0x800DC838 => {
                cyc += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[19] << 16;
                p.r[31] = 0x800DC84C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80128140; return;
            }
            0x800DC84C => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x800DC860;
            }
            0x800DC854 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x800DC860;
            }
            0x800DC85C => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x800DC860;
            }
            0x800DC860 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DC88C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.r[4] = p.r[17].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800DC8A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800FF878; return;
            }
            0x800DC8A8 => {
                cyc += 2;
                p.r[31] = 0x800DC8B0;
                p.cycles = cyc; p.pc = 0x8015532C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dc8b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DC8B0 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000160)) as u32;
                p.r[4] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = p.r[3] == p.r[4];
                cur_pc = if b_taken { 0x800DC9E0 } else { 0x800DC8C8 };
            }
            0x800DC8C8 => {
                cyc += 13;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000160)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800DC900 } else { 0x800DC8FC };
            }
            0x800DC8FC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DC8FC); return;
            }
            0x800DC900 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DC918 } else { 0x800DC90C };
            }
            0x800DC90C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DC918 } else { 0x800DC914 };
            }
            0x800DC914 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DC914); return;
            }
            0x800DC918 => {
                cyc += 16;
                p.r[2] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x000006E6), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000006DC)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000160)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800DC95C } else { 0x800DC958 };
            }
            0x800DC958 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DC958); return;
            }
            0x800DC95C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DC974 } else { 0x800DC968 };
            }
            0x800DC968 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DC974 } else { 0x800DC970 };
            }
            0x800DC970 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DC970); return;
            }
            0x800DC974 => {
                cyc += 16;
                p.r[2] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x000006DC), p.r[2] as u16);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000006F0)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000160)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800DC9B8 } else { 0x800DC9B4 };
            }
            0x800DC9B4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DC9B4); return;
            }
            0x800DC9B8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DC9D0 } else { 0x800DC9C4 };
            }
            0x800DC9C4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DC9D0 } else { 0x800DC9CC };
            }
            0x800DC9CC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DC9CC); return;
            }
            0x800DC9D0 => {
                cyc += 4;
                p.r[2] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x000006F0), p.r[2] as u16);
                p.w16(p.r[17].wrapping_add(0x00000160), p.r[4] as u16);
                cur_pc = 0x800DC9E0;
            }
            0x800DC9E0 => {
                cyc += 6;
                p.w16(p.r[17].wrapping_add(0x00000242), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x000000A5), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCA50 } else { 0x800DC9F8 };
            }
            0x800DC9F8 => {
                cyc += 2;
                p.r[31] = 0x800DCA00;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DCA00 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000166)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000166), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000166)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800DCA50 } else { 0x800DCA24 };
            }
            0x800DCA24 => {
                cyc += 7;
                p.w8(p.r[17].wrapping_add(0x000000A9), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000168)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DCA50 } else { 0x800DCA40 };
            }
            0x800DCA40 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x800DCA4C;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x80124C00; return;
            }
            0x800DCA4C => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000168), 0u32 as u16);
                cur_pc = 0x800DCA50;
            }
            0x800DCA50 => {
                cyc += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000001;
                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800DCA68;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800DD304; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dca68(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DCA68 => {
                cyc += 2;
                p.r[31] = 0x800DCA70;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800DF770; return;
            }
            0x800DCA70 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w32(p.r[17].wrapping_add(0x0000008C), p.r[2]);
                p.r[31] = 0x800DCA90;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x800DCA90 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCA9C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800EF5D0; return;
            }
            0x800DCA9C => {
                cyc += 2;
                p.r[31] = 0x800DCAA4;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x800DCAA4 => {
                cyc += 2;
                p.r[31] = 0x800DCAAC;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x800DCAAC => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCAB8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800EC994; return;
            }
            0x800DCAB8 => {
                cyc += 2;
                p.r[31] = 0x800DCAC0;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x800DCAC0 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCACC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E6B78; return;
            }
            0x800DCACC => {
                cyc += 2;
                p.r[31] = 0x800DCAD4;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800DCAD4 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800DCAFC } else { 0x800DCAE0 };
            }
            0x800DCAE0 => {
                cyc += 2;
                p.r[31] = 0x800DCAE8;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800DCAE8 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DCAFC } else { 0x800DCAF4 };
            }
            0x800DCAF4 => {
                cyc += 2;
                p.r[31] = 0x800DCAFC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F0450; return;
            }
            0x800DCAFC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DCB14 } else { 0x800DCB0C };
            }
            0x800DCB0C => {
                cyc += 2;
                p.r[31] = 0x800DCB14;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F39D0; return;
            }
            0x800DCB14 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCB20;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5134; return;
            }
            0x800DCB20 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000810));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800DCBD4; return; }
                cur_pc = 0x800DCB30;
            }
            0x800DCB30 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000810));
                                p.r[2] = p.r8(p.r[3]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCB88 } else { 0x800DCB48 };
            }
            0x800DCB48 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCB60 } else { 0x800DCB58 };
            }
            0x800DCB58 => {
                cyc += 2;
                p.r[31] = 0x800DCB60;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F4058; return;
            }
            0x800DCB60 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000810));
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800DCBD0; return; }
                cur_pc = 0x800DCB78;
            }
            0x800DCB78 => {
                cyc += 2;
                p.r[31] = 0x800DCB80;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F4CC0; return;
            }
            0x800DCB80 => {
                cyc += 2;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800DCBD4; return;
            }
            0x800DCB88 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = if b_taken { 0x800DCBD4 } else { 0x800DCB98 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dcb98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DCB98 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000710));
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DCBB8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x800DCBB8 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000810));
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000810));
                                p.w8(p.r[2].wrapping_add(0x00000007), 0u32 as u8);
                cur_pc = 0x800DCBD0;
            }
            0x800DCBD0 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800DCBD4;
            }
            0x800DCBD4 => {
                cyc += 2;
                p.r[31] = 0x800DCBDC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F0944; return;
            }
            0x800DCBDC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000009C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DCBF4 } else { 0x800DCBEC };
            }
            0x800DCBEC => {
                cyc += 2;
                p.r[31] = 0x800DCBF4;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E75F4; return;
            }
            0x800DCBF4 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DCC08;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80114B70; return;
            }
            0x800DCC08 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000009D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DCC28 } else { 0x800DCC18 };
            }
            0x800DCC18 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x000006DC);
                p.r[31] = 0x800DCC24;
                p.r[5] = p.r[17].wrapping_add(0x0000009C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800DCC24 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800DCC28;
            }
            0x800DCC28 => {
                cyc += 2;
                p.r[31] = 0x800DCC30;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800DF3EC; return;
            }
            0x800DCC30 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCC3C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800DF594; return;
            }
            0x800DCC3C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BB)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DCC74 } else { 0x800DCC4C };
            }
            0x800DCC4C => {
                cyc += 2;
                p.r[31] = 0x800DCC54;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8011EC0C; return;
            }
            0x800DCC54 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DCCC0 } else { 0x800DCC68 };
            }
            0x800DCC68 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x000000BB), p.r[2] as u8);
                p.r[4] = p.r[17];
                cur_pc = 0x800DCCC4;
            }
            0x800DCC74 => {
                cyc += 2;
                p.r[31] = 0x800DCC7C;
                p.cycles = cyc; p.pc = 0x8011ECC4; return;
            }
            0x800DCC7C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800DCC9C } else { 0x800DCC90 };
            }
            0x800DCC90 => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[4] = p.r[17];
                cur_pc = 0x800DCCC4;
            }
            0x800DCC9C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCCA8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8011EC0C; return;
            }
            0x800DCCA8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800DCCC4 } else { 0x800DCCBC };
            }
            0x800DCCBC => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x000000BB), 0u32 as u8);
                cur_pc = 0x800DCCC0;
            }
            0x800DCCC0 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800DCCC4;
            }
            0x800DCCC4 => {
                cyc += 2;
                p.r[31] = 0x800DCCCC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80114F24; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dcccc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DCCCC => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCCD8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8010388C; return;
            }
            0x800DCCD8 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCCE4;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800DFA20; return;
            }
            0x800DCCE4 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCCF0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800DE4E8; return;
            }
            0x800DCCF0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001E8));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCD14 } else { 0x800DCD00 };
            }
            0x800DCD00 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[4] = p.r[17];
                p.r[31] = 0x800DCD10;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800FD550; return;
            }
            0x800DCD10 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x000001E8), 0u32);
                cur_pc = 0x800DCD14;
            }
            0x800DCD14 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000C1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DCEB4; return; }
                cur_pc = 0x800DCD24;
            }
            0x800DCD24 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DCD3C } else { 0x800DCD38 };
            }
            0x800DCD38 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x000001DE), 0u32 as u16);
                cur_pc = 0x800DCD3C;
            }
            0x800DCD3C => {
                cyc += 2;
                p.r[31] = 0x800DCD44;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DCD44 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000001DE), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 361 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DCF08; return; }
                cur_pc = 0x800DCD70;
            }
            0x800DCD70 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001E0)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x000001E0), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001E0)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001E0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCEA8 } else { 0x800DCDA0 };
            }
            0x800DCDA0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000007C8));
                                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800DCE24 } else { 0x800DCDB0 };
            }
            0x800DCDB0 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007EC)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000007EA)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800DCDE4 } else { 0x800DCDD4 };
            }
            0x800DCDD4 => {
                cyc += 2;
                p.r[31] = 0x800DCDDC;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800DCDDC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCE24 } else { 0x800DCDE4 };
            }
            0x800DCDE4 => {
                cyc += 16;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000007D5)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 23) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                p.r[4] = 0x00000023;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w16(p.r[2].wrapping_add(0x000007D6), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007D6)) as u32;
                p.r[5] = 0x00000000;
                p.r[16] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x000000AF), p.r[2] as u8);
                p.r[31] = 0x800DCE24;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800DCE24 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F4));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCEA8 } else { 0x800DCE34 };
            }
            0x800DCE34 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DCEA8 } else { 0x800DCE50 };
            }
            0x800DCE50 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                p.r[2] = p.r[2].wrapping_add(0x00000005);
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCEA8 } else { 0x800DCE7C };
            }
            0x800DCE7C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                let b_taken = p.r[16] != 0u32;
                p.r[4] = 0x00000023;
                cur_pc = if b_taken { 0x800DCEA8 } else { 0x800DCE98 };
            }
            0x800DCE98 => {
                cyc += 2;
                p.r[31] = 0x800DCEA0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x800DCEA0 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x000000AF), p.r[2] as u8);
                cur_pc = 0x800DCEA8;
            }
            0x800DCEA8 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x000001DE), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800DCF08; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dceb4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DCEB4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DCECC } else { 0x800DCEC8 };
            }
            0x800DCEC8 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x000001DE), 0u32 as u16);
                cur_pc = 0x800DCECC;
            }
            0x800DCECC => {
                cyc += 2;
                p.r[31] = 0x800DCED4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DCED4 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000001DE), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000001DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -3600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DCF08 } else { 0x800DCF00 };
            }
            0x800DCF00 => {
                cyc += 2;
                p.w16(p.r[17].wrapping_add(0x000001DE), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000001E0), 0u32 as u16);
                cur_pc = 0x800DCF08;
            }
            0x800DCF08 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000014D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD044; return; }
                cur_pc = 0x800DCF18;
            }
            0x800DCF18 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000006E6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD044; return; }
                cur_pc = 0x800DCF28;
            }
            0x800DCF28 => {
                cyc += 2;
                p.r[31] = 0x800DCF30;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800DCF30 => {
                cyc += 4;
                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[3] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                cur_pc = if b_taken { 0x800DCFD0 } else { 0x800DCF40 };
            }
            0x800DCF40 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEAE0));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DCF58 => {
                cyc += 3;
                p.r[4] = 0x00001FA8;
                p.r[3] = 0x00000D88;
                cur_pc = 0x800DCFD8;
            }
            0x800DCF64 => {
                cyc += 3;
                p.r[4] = 0xFFFFF6F0;
                p.r[3] = 0xFFFFFC28;
                cur_pc = 0x800DCFD8;
            }
            0x800DCF70 => {
                cyc += 3;
                p.r[4] = 0xFFFFF530;
                p.r[3] = 0xFFFFF440;
                cur_pc = 0x800DCFD8;
            }
            0x800DCF7C => {
                cyc += 3;
                p.r[4] = 0x000000A8;
                p.r[3] = 0x00002DF0;
                cur_pc = 0x800DCFD8;
            }
            0x800DCF88 => {
                cyc += 3;
                p.r[4] = 0x000000C0;
                p.r[3] = 0x00000320;
                cur_pc = 0x800DCFD8;
            }
            0x800DCF94 => {
                cyc += 3;
                p.r[4] = 0x000039E8;
                p.r[3] = 0xFFFFF570;
                cur_pc = 0x800DCFD8;
            }
            0x800DCFA0 => {
                cyc += 3;
                p.r[4] = 0xFFFFFB70;
                p.r[3] = 0xFFFFE7C8;
                cur_pc = 0x800DCFD8;
            }
            0x800DCFAC => {
                cyc += 3;
                p.r[4] = 0xFFFFF560;
                p.r[3] = 0x00000A60;
                cur_pc = 0x800DCFD8;
            }
            0x800DCFB8 => {
                cyc += 3;
                p.r[4] = 0x00000320;
                p.r[3] = 0xFFFFF590;
                cur_pc = 0x800DCFD8;
            }
            0x800DCFC4 => {
                cyc += 3;
                p.r[4] = 0x00005860;
                p.r[3] = 0x00002D40;
                cur_pc = 0x800DCFD8;
            }
            0x800DCFD0 => {
                cyc += 2;
                p.r[4] = 0x00002A30;
                p.r[3] = 0x000007D0;
                cur_pc = 0x800DCFD8;
            }
            0x800DCFD8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                p.r[5] = p.r[4].wrapping_add(0x00000040);
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[3].wrapping_add(0x00000040);
                if b_taken { p.cycles = cyc; p.pc = 0x800DD044; return; }
                cur_pc = 0x800DCFEC;
            }
            0x800DCFEC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD044; return; }
                cur_pc = 0x800DD000;
            }
            0x800DD000 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DD044 } else { 0x800DD014 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd014(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DD014 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD044 } else { 0x800DD028 };
            }
            0x800DD028 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000014D), p.r[2] as u8);
                cur_pc = 0x800DD044;
            }
            0x800DD044 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000155)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD0C4 } else { 0x800DD054 };
            }
            0x800DD054 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000156)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD0C4 } else { 0x800DD064 };
            }
            0x800DD064 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17]) as u32;
                p.r[4] = 0x00000002;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD078;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A6A8; return;
            }
            0x800DD078 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DD094 } else { 0x800DD084 };
            }
            0x800DD084 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000155), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000157), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800DD2EC; return;
            }
            0x800DD094 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17]) as u32;
                p.r[4] = 0x00000004;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD0A8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A6A8; return;
            }
            0x800DD0A8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD2EC; return; }
                cur_pc = 0x800DD0B4;
            }
            0x800DD0B4 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000156), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000157), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800DD2EC; return;
            }
            0x800DD0C4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000157)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD10C } else { 0x800DD0D4 };
            }
            0x800DD0D4 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17]) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800DD0E8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A750; return;
            }
            0x800DD0E8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DD100 } else { 0x800DD0F4 };
            }
            0x800DD0F4 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x0000015C), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800DD2EC; return;
            }
            0x800DD100 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000157), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800DD2EC; return;
            }
            0x800DD10C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000155)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD254; return; }
                cur_pc = 0x800DD11C;
            }
            0x800DD11C => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17]) as u32;
                p.r[4] = 0x00000003;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD130;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A6A8; return;
            }
            0x800DD130 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD1AC; return; }
                cur_pc = 0x800DD13C;
            }
            0x800DD13C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000188)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000019;
                cur_pc = if b_taken { 0x800DD16C } else { 0x800DD14C };
            }
            0x800DD14C => {
                cyc += 5;
                p.w16(p.r[17].wrapping_add(0x00000188), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000001C6), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[31] = 0x800DD160;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800DD160 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x0000014C);
                p.r[5] = p.r[2];
                cur_pc = 0x800DD19C;
            }
            0x800DD16C => {
                cyc += 12;
                p.r[2] = 0x00000001;
                p.w16(p.r[17].wrapping_add(0x00000188), p.r[2] as u16);
                p.r[2] = 0x00000064;
                p.w16(p.r[17].wrapping_add(0x000001C6), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000019E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                p.w16(p.r[17].wrapping_add(0x0000019E), p.r[2] as u16);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000019E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x0000014C);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                cur_pc = 0x800DD19C;
            }
            0x800DD19C => {
                cyc += 2;
                p.r[31] = 0x800DD1A4;
                p.cycles = cyc; p.pc = 0x800FE478; return;
            }
            0x800DD1A4 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800DD2B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd1ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DD1AC => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17]) as u32;
                p.r[4] = 0x00000008;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD1C0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A6A8; return;
            }
            0x800DD1C0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD200 } else { 0x800DD1CC };
            }
            0x800DD1CC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000186)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x0000000A;
                cur_pc = if b_taken { 0x800DD2B0 } else { 0x800DD1E8 };
            }
            0x800DD1E8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                p.r[2] = p.r[2].wrapping_add(0x00000032);
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = 0x0000000A;
                cur_pc = 0x800DD2B0;
            }
            0x800DD200 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17]) as u32;
                p.r[4] = 0x00000009;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD214;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A6A8; return;
            }
            0x800DD214 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD2B4 } else { 0x800DD220 };
            }
            0x800DD220 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 750 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000000A;
                cur_pc = if b_taken { 0x800DD2B0 } else { 0x800DD23C };
            }
            0x800DD23C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x000000FA);
                p.w16(p.r[17].wrapping_add(0x000007FA), p.r[2] as u16);
                p.r[2] = 0x0000000A;
                cur_pc = 0x800DD2B0;
            }
            0x800DD254 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000156)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD2B4 } else { 0x800DD264 };
            }
            0x800DD264 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[17]) as u32;
                p.r[4] = 0x00000005;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DD278;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8014A6A8; return;
            }
            0x800DD278 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD2B4 } else { 0x800DD284 };
            }
            0x800DD284 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000007C8));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DD2A4 } else { 0x800DD294 };
            }
            0x800DD294 => {
                cyc += 4;
                p.w32(p.r[17].wrapping_add(0x000007C8), 0u32);
                p.w32(p.r[17].wrapping_add(0x000001F4), p.r[2]);
                p.r[2] = 0x0000000A;
                cur_pc = 0x800DD2B0;
            }
            0x800DD2A4 => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x000007C8), p.r[2]);
                p.w32(p.r[17].wrapping_add(0x000001F4), 0u32);
                p.r[2] = 0x0000000A;
                cur_pc = 0x800DD2B0;
            }
            0x800DD2B0 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x0000015C), p.r[2] as u16);
                cur_pc = 0x800DD2B4;
            }
            0x800DD2B4 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000015C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000015C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000015C)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000015C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 11 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD2EC } else { 0x800DD2E4 };
            }
            0x800DD2E4 => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x00000155), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000156), 0u32 as u8);
                cur_pc = 0x800DD2EC;
            }
            0x800DD2EC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800DD304 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[5] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                cur_pc = if b_taken { 0x800DD358 } else { 0x800DD340 };
            }
            0x800DD340 => {
                cyc += 6;
                p.r[20] = p.r[21].wrapping_add(0x000000D0);
                p.r[17] = p.r[21].wrapping_add(0x0000009C);
                p.r[19] = p.r[21].wrapping_add(0x0000014C);
                p.r[18] = p.r[21].wrapping_add(0x000006DC);
                p.r[30] = p.r[21].wrapping_add(0x000007C8);
                cur_pc = 0x800DD36C;
            }
            0x800DD358 => {
                cyc += 5;
                p.r[20] = p.r[21].wrapping_add(0x00000044);
                p.r[17] = p.r[21].wrapping_add(0x0000006C);
                p.r[19] = p.r[21].wrapping_add(0x000004FC);
                p.r[18] = p.r[21].wrapping_add(0x0000071C);
                p.r[30] = p.r[21].wrapping_add(0x00000808);
                cur_pc = 0x800DD36C;
            }
            0x800DD36C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DD388 } else { 0x800DD384 };
            }
            0x800DD384 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DD388;
            }
            0x800DD388 => {
                cyc += 3;
                p.r[3] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = if b_taken { 0x800DD3A0 } else { 0x800DD394 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd394(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DD394 => {
                cyc += 3;
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000020));
                cur_pc = 0x800DD3A4;
            }
            0x800DD3A0 => {
                cyc += 1;
                p.r[22] = p.r32(p.r[19].wrapping_add(0x000000B8));
                cur_pc = 0x800DD3A4;
            }
            0x800DD3A4 => {
                cyc += 7;
                p.r[8] = p.r32(p.r[19].wrapping_add(0x000000B4));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[8]);
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD3D0 } else { 0x800DD3C0 };
            }
            0x800DD3C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD480 } else { 0x800DD3D0 };
            }
            0x800DD3D0 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000064)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000006E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                p.r[16] = p.lo;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x800DD410 } else { 0x800DD3FC };
            }
            0x800DD3FC => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x800DD408 } else { 0x800DD404 };
            }
            0x800DD404 => {
                cyc += 1;
                p.r[2] = p.r[16].wrapping_add(0x00000003);
                cur_pc = 0x800DD408;
            }
            0x800DD408 => {
                cyc += 2;
                p.r[16] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = 0x800DD4A0;
            }
            0x800DD410 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD4A0 } else { 0x800DD420 };
            }
            0x800DD420 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD4A0 } else { 0x800DD430 };
            }
            0x800DD430 => {
                cyc += 10;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[8] << 1;
                p.op_mult(p.r[16], p.r[2]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[22]);
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x800DD45C } else { 0x800DD458 };
            }
            0x800DD458 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DD458); return;
            }
            0x800DD45C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[22] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DD474 } else { 0x800DD468 };
            }
            0x800DD468 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800DD474 } else { 0x800DD470 };
            }
            0x800DD470 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DD470); return;
            }
            0x800DD474 => {
                cyc += 3;
                p.r[2] = p.lo;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                cur_pc = 0x800DD4A0;
            }
            0x800DD480 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000064)) as u32;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                p.r[2] = p.r[2] << 16;
                let b_taken = p.r[3] == 0u32;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800DD4A0 } else { 0x800DD494 };
            }
            0x800DD494 => {
                cyc += 3;
                p.r[2] = p.r[2] >> 31;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x800DD4A0;
            }
            0x800DD4A0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD4B8 } else { 0x800DD4B0 };
            }
            0x800DD4B0 => {
                cyc += 2;
                p.w8(p.r[20].wrapping_add(0x0000000F), 0u32 as u8);
                p.w8(p.r[20].wrapping_add(0x00000010), 0u32 as u8);
                cur_pc = 0x800DD4B8;
            }
            0x800DD4B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD4D8 } else { 0x800DD4C8 };
            }
            0x800DD4C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD734; return; }
                cur_pc = 0x800DD4D8;
            }
            0x800DD4D8 => {
                cyc += 2;
                p.r[31] = 0x800DD4E0;
                p.r[23] = 0x51EB0000;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DD4E0 => {
                cyc += 18;
                p.r[23] = p.r[23] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[23]);
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DD53C } else { 0x800DD528 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd528(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DD528 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800DD5DC;
            }
            0x800DD53C => {
                cyc += 2;
                p.r[31] = 0x800DD544;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DD544 => {
                cyc += 27;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 4;
                p.op_mult(p.r[4], p.r[23]);
                p.r[5] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[8], p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD5B4 } else { 0x800DD5B0 };
            }
            0x800DD5B0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DD5B0); return;
            }
            0x800DD5B4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DD5CC } else { 0x800DD5C0 };
            }
            0x800DD5C0 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800DD5CC } else { 0x800DD5C8 };
            }
            0x800DD5C8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DD5C8); return;
            }
            0x800DD5CC => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                cur_pc = 0x800DD5DC;
            }
            0x800DD5DC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD638 } else { 0x800DD5EC };
            }
            0x800DD5EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD610 } else { 0x800DD5FC };
            }
            0x800DD5FC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18]) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DD634 } else { 0x800DD610 };
            }
            0x800DD610 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD638 } else { 0x800DD620 };
            }
            0x800DD620 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18]) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800DD638 } else { 0x800DD634 };
            }
            0x800DD634 => {
                cyc += 1;
                p.r[5] = p.r[5] << 1;
                cur_pc = 0x800DD638;
            }
            0x800DD638 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000BC));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD6B8 } else { 0x800DD650 };
            }
            0x800DD650 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD670 } else { 0x800DD660 };
            }
            0x800DD660 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD6B8 } else { 0x800DD670 };
            }
            0x800DD670 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000006E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = p.r8(p.r[20].wrapping_add(0x00000002)) as u32;
                p.r[5] = p.lo;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DD6B8 } else { 0x800DD694 };
            }
            0x800DD694 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD6B8 } else { 0x800DD6A4 };
            }
            0x800DD6A4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000060)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                cur_pc = 0x800DD6B8;
            }
            0x800DD6B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD700 } else { 0x800DD6C8 };
            }
            0x800DD6C8 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[18]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[18], p.r[2] as u16);
                p.r[2] = p.r16(p.r[18]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD814; return; }
                cur_pc = 0x800DD6F4;
            }
            0x800DD6F4 => {
                cyc += 3;
                p.w16(p.r[18], p.r[16] as u16);
                p.cycles = cyc; p.pc = 0x800DD814; return;
            }
            0x800DD700 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[18]) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[18], p.r[2] as u16);
                p.r[2] = p.r16(p.r[18]) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DD814 } else { 0x800DD72C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd72c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DD72C => {
                cyc += 2;
                cur_pc = 0x800DD80C;
            }
            0x800DD734 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD814 } else { 0x800DD744 };
            }
            0x800DD744 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18]) as u32;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000062)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DD760 } else { 0x800DD75C };
            }
            0x800DD75C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800DD760;
            }
            0x800DD760 => {
                cyc += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD780 } else { 0x800DD774 };
            }
            0x800DD774 => {
                cyc += 3;
                p.w16(p.r[18], 0u32 as u16);
                cur_pc = 0x800DD814;
            }
            0x800DD780 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD7C4 } else { 0x800DD790 };
            }
            0x800DD790 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800DD7AC } else { 0x800DD7A8 };
            }
            0x800DD7A8 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000F);
                cur_pc = 0x800DD7AC;
            }
            0x800DD7AC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18]) as u32;
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[18], p.r[2] as u16);
                cur_pc = 0x800DD814;
            }
            0x800DD7C4 => {
                cyc += 2;
                p.r[31] = 0x800DD7CC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DD7CC => {
                cyc += 8;
                p.r[3] = p.r16(p.r[18]) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD7F0 } else { 0x800DD7EC };
            }
            0x800DD7EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DD7EC); return;
            }
            0x800DD7F0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DD808 } else { 0x800DD7FC };
            }
            0x800DD7FC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800DD808 } else { 0x800DD804 };
            }
            0x800DD804 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DD804); return;
            }
            0x800DD808 => {
                cyc += 1;
                p.r[3] = p.lo;
                cur_pc = 0x800DD80C;
            }
            0x800DD80C => {
                cyc += 2;
                                p.w16(p.r[18], p.r[3] as u16);
                cur_pc = 0x800DD814;
            }
            0x800DD814 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD914; return; }
                cur_pc = 0x800DD82C;
            }
            0x800DD82C => {
                cyc += 3;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[8] as i32) >= 0;
                cur_pc = if b_taken { 0x800DD83C } else { 0x800DD838 };
            }
            0x800DD838 => {
                cyc += 1;
                p.r[3] = p.r[8].wrapping_add(0x0000001F);
                cur_pc = 0x800DD83C;
            }
            0x800DD83C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004C)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD8D4; return; }
                cur_pc = 0x800DD858;
            }
            0x800DD858 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800DD874; return; }
                cur_pc = 0x800DD870;
            }
            0x800DD870 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                p.cycles = cyc; p.pc = 0x800DD874; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dd874(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DD874 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[18]) as u32;
                p.r[3] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004C)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD8A8 } else { 0x800DD8A4 };
            }
            0x800DD8A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DD8A4); return;
            }
            0x800DD8A8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DD8C0 } else { 0x800DD8B4 };
            }
            0x800DD8B4 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800DD8C0 } else { 0x800DD8BC };
            }
            0x800DD8BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DD8BC); return;
            }
            0x800DD8C0 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                cur_pc = 0x800DD960;
            }
            0x800DD8D4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[18]) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800DD960 } else { 0x800DD8F4 };
            }
            0x800DD8F4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                cur_pc = 0x800DD960;
            }
            0x800DD914 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD95C } else { 0x800DD924 };
            }
            0x800DD924 => {
                cyc += 11;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r16(p.r[18]) as u32;
                p.r[6] = 0x0000005F;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x800DD950;
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800DD950 => {
                cyc += 3;
                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                cur_pc = 0x800DD960;
            }
            0x800DD95C => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000014), 0u32 as u16);
                cur_pc = 0x800DD960;
            }
            0x800DD960 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800DD978 } else { 0x800DD970 };
            }
            0x800DD970 => {
                cyc += 2;
                p.w8(p.r[20].wrapping_add(0x00000013), p.r[2] as u8);
                p.w8(p.r[20].wrapping_add(0x00000012), 0u32 as u8);
                cur_pc = 0x800DD978;
            }
            0x800DD978 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDAAC; return; }
                cur_pc = 0x800DD988;
            }
            0x800DD988 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDA04 } else { 0x800DD998 };
            }
            0x800DD998 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DD9DC } else { 0x800DD9A8 };
            }
            0x800DD9A8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DD9DC } else { 0x800DD9C4 };
            }
            0x800DD9C4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFCE);
                p.w16(p.r[30].wrapping_add(0x00000032), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800DDA5C; return;
            }
            0x800DD9DC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000003F;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDA60; return; }
                cur_pc = 0x800DD9EC;
            }
            0x800DD9EC => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800DD9FC;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800DD9FC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800DDA60; return;
            }
            0x800DDA04 => {
                cyc += 2;
                p.r[31] = 0x800DDA0C;
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x800DDA0C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800DDA1C } else { 0x800DDA14 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800dda14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DDA14 => {
                cyc += 2;
                p.r[16] = 0x00000078;
                cur_pc = 0x800DDA28;
            }
            0x800DDA1C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x0000001E;
                cur_pc = if b_taken { 0x800DDA28 } else { 0x800DDA24 };
            }
            0x800DDA24 => {
                cyc += 1;
                p.r[16] = 0x0000003C;
                cur_pc = 0x800DDA28;
            }
            0x800DDA28 => {
                cyc += 2;
                p.r[31] = 0x800DDA30;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800DDA30 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDA40 } else { 0x800DDA3C };
            }
            0x800DDA3C => {
                cyc += 1;
                p.r[16] = p.r[16] << 1;
                cur_pc = 0x800DDA40;
            }
            0x800DDA40 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDA60 } else { 0x800DDA5C };
            }
            0x800DDA5C => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000001A), 0u32 as u8);
                cur_pc = 0x800DDA60;
            }
            0x800DDA60 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DDAAC } else { 0x800DDA70 };
            }
            0x800DDA70 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[30].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDA84 } else { 0x800DDA80 };
            }
            0x800DDA80 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800DDA84;
            }
            0x800DDA84 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800DDAAC } else { 0x800DDA94 };
            }
            0x800DDA94 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DDAA0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111AB0; return;
            }
            0x800DDAA0 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800DDAAC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x800DDAAC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDAE4 } else { 0x800DDABC };
            }
            0x800DDABC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDAE4 } else { 0x800DDACC };
            }
            0x800DDACC => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[2] = p.r32(p.r[30].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDAE4 } else { 0x800DDAE0 };
            }
            0x800DDAE0 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800DDAE4;
            }
            0x800DDAE4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000007F;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDE64; return; }
                cur_pc = 0x800DDAF4;
            }
            0x800DDAF4 => {
                cyc += 6;
                p.w8(p.r[20].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r16(p.r[30].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDD90; return; }
                cur_pc = 0x800DDB0C;
            }
            0x800DDB0C => {
                cyc += 9;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[2] << 2;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[31] = 0x800DDB30;
                p.r[22] = p.r[8].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DDB30 => {
                cyc += 3;
                p.r[3] = p.r[22];
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800DDB40 } else { 0x800DDB3C };
            }
            0x800DDB3C => {
                cyc += 1;
                p.r[3] = p.r[22].wrapping_add(0x0000001F);
                cur_pc = 0x800DDB40;
            }
            0x800DDB40 => {
                cyc += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800DDB80 } else { 0x800DDB7C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ddb7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DDB7C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DDB7C); return;
            }
            0x800DDB80 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DDB98 } else { 0x800DDB8C };
            }
            0x800DDB8C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800DDB98 } else { 0x800DDB94 };
            }
            0x800DDB94 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DDB94); return;
            }
            0x800DDB98 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.r[3] = if (p.r[3] as i32) < 140 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DDBF8 } else { 0x800DDBAC };
            }
            0x800DDBAC => {
                cyc += 2;
                p.r[31] = 0x800DDBB4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DDBB4 => {
                cyc += 17;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[22] = p.r[3] << 5;
                cur_pc = 0x800DDBF8;
            }
            0x800DDBF8 => {
                cyc += 2;
                p.r[31] = 0x800DDC00;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DDC00 => {
                cyc += 3;
                p.r[3] = p.r[22];
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800DDC10 } else { 0x800DDC0C };
            }
            0x800DDC0C => {
                cyc += 1;
                p.r[3] = p.r[22].wrapping_add(0x0000001F);
                cur_pc = 0x800DDC10;
            }
            0x800DDC10 => {
                cyc += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DDC50 } else { 0x800DDC4C };
            }
            0x800DDC4C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DDC4C); return;
            }
            0x800DDC50 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800DDC68 } else { 0x800DDC5C };
            }
            0x800DDC5C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800DDC68 } else { 0x800DDC64 };
            }
            0x800DDC64 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800DDC64); return;
            }
            0x800DDC68 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.r[3] = if (p.r[3] as i32) < 181 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800DDCC8 } else { 0x800DDC7C };
            }
            0x800DDC7C => {
                cyc += 2;
                p.r[31] = 0x800DDC84;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800DDC84 => {
                cyc += 17;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[22] = p.r[3] << 5;
                cur_pc = 0x800DDCC8;
            }
            0x800DDCC8 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000B4));
                p.r[3] = p.r16(p.r[30].wrapping_add(0x00000032)) as u32;
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w16(p.r[30].wrapping_add(0x00000032), p.r[3] as u16);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDF0C; return; }
                cur_pc = 0x800DDCF0;
            }
            0x800DDCF0 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[21]) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000063;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x800DDD10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800D3244; return;
            }
            0x800DDD10 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DDD34 } else { 0x800DDD20 };
            }
            0x800DDD20 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDD58; return; }
                cur_pc = 0x800DDD34;
            }
            0x800DDD34 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDF0C; return; }
                cur_pc = 0x800DDD44;
            }
            0x800DDD44 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800DDF0C } else { 0x800DDD58 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ddd58(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DDD58 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDF0C; return; }
                cur_pc = 0x800DDD68;
            }
            0x800DDD68 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDF0C; return; }
                cur_pc = 0x800DDD78;
            }
            0x800DDD78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDF0C; return; }
                cur_pc = 0x800DDD88;
            }
            0x800DDD88 => {
                cyc += 2;
                p.r[5] = 0x00000000;
                cur_pc = 0x800DDE50;
            }
            0x800DDD90 => {
                cyc += 11;
                p.r[22] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[8] = p.r32(p.r[19].wrapping_add(0x000000B4));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[8]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DDDC0 } else { 0x800DDDBC };
            }
            0x800DDDBC => {
                cyc += 1;
                p.w8(p.r[20].wrapping_add(0x00000012), 0u32 as u8);
                cur_pc = 0x800DDDC0;
            }
            0x800DDDC0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDF0C; return; }
                cur_pc = 0x800DDDD0;
            }
            0x800DDDD0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[21]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DDE08 } else { 0x800DDDE0 };
            }
            0x800DDDE0 => {
                cyc += 2;
                p.r[31] = 0x800DDDE8;
                p.cycles = cyc; p.pc = 0x800D3884; return;
            }
            0x800DDDE8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDE08 } else { 0x800DDDF4 };
            }
            0x800DDDF4 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[21]) as u32;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DDE08;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D328C; return;
            }
            0x800DDE08 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[21]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0x0000003F;
                cur_pc = if b_taken { 0x800DDE4C } else { 0x800DDE20 };
            }
            0x800DDE20 => {
                cyc += 2;
                p.r[31] = 0x800DDE28;
                p.cycles = cyc; p.pc = 0x800D3890; return;
            }
            0x800DDE28 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000003F;
                cur_pc = if b_taken { 0x800DDE4C } else { 0x800DDE34 };
            }
            0x800DDE34 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[21]) as u32;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DDE48;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D328C; return;
            }
            0x800DDE48 => {
                cyc += 1;
                p.r[4] = 0x0000003F;
                cur_pc = 0x800DDE4C;
            }
            0x800DDE4C => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x800DDE50;
            }
            0x800DDE50 => {
                cyc += 3;
                p.r[6] = 0x00000000;
                p.r[31] = 0x800DDE5C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800DDE5C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800DDF0C; return;
            }
            0x800DDE64 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800DDE84 } else { 0x800DDE80 };
            }
            0x800DDE80 => {
                cyc += 1;
                p.w8(p.r[20].wrapping_add(0x00000012), 0u32 as u8);
                cur_pc = 0x800DDE84;
            }
            0x800DDE84 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDF0C; return; }
                cur_pc = 0x800DDE94;
            }
            0x800DDE94 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[21]) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DDECC; return; }
                cur_pc = 0x800DDEA4;
            }
            0x800DDEA4 => {
                cyc += 2;
                p.r[31] = 0x800DDEAC;
                p.cycles = cyc; p.pc = 0x800D3884; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ddeac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800DDEAC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDECC } else { 0x800DDEB8 };
            }
            0x800DDEB8 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[21]) as u32;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DDECC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D328C; return;
            }
            0x800DDECC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[21]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800DDF0C } else { 0x800DDEE4 };
            }
            0x800DDEE4 => {
                cyc += 2;
                p.r[31] = 0x800DDEEC;
                p.cycles = cyc; p.pc = 0x800D3890; return;
            }
            0x800DDEEC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDF0C } else { 0x800DDEF8 };
            }
            0x800DDEF8 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[21]) as u32;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800DDF0C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D328C; return;
            }
            0x800DDF0C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000013)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE010; return; }
                cur_pc = 0x800DDF1C;
            }
            0x800DDF1C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800DDFDC } else { 0x800DDF2C };
            }
            0x800DDF2C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800DDFDC } else { 0x800DDF3C };
            }
            0x800DDF3C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DDF98 } else { 0x800DDF50 };
            }
            0x800DDF50 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000CC));
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000011)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] >> 31;
                cur_pc = if b_taken { 0x800DDF6C } else { 0x800DDF64 };
            }
            0x800DDF64 => {
                cyc += 2;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x800DDF6C;
            }
            0x800DDF6C => {
                cyc += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800DDFD8 } else { 0x800DDF90 };
            }
            0x800DDF90 => {
                cyc += 2;
                cur_pc = 0x800DDFDC;
            }
            0x800DDF98 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x000000CC));
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] >> 31;
                cur_pc = if b_taken { 0x800DDFB4 } else { 0x800DDFAC };
            }
            0x800DDFAC => {
                cyc += 2;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x800DDFB4;
            }
            0x800DDFB4 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800DDFDC } else { 0x800DDFD8 };
            }
            0x800DDFD8 => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x0000000A), 0u32 as u16);
                cur_pc = 0x800DDFDC;
            }
            0x800DDFDC => {
                cyc += 7;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800DE004; return; }
                cur_pc = 0x800DDFF8;
            }
            0x800DDFF8 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000007), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800DE1B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

