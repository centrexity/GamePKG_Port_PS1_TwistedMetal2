// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8010EFC4 {
        if v_pc < 0x8010E6E4 {
            if v_pc >= 0x8010E008 && v_pc <= 0x8010E22C { f_8010e008(p); return; }
            if v_pc >= 0x8010E238 && v_pc <= 0x8010E360 { f_8010e238(p); return; }
            if v_pc >= 0x8010E364 && v_pc <= 0x8010E5A0 { f_8010e364(p); return; }
            if v_pc >= 0x8010E5A8 && v_pc <= 0x8010E6E0 { f_8010e5a8(p); return; }
        } else {
            if v_pc >= 0x8010E6E4 && v_pc <= 0x8010E93C { f_8010e6e4(p); return; }
            if v_pc >= 0x8010E95C && v_pc <= 0x8010EA94 { f_8010e95c(p); return; }
            if v_pc >= 0x8010EAA4 && v_pc <= 0x8010EC04 { f_8010eaa4(p); return; }
            if v_pc >= 0x8010EC0C && v_pc <= 0x8010ED5C { f_8010ec0c(p); return; }
            if v_pc >= 0x8010ED90 && v_pc <= 0x8010EF90 { f_8010ed90(p); return; }
        }
    } else {
        if v_pc < 0x8010F5CC {
            if v_pc >= 0x8010EFC4 && v_pc <= 0x8010F17C { f_8010efc4(p); return; }
            if v_pc >= 0x8010F180 && v_pc <= 0x8010F2C4 { f_8010f180(p); return; }
            if v_pc >= 0x8010F2D4 && v_pc <= 0x8010F3EC { f_8010f2d4(p); return; }
            if v_pc >= 0x8010F3FC && v_pc <= 0x8010F5C4 { f_8010f3fc(p); return; }
        } else {
            if v_pc >= 0x8010F5CC && v_pc <= 0x8010F7E4 { f_8010f5cc(p); return; }
            if v_pc >= 0x8010F7E8 && v_pc <= 0x8010F97C { f_8010f7e8(p); return; }
            if v_pc >= 0x8010F98C && v_pc <= 0x8010FC74 { f_8010f98c(p); return; }
            if v_pc >= 0x8010FC98 && v_pc <= 0x8010FF54 { f_8010fc98(p); return; }
            if v_pc >= 0x8010FF88 && v_pc <= 0x8010FFFC { f_8010ff88(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8010e008(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010E008 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x000007CC), 0u32 as u8);
                cur_pc = 0x8010E00C;
            }
            0x8010E00C => {
                cyc += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010DE80; return; }
                cur_pc = 0x8010E01C;
            }
            0x8010E01C => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010E040 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF80);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                p.r[31] = 0x8010E070;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x8010E070 => {
                cyc += 2;
                p.r[31] = 0x8010E078;
                p.r[23] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x8010E078 => {
                cyc += 6;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184DC0;
                p.r[3] = (p.ram[0x61370] as i16 as i32) as u32;
                p.r[30] = p.r[2];
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8010EE24; return; }
                cur_pc = 0x8010E090;
            }
            0x8010E090 => {
                cyc += 9;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x61374];
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[6] = 0x0000000C;
                p.w16(p.r[16], p.r[2] as u16);
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x8010E0B4;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8010E0B4 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x61374];
                p.r[6] = 0x0000000C;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[31] = 0x8010E0D0;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8010E0D0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[4] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[6] = 0x0000005A;
                p.r[31] = 0x8010E0EC;
                p.r[5] = p.r[5].wrapping_add(0x00000078);
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8010E0EC => {
                cyc += 9;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                p.r[5] = 0x0000031C;
                p.r[6] = 0x0000005F;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010E110;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x8010E110 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[4] = 0x80180000;
                p.r[4] = (p.ram[0x61371] as i16 as i32) as u32;
                p.r[5] = 0x000002AA;
                p.r[31] = 0x8010E130;
                p.r[6] = 0x0000005A;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x8010E130 => {
                cyc += 10;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[1] = 0x80180000;
                p.w16_ram(0x61371, 0, p.r[2] as u16);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[6].wrapping_add(0x000000A0);
                p.r[5] = p.r[6].wrapping_add(0x00000080);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[6].wrapping_add(0x000000A4), p.r[3] as u16);
                p.r[31] = 0x8010E158;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8010E158 => {
                cyc += 2;
                p.r[31] = 0x8010E160;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010E160 => {
                cyc += 12;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[4] = ((p.r[9] as i32) >> 2) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                let b_taken = p.r[2] != p.r[3];
                p.r[6] = 0x00000333;
                cur_pc = if b_taken { 0x8010E1C4 } else { 0x8010E190 };
            }
            0x8010E190 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61374];
                p.r[5] = 0x00000333;
                p.r[7] = 0x00000333;
                p.r[31] = 0x8010E1A8;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x8010E1A8 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000540), p.r[4]);
                p.r[31] = 0x8010E1B8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801124BC; return;
            }
            0x8010E1B8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000540));
                p.r[31] = 0x8010E1C4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111314; return;
            }
            0x8010E1C4 => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E584; return; }
                cur_pc = 0x8010E1CC;
            }
            0x8010E1CC => {
                cyc += 5;
                p.r[22] = p.r[16].wrapping_add(0x00000010);
                p.r[19] = 0x80180000;
                p.r[19] = 0x80183F38;
                p.r[21] = 0x80183F3C;
                p.r[20] = 0x00000001;
                cur_pc = 0x8010E1E0;
            }
            0x8010E1E0 => {
                cyc += 2;
                p.r[31] = 0x8010E1E8;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010E1E8 => {
                cyc += 3;
                p.r[16] = p.r[2];
                p.r[31] = 0x8010E1F4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010E1F4 => {
                cyc += 13;
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x61374];
                p.r[17] = p.r[2];
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000704));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E22C } else { 0x8010E228 };
            }
            0x8010E228 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010E22C;
            }
            0x8010E22C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x8010E23C } else { 0x8010E238 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e238(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010E238 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E23C;
            }
            0x8010E23C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E24C } else { 0x8010E248 };
            }
            0x8010E248 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010E24C;
            }
            0x8010E24C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E288 } else { 0x8010E258 };
            }
            0x8010E258 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E274 } else { 0x8010E270 };
            }
            0x8010E270 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E274;
            }
            0x8010E274 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E33C } else { 0x8010E280 };
            }
            0x8010E280 => {
                cyc += 2;
                cur_pc = 0x8010E2B0;
            }
            0x8010E288 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E2A4 } else { 0x8010E2A0 };
            }
            0x8010E2A0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E2A4;
            }
            0x8010E2A4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E33C } else { 0x8010E2B0 };
            }
            0x8010E2B0 => {
                cyc += 10;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x61374];
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E2DC } else { 0x8010E2D8 };
            }
            0x8010E2D8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E2DC;
            }
            0x8010E2DC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E2EC } else { 0x8010E2E8 };
            }
            0x8010E2E8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010E2EC;
            }
            0x8010E2EC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E308 } else { 0x8010E2F8 };
            }
            0x8010E2F8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010E318;
            }
            0x8010E308 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000700));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010E318;
            }
            0x8010E318 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E324 } else { 0x8010E320 };
            }
            0x8010E320 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E324;
            }
            0x8010E324 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E570; return; }
                cur_pc = 0x8010E334;
            }
            0x8010E334 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010E374; return;
            }
            0x8010E33C => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000006FC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E364; return; }
                cur_pc = 0x8010E360;
            }
            0x8010E360 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8010E364; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e364(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010E364 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E570 } else { 0x8010E374 };
            }
            0x8010E374 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[22]);
                                let b_taken = p.r[2] == p.r[16];
                cur_pc = if b_taken { 0x8010E570 } else { 0x8010E384 };
            }
            0x8010E384 => {
                cyc += 21;
                p.w8(p.r[17].wrapping_add(0x000000B2), p.r[20] as u8);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000006FC));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19], p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000704));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000001;
                cur_pc = if b_taken { 0x8010E424 } else { 0x8010E3D8 };
            }
            0x8010E3D8 => {
                cyc += 8;
                p.r[4] = p.r[17];
                p.r[6] = 0x00000003;
                p.r[7] = 0x00000001;
                p.r[2] = 0x0000003C;
                p.w8(p.r[17].wrapping_add(0x000000A9), p.r[20] as u8);
                p.w16(p.r[17].wrapping_add(0x00000166), p.r[2] as u16);
                p.r[31] = 0x8010E3F8;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8010E3F8 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8010E424;
                p.r[7] = 0x00000004;
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            0x8010E424 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[31] = 0x8010E430;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800F3FB4; return;
            }
            0x8010E430 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[22]);
                p.r[5] = 0x00000333;
                p.r[6] = 0x00000333;
                p.r[7] = 0x00000333;
                p.r[31] = 0x8010E448;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x8010E448 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000540), p.r[2]);
                p.r[31] = 0x8010E454;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010E454 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E46C } else { 0x8010E460 };
            }
            0x8010E460 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000540));
                p.r[31] = 0x8010E46C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112310; return;
            }
            0x8010E46C => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80180B44;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80183F44;
                p.r[31] = 0x8010E484;
                p.r[5] = 0x80183F44;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8010E484 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[19];
                p.r[31] = 0x8010E494;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010E494 => {
                cyc += 39;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000006FC), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000700), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000704), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000708));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x00000708), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000070C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x0000070C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000710));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x00000710), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000166)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[20];
                cur_pc = if b_taken { 0x8010E574 } else { 0x8010E530 };
            }
            0x8010E530 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[21]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010E544 } else { 0x8010E540 };
            }
            0x8010E540 => {
                cyc += 1;
                p.w32(p.r[21], p.r[3]);
                cur_pc = 0x8010E544;
            }
            0x8010E544 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[19]);
                p.r[5] = p.r32(p.r[21]);
                p.r[31] = 0x8010E554;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010E554 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x8010E568;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x8010E568 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010E578;
            }
            0x8010E570 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x000000B2), 0u32 as u8);
                cur_pc = 0x8010E574;
            }
            0x8010E574 => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010E578;
            }
            0x8010E578 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E1E0; return; }
                cur_pc = 0x8010E584;
            }
            0x8010E584 => {
                cyc += 2;
                let b_taken = (p.r[30] as i32) <= 0;
                p.r[18] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E93C; return; }
                cur_pc = 0x8010E58C;
            }
            0x8010E58C => {
                cyc += 5;
                p.r[21] = 0x80180000;
                p.r[21] = 0x80184DD0;
                p.r[19] = 0x80180000;
                p.r[19] = 0x80183F38;
                p.r[20] = 0x80183F3C;
                cur_pc = 0x8010E5A0;
            }
            0x8010E5A0 => {
                cyc += 2;
                p.r[31] = 0x8010E5A8;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e5a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010E5A8 => {
                cyc += 3;
                p.r[16] = p.r[2];
                p.r[31] = 0x8010E5B4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010E5B4 => {
                cyc += 13;
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x61374];
                p.r[17] = p.r[2];
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000744));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E5EC } else { 0x8010E5E8 };
            }
            0x8010E5E8 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010E5EC;
            }
            0x8010E5EC => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E5FC } else { 0x8010E5F8 };
            }
            0x8010E5F8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E5FC;
            }
            0x8010E5FC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E60C } else { 0x8010E608 };
            }
            0x8010E608 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010E60C;
            }
            0x8010E60C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E648 } else { 0x8010E618 };
            }
            0x8010E618 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E634 } else { 0x8010E630 };
            }
            0x8010E630 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E634;
            }
            0x8010E634 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E6FC; return; }
                cur_pc = 0x8010E640;
            }
            0x8010E640 => {
                cyc += 2;
                cur_pc = 0x8010E670;
            }
            0x8010E648 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E664 } else { 0x8010E660 };
            }
            0x8010E660 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E664;
            }
            0x8010E664 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E6FC; return; }
                cur_pc = 0x8010E670;
            }
            0x8010E670 => {
                cyc += 10;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x61374];
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E69C } else { 0x8010E698 };
            }
            0x8010E698 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E69C;
            }
            0x8010E69C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E6AC } else { 0x8010E6A8 };
            }
            0x8010E6A8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010E6AC;
            }
            0x8010E6AC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E6C8 } else { 0x8010E6B8 };
            }
            0x8010E6B8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010E6D8;
            }
            0x8010E6C8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010E6D8;
            }
            0x8010E6D8 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E6E4; return; }
                cur_pc = 0x8010E6E0;
            }
            0x8010E6E0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8010E6E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e6e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010E6E4 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010E734 } else { 0x8010E6F4 };
            }
            0x8010E6F4 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010E930;
            }
            0x8010E6FC => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E724 } else { 0x8010E720 };
            }
            0x8010E720 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E724;
            }
            0x8010E724 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E92C } else { 0x8010E734 };
            }
            0x8010E734 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[21]);
                                let b_taken = p.r[2] == p.r[16];
                cur_pc = if b_taken { 0x8010E92C } else { 0x8010E744 };
            }
            0x8010E744 => {
                cyc += 20;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19], p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[19].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x8010E7E4 } else { 0x8010E794 };
            }
            0x8010E794 => {
                cyc += 9;
                p.r[4] = p.r[17];
                p.r[6] = 0x00000003;
                p.r[7] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000079), p.r[2] as u8);
                p.r[2] = 0x0000003C;
                p.w16(p.r[17].wrapping_add(0x00000516), p.r[2] as u16);
                p.r[31] = 0x8010E7B8;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8010E7B8 => {
                cyc += 11;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8010E7E4;
                p.r[7] = 0x00000004;
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            0x8010E7E4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[31] = 0x8010E7F0;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800F3FB4; return;
            }
            0x8010E7F0 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[21]);
                p.r[5] = 0x00000333;
                p.r[6] = 0x00000333;
                p.r[7] = 0x00000333;
                p.r[31] = 0x8010E808;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x8010E808 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000540), p.r[2]);
                p.r[31] = 0x8010E814;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010E814 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010E82C } else { 0x8010E820 };
            }
            0x8010E820 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000540));
                p.r[31] = 0x8010E82C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112310; return;
            }
            0x8010E82C => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80180B44;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80183F44;
                p.r[31] = 0x8010E844;
                p.r[5] = 0x80183F44;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8010E844 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[19];
                p.r[31] = 0x8010E854;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010E854 => {
                cyc += 40;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000073C), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000740), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000744), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000748));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x00000748), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000074C));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                p.w32(p.r[17].wrapping_add(0x0000074C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFEAB);
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000516)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8010E92C } else { 0x8010E8F4 };
            }
            0x8010E8F4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[20]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010E908 } else { 0x8010E904 };
            }
            0x8010E904 => {
                cyc += 1;
                p.w32(p.r[20], p.r[3]);
                cur_pc = 0x8010E908;
            }
            0x8010E908 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[19]);
                p.r[5] = p.r32(p.r[20]);
                p.r[31] = 0x8010E918;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010E918 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x8010E92C;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x8010E92C => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010E930;
            }
            0x8010E930 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E5A0; return; }
                cur_pc = 0x8010E93C;
            }
            0x8010E93C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010EB34 } else { 0x8010E95C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010e95c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010E95C => {
                cyc += 2;
                p.r[31] = 0x8010E964;
                p.cycles = cyc; p.pc = 0x801250CC; return;
            }
            0x8010E964 => {
                cyc += 2;
                p.r[17] = p.r[2];
                p.r[16] = p.r[2];
                cur_pc = 0x8010E96C;
            }
            0x8010E96C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010EB20; return; }
                cur_pc = 0x8010E980;
            }
            0x8010E980 => {
                cyc += 13;
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x61374];
                                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E9B8 } else { 0x8010E9B4 };
            }
            0x8010E9B4 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010E9B8;
            }
            0x8010E9B8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E9C8 } else { 0x8010E9C4 };
            }
            0x8010E9C4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010E9C8;
            }
            0x8010E9C8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010E9D8 } else { 0x8010E9D4 };
            }
            0x8010E9D4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010E9D8;
            }
            0x8010E9D8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010EA14 } else { 0x8010E9E4 };
            }
            0x8010E9E4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EA00 } else { 0x8010E9FC };
            }
            0x8010E9FC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EA00;
            }
            0x8010EA00 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010EAC8; return; }
                cur_pc = 0x8010EA0C;
            }
            0x8010EA0C => {
                cyc += 2;
                cur_pc = 0x8010EA3C;
            }
            0x8010EA14 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EA30 } else { 0x8010EA2C };
            }
            0x8010EA2C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EA30;
            }
            0x8010EA30 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010EAC8; return; }
                cur_pc = 0x8010EA3C;
            }
            0x8010EA3C => {
                cyc += 10;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x61374];
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EA68 } else { 0x8010EA64 };
            }
            0x8010EA64 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EA68;
            }
            0x8010EA68 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EA78 } else { 0x8010EA74 };
            }
            0x8010EA74 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010EA78;
            }
            0x8010EA78 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010EA94 } else { 0x8010EA84 };
            }
            0x8010EA84 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x8010EAA4; return;
            }
            0x8010EA94 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x8010EAA4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010eaa4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010EAA4 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EAB0 } else { 0x8010EAAC };
            }
            0x8010EAAC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EAB0;
            }
            0x8010EAB0 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010EB00 } else { 0x8010EAC0 };
            }
            0x8010EAC0 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = 0x8010EB24;
            }
            0x8010EAC8 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EAF0 } else { 0x8010EAEC };
            }
            0x8010EAEC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EAF0;
            }
            0x8010EAF0 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010EB20 } else { 0x8010EB00 };
            }
            0x8010EB00 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000004;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8010EB20;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            0x8010EB20 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = 0x8010EB24;
            }
            0x8010EB24 => {
                cyc += 4;
                p.r[2] = p.r[17].wrapping_add(0x000003E8);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010E96C; return; }
                cur_pc = 0x8010EB34;
            }
            0x8010EB34 => {
                cyc += 2;
                p.r[31] = 0x8010EB3C;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80126454; return;
            }
            0x8010EB3C => {
                cyc += 1;
                p.r[16] = p.r[2];
                cur_pc = 0x8010EB40;
            }
            0x8010EB40 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8010ED00; return; }
                cur_pc = 0x8010EB58;
            }
            0x8010EB58 => {
                cyc += 21;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF0FC;
                p.r[2] = p.ram[0x33C3F];
                p.r[3] = p.ram[0x33C40];
                p.r[4] = p.ram[0x33C41];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[4]);
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x61374];
                p.r[8] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[2] = p.r32(p.r[8].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EBB0 } else { 0x8010EBAC };
            }
            0x8010EBAC => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010EBB0;
            }
            0x8010EBB0 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EBC0 } else { 0x8010EBBC };
            }
            0x8010EBBC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EBC0;
            }
            0x8010EBC0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EBD0 } else { 0x8010EBCC };
            }
            0x8010EBCC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010EBD0;
            }
            0x8010EBD0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010EC0C; return; }
                cur_pc = 0x8010EBDC;
            }
            0x8010EBDC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EBF8 } else { 0x8010EBF4 };
            }
            0x8010EBF4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EBF8;
            }
            0x8010EBF8 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010ECC0; return; }
                cur_pc = 0x8010EC04;
            }
            0x8010EC04 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010EC34; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ec0c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010EC0C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EC28 } else { 0x8010EC24 };
            }
            0x8010EC24 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EC28;
            }
            0x8010EC28 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010ECC0 } else { 0x8010EC34 };
            }
            0x8010EC34 => {
                cyc += 10;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x61374];
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EC60 } else { 0x8010EC5C };
            }
            0x8010EC5C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010EC60;
            }
            0x8010EC60 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010EC70 } else { 0x8010EC6C };
            }
            0x8010EC6C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010EC70;
            }
            0x8010EC70 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010EC8C } else { 0x8010EC7C };
            }
            0x8010EC7C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010EC9C;
            }
            0x8010EC8C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010EC9C;
            }
            0x8010EC9C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010ECA8 } else { 0x8010ECA4 };
            }
            0x8010ECA4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010ECA8;
            }
            0x8010ECA8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8010ECF8 } else { 0x8010ECB8 };
            }
            0x8010ECB8 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010ED04;
            }
            0x8010ECC0 => {
                cyc += 9;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61374];
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010ECE8 } else { 0x8010ECE4 };
            }
            0x8010ECE4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010ECE8;
            }
            0x8010ECE8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8010ED00 } else { 0x8010ECF8 };
            }
            0x8010ECF8 => {
                cyc += 2;
                p.r[31] = 0x8010ED00;
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = 0x80127228; return;
            }
            0x8010ED00 => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8010ED04;
            }
            0x8010ED04 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x8010EB40; return; }
                cur_pc = 0x8010ED10;
            }
            0x8010ED10 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x61370] as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010ED5C } else { 0x8010ED24 };
            }
            0x8010ED24 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61372];
                                p.r[2] = p.r32(p.r[2]);
                                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8010ED5C } else { 0x8010ED40 };
            }
            0x8010ED40 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61373];
                                p.r[2] = p.r8(p.r[2].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010EE24; return; }
                cur_pc = 0x8010ED5C;
            }
            0x8010ED5C => {
                cyc += 13;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000568));
                p.r[1] = 0x80180000;
                p.w16_ram(0x61370, 0, 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[3].wrapping_add(0x00000008), 0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61372];
                                p.r[2] = p.r32(p.r[2]);
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = if b_taken { 0x8010EDA0 } else { 0x8010ED90 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ed90(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010ED90 => {
                cyc += 4;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x61374];
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x8010EDA0;
            }
            0x8010EDA0 => {
                cyc += 13;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000564));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000068);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61372];
                                p.r[2] = p.r32(p.r[2]);
                                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x8010EDE4 } else { 0x8010EDD4 };
            }
            0x8010EDD4 => {
                cyc += 2;
                p.r[31] = 0x8010EDDC;
                p.r[4] = 0x000000A0;
                p.cycles = cyc; p.pc = 0x80114E88; return;
            }
            0x8010EDDC => {
                cyc += 2;
                cur_pc = 0x8010EDEC;
            }
            0x8010EDE4 => {
                cyc += 2;
                p.r[31] = 0x8010EDEC;
                p.r[4] = 0x000000A0;
                p.cycles = cyc; p.pc = 0x80114E10; return;
            }
            0x8010EDEC => {
                cyc += 5;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000564));
                p.r[5] = 0x00000000;
                p.r[18] = 0x00000000;
                p.r[31] = 0x8010EE00;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8011237C; return;
            }
            0x8010EE00 => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                cur_pc = if b_taken { 0x8010EE24 } else { 0x8010EE08 };
            }
            0x8010EE08 => {
                cyc += 2;
                p.r[31] = 0x8010EE10;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010EE10 => {
                cyc += 5;
                p.w8(p.r[2].wrapping_add(0x000000B2), 0u32 as u8);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010EE08 } else { 0x8010EE24 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010EE24 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[29] = p.r[29].wrapping_add(0x00000080);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010EE58 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000011C), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010EE64 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000011C));
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184818;
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 1;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010EE9C } else { 0x8010EE8C };
            }
            0x8010EE8C => {
                cyc += 4;
                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000011C), p.r[2]);
                cur_pc = 0x8010EEA0;
            }
            0x8010EE9C => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x0000011C), 0u32);
                cur_pc = 0x8010EEA0;
            }
            0x8010EEA0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010EEA8 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010EED4 } else { 0x8010EEC8 };
            }
            0x8010EEC8 => {
                cyc += 2;
                p.r[31] = 0x8010EED0;
                p.cycles = cyc; p.pc = 0x8010EE64; return;
            }
            0x8010EED0 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000048), p.r[2]);
                cur_pc = 0x8010EED4;
            }
            0x8010EED4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010EF30 } else { 0x8010EEE4 };
            }
            0x8010EEE4 => {
                cyc += 19;
                p.w8(p.r[2], 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[3] = 0x00000001;
                p.w8(p.r[2].wrapping_add(0x00000001), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x00000002), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x00000007), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x00000003), p.r[3] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w16(p.r[2].wrapping_add(0x00000010), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000048));
                                p.w8(p.r[2].wrapping_add(0x0000000B), 0u32 as u8);
                cur_pc = 0x8010EF30;
            }
            0x8010EF30 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010EF44 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                let b_taken = p.r[17] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                if b_taken { p.cycles = cyc; p.pc = 0x8010F004; return; }
                cur_pc = 0x8010EF7C;
            }
            0x8010EF7C => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16]) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010EF90;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010EF90 => {
                cyc += 13;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[16].wrapping_add(0x000001F0);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137B, p.r[3]);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61378, 0, p.r[4] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000001F0));
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137C, p.r[3]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000204));
                p.r[18] = p.r[16].wrapping_add(0x000006DC);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[23] = p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x8010EFC8 } else { 0x8010EFC4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010efc4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010EFC4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                cur_pc = 0x8010EFC8;
            }
            0x8010EFC8 => {
                cyc += 15;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137A, p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x000006FC);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61380, p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x00000708);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61381, p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x00000236);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61376, p.r[2]);
                cur_pc = 0x8010F084;
            }
            0x8010F004 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010F018;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010F018 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[1] = 0x80180000;
                p.w16_ram(0x61378, 0, p.r[3] as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005B4));
                p.r[18] = p.r[16].wrapping_add(0x0000071C);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[23] = p.r[2];
                cur_pc = if b_taken { 0x8010F038 } else { 0x8010F034 };
            }
            0x8010F034 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                cur_pc = 0x8010F038;
            }
            0x8010F038 => {
                cyc += 19;
                p.r[2] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 1;
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137A, p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x000005A0);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137B, p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005A0));
                p.r[2] = p.r[16].wrapping_add(0x0000073C);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61380, p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x00000748);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61381, p.r[2]);
                p.r[2] = p.r[16].wrapping_add(0x000000DA);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61376, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137C, p.r[3]);
                cur_pc = 0x8010F084;
            }
            0x8010F084 => {
                cyc += 2;
                p.r[31] = 0x8010F08C;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x8010F08C => {
                cyc += 2;
                p.r[31] = 0x8010F094;
                p.r[22] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x8010F094 => {
                cyc += 14;
                p.r[30] = p.r32(p.r[23].wrapping_add(0x00000118));
                p.r[21] = 0x00000190;
                p.r[19] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184DD5;
                p.w8_ram(0x61375, 8, p.r[17] as u8);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137D, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137E, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137F, 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                if b_taken { p.cycles = cyc; p.pc = 0x8010F2C4; return; }
                cur_pc = 0x8010F0CC;
            }
            0x8010F0CC => {
                cyc += 1;
                p.r[20] = p.r[3].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x8010F0D0;
            }
            0x8010F0D0 => {
                cyc += 2;
                p.r[31] = 0x8010F0D8;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010F0D8 => {
                cyc += 11;
                p.r[16] = p.r[2];
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F108 } else { 0x8010F104 };
            }
            0x8010F104 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010F108;
            }
            0x8010F108 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F118 } else { 0x8010F114 };
            }
            0x8010F114 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F118;
            }
            0x8010F118 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F128 } else { 0x8010F124 };
            }
            0x8010F124 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010F128;
            }
            0x8010F128 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F164 } else { 0x8010F134 };
            }
            0x8010F134 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F150 } else { 0x8010F14C };
            }
            0x8010F14C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F150;
            }
            0x8010F150 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F1E8; return; }
                cur_pc = 0x8010F15C;
            }
            0x8010F15C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010F18C; return;
            }
            0x8010F164 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F180; return; }
                cur_pc = 0x8010F17C;
            }
            0x8010F17C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8010F180; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f180(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010F180 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F1E8 } else { 0x8010F18C };
            }
            0x8010F18C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F1AC } else { 0x8010F1A8 };
            }
            0x8010F1A8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F1AC;
            }
            0x8010F1AC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F1BC } else { 0x8010F1B8 };
            }
            0x8010F1B8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010F1BC;
            }
            0x8010F1BC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F1D8 } else { 0x8010F1C8 };
            }
            0x8010F1C8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010F1F8;
            }
            0x8010F1D8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010F1F8;
            }
            0x8010F1E8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010F1F8;
            }
            0x8010F1F8 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F204 } else { 0x8010F200 };
            }
            0x8010F200 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F204;
            }
            0x8010F204 => {
                cyc += 9;
                p.r[17] = ((p.r[2] as i32) >> 3) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r[5].wrapping_sub(p.r[3]);
                p.r[5] = p.r[4].wrapping_sub(p.r[2]);
                let b_taken = p.r[5] != 0u32;
                cur_pc = if b_taken { 0x8010F22C } else { 0x8010F228 };
            }
            0x8010F228 => {
                cyc += 1;
                p.r[5] = 0x00000001;
                cur_pc = 0x8010F22C;
            }
            0x8010F22C => {
                cyc += 2;
                p.r[31] = 0x8010F234;
                p.r[4] = p.r[3];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010F234 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000118));
                                let b_taken = p.r[3] == p.r[30];
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x8010F2B4 } else { 0x8010F244 };
            }
            0x8010F244 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8010F2B4 } else { 0x8010F250 };
            }
            0x8010F250 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F2B4 } else { 0x8010F258 };
            }
            0x8010F258 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F270 } else { 0x8010F26C };
            }
            0x8010F26C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F270;
            }
            0x8010F270 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8010F2B4 } else { 0x8010F27C };
            }
            0x8010F27C => {
                cyc += 7;
                p.w8(p.r[20], p.r[2] as u8);
                p.w16(p.r[20].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[21] = p.r[17];
                p.r[4] = p.r[19];
                p.r[31] = 0x8010F298;
                p.w16(p.r[20].wrapping_add(0x00000010), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010F298 => {
                cyc += 7;
                p.r[4] = p.r[23];
                p.r[5] = 0x0000003C;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180AF4;
                p.r[2] = p.r[2].wrapping_add(0x000006FC);
                p.r[31] = 0x8010F2B4;
                p.w32(p.r[20].wrapping_add(0x00000034), p.r[2]);
                p.cycles = cyc; p.pc = 0x80114C5C; return;
            }
            0x8010F2B4 => {
                cyc += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F0D0; return; }
                cur_pc = 0x8010F2C4;
            }
            0x8010F2C4 => {
                cyc += 4;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[7] as i32) <= 0;
                p.r[19] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8010F4EC } else { 0x8010F2D4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f2d4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010F2D4 => {
                cyc += 2;
                p.r[20] = 0x80180000;
                p.r[20] = 0x80184DD4;
                cur_pc = 0x8010F2DC;
            }
            0x8010F2DC => {
                cyc += 2;
                p.r[31] = 0x8010F2E4;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010F2E4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F4D8; return; }
                cur_pc = 0x8010F2F4;
            }
            0x8010F2F4 => {
                cyc += 2;
                p.r[31] = 0x8010F2FC;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010F2FC => {
                cyc += 11;
                p.r[16] = p.r[2];
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F32C } else { 0x8010F328 };
            }
            0x8010F328 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010F32C;
            }
            0x8010F32C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F33C } else { 0x8010F338 };
            }
            0x8010F338 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F33C;
            }
            0x8010F33C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F34C } else { 0x8010F348 };
            }
            0x8010F348 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010F34C;
            }
            0x8010F34C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F388 } else { 0x8010F358 };
            }
            0x8010F358 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F374 } else { 0x8010F370 };
            }
            0x8010F370 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F374;
            }
            0x8010F374 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F40C; return; }
                cur_pc = 0x8010F380;
            }
            0x8010F380 => {
                cyc += 2;
                cur_pc = 0x8010F3B0;
            }
            0x8010F388 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F3A4 } else { 0x8010F3A0 };
            }
            0x8010F3A0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F3A4;
            }
            0x8010F3A4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F40C; return; }
                cur_pc = 0x8010F3B0;
            }
            0x8010F3B0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F3D0 } else { 0x8010F3CC };
            }
            0x8010F3CC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F3D0;
            }
            0x8010F3D0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F3E0 } else { 0x8010F3DC };
            }
            0x8010F3DC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010F3E0;
            }
            0x8010F3E0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F3FC; return; }
                cur_pc = 0x8010F3EC;
            }
            0x8010F3EC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x8010F41C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f3fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010F3FC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010F41C;
            }
            0x8010F40C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010F41C;
            }
            0x8010F41C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F428 } else { 0x8010F424 };
            }
            0x8010F424 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F428;
            }
            0x8010F428 => {
                cyc += 9;
                p.r[17] = ((p.r[2] as i32) >> 3) as u32;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r[5].wrapping_sub(p.r[3]);
                p.r[5] = p.r[4].wrapping_sub(p.r[2]);
                let b_taken = p.r[5] != 0u32;
                cur_pc = if b_taken { 0x8010F450 } else { 0x8010F44C };
            }
            0x8010F44C => {
                cyc += 1;
                p.r[5] = 0x00000001;
                cur_pc = 0x8010F450;
            }
            0x8010F450 => {
                cyc += 2;
                p.r[31] = 0x8010F458;
                p.r[4] = p.r[3];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010F458 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000118));
                                let b_taken = p.r[3] == p.r[30];
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x8010F4D8 } else { 0x8010F468 };
            }
            0x8010F468 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 400 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8010F4D8 } else { 0x8010F474 };
            }
            0x8010F474 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F4D8 } else { 0x8010F47C };
            }
            0x8010F47C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F494 } else { 0x8010F490 };
            }
            0x8010F490 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F494;
            }
            0x8010F494 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8010F4D8 } else { 0x8010F4A0 };
            }
            0x8010F4A0 => {
                cyc += 7;
                p.w8(p.r[20], p.r[2] as u8);
                p.w16(p.r[20].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[21] = p.r[17];
                p.r[4] = p.r[19];
                p.r[31] = 0x8010F4BC;
                p.w16(p.r[20].wrapping_add(0x00000010), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010F4BC => {
                cyc += 7;
                p.r[4] = p.r[23];
                p.r[5] = 0x0000003C;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180AF4;
                p.r[2] = p.r[2].wrapping_add(0x0000073C);
                p.r[31] = 0x8010F4D8;
                p.w32(p.r[20].wrapping_add(0x00000034), p.r[2]);
                p.cycles = cyc; p.pc = 0x80114C5C; return;
            }
            0x8010F4D8 => {
                cyc += 5;
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F2DC; return; }
                cur_pc = 0x8010F4EC;
            }
            0x8010F4EC => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010F520 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.r[20] = 0x80180000;
                p.r[20] = 0x80184DD4;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.r[2] = (p.ram[0x61375] as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F98C; return; }
                cur_pc = 0x8010F554;
            }
            0x8010F554 => {
                cyc += 22;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61382];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x61380];
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = p.r32(p.r[5]);
                                p.r[18] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[18], p.r[18]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[6] = p.lo;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[16], p.r[16]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.r[19] = p.r[3].wrapping_sub(p.r[2]);
                p.r[8] = p.lo;
                p.r[31] = 0x8010F5AC;
                p.r[4] = p.r[6].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x8010F5AC => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[17] = p.r[2];
                cur_pc = if b_taken { 0x8010F5B8 } else { 0x8010F5B4 };
            }
            0x8010F5B4 => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x8010F5B8;
            }
            0x8010F5B8 => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8010F5C4 } else { 0x8010F5C0 };
            }
            0x8010F5C0 => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x8010F5C4;
            }
            0x8010F5C4 => {
                cyc += 2;
                p.r[31] = 0x8010F5CC;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f5cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010F5CC => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[5] = p.r[17];
                p.r[31] = 0x8010F5DC;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010F5DC => {
                cyc += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x61381];
                                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[5] = p.r[17];
                p.r[6] = 0x0000004B;
                p.r[31] = 0x8010F5FC;
                p.r[18] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x8010F5FC => {
                cyc += 15;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x61381];
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61378] >> 16;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.w16_ram(0x61378, 16, p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010F6F8 } else { 0x8010F638 };
            }
            0x8010F638 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6137E];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x6137A];
                p.r[31] = 0x8010F650;
                p.r[6] = 0x0000005A;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8010F650 => {
                cyc += 9;
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[16] = p.r[29].wrapping_add(0x00000030);
                p.r[5] = p.r[16];
                p.r[1] = 0x80180000;
                p.w32_ram(0x6137E, p.r[2]);
                p.w16(p.r[29].wrapping_add(0x00000028), p.r[18] as u16);
                p.w16(p.r[29].wrapping_add(0x0000002A), 0u32 as u16);
                p.r[31] = 0x8010F674;
                p.w16(p.r[29].wrapping_add(0x0000002C), p.r[17] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8010F674 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[20].wrapping_add(0x00000020);
                p.r[31] = 0x8010F684;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010F684 => {
                cyc += 25;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61380];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4], p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61380];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x61380];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = 0x00000066;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x8010F6E8;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8010F6E8 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61380];
                p.r[31] = 0x8010F6F8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011244C; return;
            }
            0x8010F6F8 => {
                cyc += 14;
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x61380];
                p.r[8] = 0x80180000;
                p.r[8] = p.ram[0x61382];
                p.r[4] = p.r32(p.r[7]);
                p.r[2] = p.r32(p.r[8]);
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[8].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F734 } else { 0x8010F730 };
            }
            0x8010F730 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010F734;
            }
            0x8010F734 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F744 } else { 0x8010F740 };
            }
            0x8010F740 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F744;
            }
            0x8010F744 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F754 } else { 0x8010F750 };
            }
            0x8010F750 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010F754;
            }
            0x8010F754 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F790 } else { 0x8010F760 };
            }
            0x8010F760 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F77C } else { 0x8010F778 };
            }
            0x8010F778 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F77C;
            }
            0x8010F77C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F848; return; }
                cur_pc = 0x8010F788;
            }
            0x8010F788 => {
                cyc += 2;
                cur_pc = 0x8010F7B8;
            }
            0x8010F790 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[8].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F7AC } else { 0x8010F7A8 };
            }
            0x8010F7A8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F7AC;
            }
            0x8010F7AC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F848; return; }
                cur_pc = 0x8010F7B8;
            }
            0x8010F7B8 => {
                cyc += 11;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x61380];
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x61382];
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F7E8; return; }
                cur_pc = 0x8010F7E4;
            }
            0x8010F7E4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8010F7E8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f7e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010F7E8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F7F8 } else { 0x8010F7F4 };
            }
            0x8010F7F4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010F7F8;
            }
            0x8010F7F8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F814 } else { 0x8010F804 };
            }
            0x8010F804 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010F824;
            }
            0x8010F814 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010F824;
            }
            0x8010F824 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F830 } else { 0x8010F82C };
            }
            0x8010F82C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F830;
            }
            0x8010F830 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F8E0 } else { 0x8010F840 };
            }
            0x8010F840 => {
                cyc += 2;
                cur_pc = 0x8010F884;
            }
            0x8010F848 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61380];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x61382];
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = p.r32(p.r[3]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010F874 } else { 0x8010F870 };
            }
            0x8010F870 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010F874;
            }
            0x8010F874 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010F8E0 } else { 0x8010F884 };
            }
            0x8010F884 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61382];
                p.r[1] = 0x80180000;
                p.w8_ram(0x61375, 0, 0u32 as u8);
                p.r[31] = 0x8010F89C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8010F89C => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61382];
                p.r[31] = 0x8010F8AC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            0x8010F8AC => {
                cyc += 9;
                p.r[4] = 0x80180000;
                p.r[4] = (p.ram[0x61379] as i16 as i32) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x61378] as i16 as i32) as u32;
                p.r[5] = 0x0000000F;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = 0x00000002;
                p.r[31] = 0x8010F8D0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x8010F8D0 => {
                cyc += 4;
                p.r[4] = 0x00000066;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010F8E0;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8010F8E0 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = ((p.ram[0x61378] >> 16) as i16 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 101 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000066;
                cur_pc = if b_taken { 0x8010F93C } else { 0x8010F8F8 };
            }
            0x8010F8F8 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61376];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x8010F940 } else { 0x8010F914 };
            }
            0x8010F914 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6137B];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6137C];
                p.r[2] = p.r32(p.r[2]);
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F98C; return; }
                cur_pc = 0x8010F93C;
            }
            0x8010F93C => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x8010F940;
            }
            0x8010F940 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w8_ram(0x61375, 0, 0u32 as u8);
                p.r[31] = 0x8010F950;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8010F950 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61376];
                                p.r[2] = p.r8(p.r[2]) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010F98C; return; }
                cur_pc = 0x8010F96C;
            }
            0x8010F96C => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61380];
                p.r[31] = 0x8010F97C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8010F97C => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x61380];
                p.r[31] = 0x8010F98C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011216C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010f98c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010F98C => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010F9B0 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = (p.ram[0x61375] as i8 as i32) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010F9C0 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184E16;
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[17]);
                p.r[2] = ((p.ram[0x61385] >> 16) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8010FD1C; return; }
                cur_pc = 0x8010F9F8;
            }
            0x8010F9F8 => {
                cyc += 15;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x6139C];
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16], p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A0)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A2)) as u32;
                                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.r[31] = 0x8010FA34;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8010FA34 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6139C];
                p.r[5] = p.r[16].wrapping_add(0x00000002);
                p.r[6] = p.r[16].wrapping_add(0x0000000E);
                p.r[31] = 0x8010FA4C;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010FA4C => {
                cyc += 6;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x6139C];
                p.r[4] = p.r[16].wrapping_add(0x0000001A);
                p.r[6] = 0x0000000C;
                p.r[31] = 0x8010FA64;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x8010FA64 => {
                cyc += 26;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6139C];
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000E));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000A8), p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6139C];
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6138A];
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000AC), p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6139C];
                p.r[18] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6138B];
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[21] = p.r[16].wrapping_add(0x0000005A);
                p.r[19] = p.r[16].wrapping_add(0x00000026);
                p.r[17] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x000000B0), p.r[2]);
                cur_pc = 0x8010FACC;
            }
            0x8010FACC => {
                cyc += 7;
                p.r[5] = p.r[19];
                p.r[4] = p.r32(p.r[21]);
                p.r[20] = p.r[29].wrapping_add(0x00000030);
                p.r[16] = p.r[20].wrapping_add(p.r[17]);
                p.r[6] = p.r[16];
                p.r[31] = 0x8010FAE8;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010FAE8 => {
                cyc += 25;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000B0));
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[17] = p.r[17].wrapping_add(0x0000000C);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                cur_pc = if b_taken { 0x8010FACC } else { 0x8010FB4C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010FB4C => {
                cyc += 3;
                p.r[18] = 0x00000000;
                p.r[17] = p.r[29].wrapping_add(0x00000018);
                p.r[16] = p.r[20];
                cur_pc = 0x8010FB58;
            }
            0x8010FB58 => {
                cyc += 2;
                p.r[31] = 0x8010FB60;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x8010FB60 => {
                cyc += 6;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x8010FB58 } else { 0x8010FB78 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010FB78 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[5] = 0x00000050;
                p.r[31] = 0x8010FB8C;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010FB8C => {
                cyc += 9;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[3].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[5] = 0x00000050;
                p.r[31] = 0x8010FBB0;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x8010FBB0 => {
                cyc += 20;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                                p.w16(p.r[3].wrapping_add(0x000000A2), p.r[2] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A0)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A2)) as u32;
                p.r[17] = 0x80180000;
                p.r[17] = 0x80184E70;
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[5] = p.ram[0x6139C];
                p.r[2] = p.r16(p.r[3].wrapping_add(0x000000A4)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.r[31] = 0x8010FC00;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8010FC00 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[17]);
                p.r[5] = (p.r16(p.r[17].wrapping_add(0xFFFFFFA2)) as i16 as i32) as u32;
                p.r[6] = 0x00000014;
                p.r[7] = 0x00000915;
                p.r[31] = 0x8010FC18;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x800D6FD8; return;
            }
            0x8010FC18 => {
                cyc += 4;
                p.r[16] = p.r[2];
                p.r[2] = if (p.r[16] as i32) < 501 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010FC44 } else { 0x8010FC28 };
            }
            0x8010FC28 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010FC98; return; }
                cur_pc = 0x8010FC30;
            }
            0x8010FC30 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x61384] & 0xFF;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010FC98; return; }
                cur_pc = 0x8010FC44;
            }
            0x8010FC44 => {
                cyc += 8;
                p.r[4] = 0x00000915;
                p.r[5] = 0x00000000;
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 16, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 0, 0u32 as u16);
                p.r[31] = 0x8010FC64;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8010FC64 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17]);
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010FC74;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x8010FC74 => {
                cyc += 9;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[3] = (p.r16(p.r[17].wrapping_add(0xFFFFFFA2)) as i16 as i32) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000019;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFB4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8010FC98;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010fc98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010FC98 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = ((p.ram[0x61385] >> 16) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000915;
                cur_pc = if b_taken { 0x8010FD1C } else { 0x8010FCAC };
            }
            0x8010FCAC => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                p.r[5] = 0x00000000;
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 0, 0u32 as u16);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[31] = 0x8010FCCC;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x8010FCCC => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_add(0x00000050);
                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6139C];
                p.r[5] = 0x00000000;
                p.r[31] = 0x8010FCFC;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x8010FCFC => {
                cyc += 8;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139B];
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[3].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x0000000E)) as u32;
                cur_pc = 0x8010FD1C;
            }
            0x8010FD1C => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010FD44 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000064;
                cur_pc = if b_taken { 0x8010FD6C } else { 0x8010FD68 };
            }
            0x8010FD68 => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x00000544), p.r[2] as u16);
                cur_pc = 0x8010FD6C;
            }
            0x8010FD6C => {
                cyc += 9;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x0000017A)) as u32;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000178)) as i16 as i32) as u32;
                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.w16(p.r[28].wrapping_add(0x0000017A), p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x8010FF54 } else { 0x8010FD90 };
            }
            0x8010FD90 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010FF54 } else { 0x8010FDA0 };
            }
            0x8010FDA0 => {
                cyc += 3;
                p.w16(p.r[28].wrapping_add(0x0000017A), 0u32 as u16);
                p.r[31] = 0x8010FDAC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010FDAC => {
                cyc += 16;
                p.r[3] = 0x10620000;
                p.r[3] = 0x10624DD3;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[28].wrapping_add(0x0000017C)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000D4));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.r[3] ^ 0x1;
                p.w16(p.r[28].wrapping_add(0x0000017C), p.r[5] as u16);
                p.r[9] = p.hi;
                p.r[3] = ((p.r[9] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x0000000A);
                p.r[2] = 0x00000001;
                p.w16(p.r[28].wrapping_add(0x00000178), p.r[3] as u16);
                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x8010FE78 } else { 0x8010FDEC };
            }
            0x8010FDEC => {
                cyc += 2;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = 0xFFFFFFB8;
                cur_pc = if b_taken { 0x8010FDF8 } else { 0x8010FDF4 };
            }
            0x8010FDF4 => {
                cyc += 1;
                p.r[2] = 0x00000048;
                cur_pc = 0x8010FDF8;
            }
            0x8010FDF8 => {
                cyc += 9;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0xFFFFFF20;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = 0x00000038;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x0000076C);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010FE1C;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010FE1C => {
                cyc += 21;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010FE70;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8010A2AC; return;
            }
            0x8010FE70 => {
                cyc += 2;
                p.r[2] = 0x000000AA;
                cur_pc = 0x8010FF00;
            }
            0x8010FE78 => {
                cyc += 2;
                let b_taken = p.r[5] != 0u32;
                p.r[2] = 0xFFFFFF88;
                cur_pc = if b_taken { 0x8010FE84 } else { 0x8010FE80 };
            }
            0x8010FE80 => {
                cyc += 1;
                p.r[2] = 0x00000078;
                cur_pc = 0x8010FE84;
            }
            0x8010FE84 => {
                cyc += 9;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x00000110;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = 0x00000068;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x0000076C);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010FEA8;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010FEA8 => {
                cyc += 21;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010FEFC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80109F94; return;
            }
            0x8010FEFC => {
                cyc += 1;
                p.r[2] = 0x000000AA;
                cur_pc = 0x8010FF00;
            }
            0x8010FF00 => {
                cyc += 14;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] & 0xFFF;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[3]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010FF38;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010FF38 => {
                cyc += 7;
                p.r[3] = 0x00000005;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x8010FF54;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D9D38; return;
            }
            0x8010FF54 => {
                cyc += 13;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000A8));
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FD9, p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000AC));
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FDA, p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000B0));
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FDB, p.r[2]);
                p.r[31] = 0x8010FF88;
                p.cycles = cyc; p.pc = 0x8011C3EC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ff88(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010FF88 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0xFFFFFFE8;
                cur_pc = if b_taken { 0x8010FF98 } else { 0x8010FF94 };
            }
            0x8010FF94 => {
                cyc += 1;
                p.r[2] = 0x000000F0;
                cur_pc = 0x8010FF98;
            }
            0x8010FF98 => {
                cyc += 6;
                p.w32(p.r[28].wrapping_add(0x0000054C), p.r[2]);
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x00000544)) as i16 as i32) as u32;
                p.r[3] = (p.r16(p.r[28].wrapping_add(0x0000017E)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE2);
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0x0000003D;
                cur_pc = if b_taken { 0x8010FFC0 } else { 0x8010FFB0 };
            }
            0x8010FFB0 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8010FFC0;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8010FFC0 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x0000017E)) as u32;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x00000544)) as i16 as i32) as u32;
                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.w16(p.r[28].wrapping_add(0x0000017E), p.r[3] as u16);
                let b_taken = p.r[4] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801101C8; return; }
                cur_pc = 0x8010FFE4;
            }
            0x8010FFE4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000073C);
                if b_taken { p.cycles = cyc; p.pc = 0x801101C8; return; }
                cur_pc = 0x8010FFF4;
            }
            0x8010FFF4 => {
                cyc += 2;
                p.r[31] = 0x8010FFFC;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x8011C8E4; return;
            }
            0x8010FFFC => {
                cyc += 4;
                p.r[4] = p.r[2] << 16;
                p.w16(p.r[28].wrapping_add(0x00000184), p.r[2] as u16);
                p.r[31] = 0x8011000C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

