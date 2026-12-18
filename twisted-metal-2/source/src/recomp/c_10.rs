// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E0F88 {
        if v_pc < 0x800E064C {
            if v_pc >= 0x800E0004 && v_pc <= 0x800E0194 { f_800e0004(p); return; }
            if v_pc >= 0x800E01AC && v_pc <= 0x800E0364 { f_800e01ac(p); return; }
            if v_pc >= 0x800E0374 && v_pc <= 0x800E04D4 { f_800e0374(p); return; }
            if v_pc >= 0x800E04DC && v_pc <= 0x800E063C { f_800e04dc(p); return; }
        } else {
            if v_pc >= 0x800E064C && v_pc <= 0x800E0878 { f_800e064c(p); return; }
            if v_pc >= 0x800E0888 && v_pc <= 0x800E09EC { f_800e0888(p); return; }
            if v_pc >= 0x800E0A00 && v_pc <= 0x800E0B60 { f_800e0a00(p); return; }
            if v_pc >= 0x800E0B70 && v_pc <= 0x800E0DD0 { f_800e0b70(p); return; }
            if v_pc >= 0x800E0DD4 && v_pc <= 0x800E0F78 { f_800e0dd4(p); return; }
        }
    } else {
        if v_pc < 0x800E19E4 {
            if v_pc >= 0x800E0F88 && v_pc <= 0x800E1184 { f_800e0f88(p); return; }
            if v_pc >= 0x800E118C && v_pc <= 0x800E13F8 { f_800e118c(p); return; }
            if v_pc >= 0x800E1400 && v_pc <= 0x800E1544 { f_800e1400(p); return; }
            if v_pc >= 0x800E1548 && v_pc <= 0x800E16DC { f_800e1548(p); return; }
            if v_pc >= 0x800E1710 && v_pc <= 0x800E19B8 { f_800e1710(p); return; }
        } else {
            if v_pc >= 0x800E19E4 && v_pc <= 0x800E1B18 { f_800e19e4(p); return; }
            if v_pc >= 0x800E1B20 && v_pc <= 0x800E1C70 { f_800e1b20(p); return; }
            if v_pc >= 0x800E1C90 && v_pc <= 0x800E1DD4 { f_800e1c90(p); return; }
            if v_pc >= 0x800E1DE4 && v_pc <= 0x800E1F60 { f_800e1de4(p); return; }
            if v_pc >= 0x800E1F68 && v_pc <= 0x800E1FFC { f_800e1f68(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800e0004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E0004 => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 15) as u32;
                cur_pc = 0x800E0048;
            }
            0x800E0010 => {
                cyc += 2;
                p.r[31] = 0x800E0018;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E0018 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x800E0048;
            }
            0x800E002C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800E0048 } else { 0x800E003C };
            }
            0x800E003C => {
                cyc += 2;
                p.r[31] = 0x800E0044;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E0044 => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x800E0048;
            }
            0x800E0048 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] >> 31;
                cur_pc = if b_taken { 0x800E006C } else { 0x800E0058 };
            }
            0x800E0058 => {
                cyc += 5;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[3] >> 31;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x800E006C;
            }
            0x800E006C => {
                cyc += 15;
                p.r[4] = 0xB60B0000;
                p.r[4] = 0xB60B60B7;
                p.r[2] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = p.r[2] << 12;
                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.r8(p.r[18].wrapping_add(0x00000003)) as u32;
                p.r[6] = p.hi;
                p.r[3] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                let b_taken = p.r[4] == 0u32;
                p.r[5] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = if b_taken { 0x800E00B4 } else { 0x800E00A8 };
            }
            0x800E00A8 => {
                cyc += 3;
                p.r[2] = p.r[5] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                cur_pc = 0x800E00C8;
            }
            0x800E00B4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = if b_taken { 0x800E00CC } else { 0x800E00C4 };
            }
            0x800E00C4 => {
                cyc += 1;
                p.r[5] = p.r[5] << 1;
                cur_pc = 0x800E00C8;
            }
            0x800E00C8 => {
                cyc += 1;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = 0x800E00CC;
            }
            0x800E00CC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E010C } else { 0x800E00D4 };
            }
            0x800E00D4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000001C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E010C } else { 0x800E00E4 };
            }
            0x800E00E4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E010C } else { 0x800E00F4 };
            }
            0x800E00F4 => {
                cyc += 2;
                p.r[31] = 0x800E00FC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E00FC => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[5] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x800E010C;
            }
            0x800E010C => {
                cyc += 16;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000007A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.lo;
                p.r[3] = 0x51EB0000;
                p.r[3] = 0x51EB851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 6) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                cur_pc = if b_taken { 0x800E0194 } else { 0x800E014C };
            }
            0x800E014C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[17].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800E0164;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E0164 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E017C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E017C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800E01DC; return; }
                cur_pc = 0x800E018C;
            }
            0x800E018C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E01D4; return;
            }
            0x800E0194 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[17].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800E01AC;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e01ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E01AC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E01C4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E01C4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800E01DC } else { 0x800E01D4 };
            }
            0x800E01D4 => {
                cyc += 2;
                p.r[31] = 0x800E01DC;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800E01DC => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E0208 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800E0248 } else { 0x800E0230 };
            }
            0x800E0230 => {
                cyc += 6;
                p.r[21] = p.r[4].wrapping_add(0x0000009C);
                p.r[17] = p.r[4].wrapping_add(0x0000014C);
                p.r[19] = p.r[4].wrapping_add(0x000006DC);
                p.r[16] = p.r[4].wrapping_add(0x000000D0);
                p.r[20] = p.r[4].wrapping_add(0x000005A4);
                cur_pc = 0x800E025C;
            }
            0x800E0248 => {
                cyc += 5;
                p.r[21] = p.r[4].wrapping_add(0x0000006C);
                p.r[17] = p.r[4].wrapping_add(0x000004FC);
                p.r[19] = p.r[4].wrapping_add(0x0000071C);
                p.r[16] = p.r[4].wrapping_add(0x00000044);
                p.r[20] = p.r[4].wrapping_add(0x000005E4);
                cur_pc = 0x800E025C;
            }
            0x800E025C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E0274;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E0274 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x800E0288 } else { 0x800E0284 };
            }
            0x800E0284 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E0288;
            }
            0x800E0288 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 1024 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E02B8 } else { 0x800E0294 };
            }
            0x800E0294 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000CC));
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[18] = p.r[6].wrapping_sub(p.r[2]);
                cur_pc = 0x800E0354;
            }
            0x800E02B8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 1422 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E02E4 } else { 0x800E02C0 };
            }
            0x800E02C0 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000CC));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[18] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = if b_taken { 0x800E0354 } else { 0x800E02D8 };
            }
            0x800E02D8 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.r[18] = ((p.r[2] as i32) >> 2) as u32;
                cur_pc = 0x800E0354;
            }
            0x800E02E4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E02F8 } else { 0x800E02EC };
            }
            0x800E02EC => {
                cyc += 3;
                p.r[18] = p.r32(p.r[17].wrapping_add(0x000000CC));
                cur_pc = 0x800E0354;
            }
            0x800E02F8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E031C } else { 0x800E0308 };
            }
            0x800E0308 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000CC));
                                p.r[2] = p.r[3] << 1;
                p.r[18] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800E0354;
            }
            0x800E031C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0338 } else { 0x800E032C };
            }
            0x800E032C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000CC));
                p.r[18] = p.r[2] << 1;
                cur_pc = 0x800E0354;
            }
            0x800E0338 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000CC));
                                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[18] = ((p.r[3] as i32) >> 1) as u32;
                cur_pc = 0x800E0354;
            }
            0x800E0354 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E055C; return; }
                cur_pc = 0x800E0364;
            }
            0x800E0364 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E055C } else { 0x800E0374 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0374(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E0374 => {
                cyc += 2;
                p.r[31] = 0x800E037C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E037C => {
                cyc += 9;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x0000002C)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E03A4 } else { 0x800E03A0 };
            }
            0x800E03A0 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800E03A4;
            }
            0x800E03A4 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[2] << 5;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E055C; return; }
                cur_pc = 0x800E03B4;
            }
            0x800E03B4 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000CC));
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = p.lo;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E03E0 } else { 0x800E03DC };
            }
            0x800E03DC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E03E0;
            }
            0x800E03E0 => {
                cyc += 3;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E03F0 } else { 0x800E03EC };
            }
            0x800E03EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E03EC); return;
            }
            0x800E03F0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E0408 } else { 0x800E03FC };
            }
            0x800E03FC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800E0408 } else { 0x800E0404 };
            }
            0x800E0404 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E0404); return;
            }
            0x800E0408 => {
                cyc += 5;
                p.r[17] = p.lo;
                                p.r[2] = if (p.r[18] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_sub(p.r[18]);
                cur_pc = if b_taken { 0x800E0424 } else { 0x800E041C };
            }
            0x800E041C => {
                cyc += 2;
                p.r[17] = p.r[18];
                cur_pc = 0x800E0434;
            }
            0x800E0424 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0434 } else { 0x800E0430 };
            }
            0x800E0430 => {
                cyc += 1;
                p.r[17] = p.r[3];
                cur_pc = 0x800E0434;
            }
            0x800E0434 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000040)) as u32;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000088)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0464 } else { 0x800E0458 };
            }
            0x800E0458 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000040)) as u32;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800E0470;
            }
            0x800E0464 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000088)) as u32;
                                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800E0470;
            }
            0x800E0470 => {
                cyc += 8;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000D0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[16];
                cur_pc = if b_taken { 0x800E04A0 } else { 0x800E0490 };
            }
            0x800E0490 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000D0)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800E04A0;
            }
            0x800E04A0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000118)) as u32;
                p.r[16] = p.r[3];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E04D0 } else { 0x800E04BC };
            }
            0x800E04BC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000118)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800E04D4;
            }
            0x800E04D0 => {
                cyc += 1;
                p.r[2] = p.r[16];
                cur_pc = 0x800E04D4;
            }
            0x800E04D4 => {
                cyc += 2;
                p.r[31] = 0x800E04DC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e04dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E04DC => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E04F4 } else { 0x800E04F0 };
            }
            0x800E04F0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E04F0); return;
            }
            0x800E04F4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E050C } else { 0x800E0500 };
            }
            0x800E0500 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800E050C } else { 0x800E0508 };
            }
            0x800E0508 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E0508); return;
            }
            0x800E050C => {
                cyc += 6;
                p.r[16] = p.lo;
                                p.r[2] = p.r[16].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] << 2;
                cur_pc = if b_taken { 0x800E0554 } else { 0x800E0524 };
            }
            0x800E0524 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x800E0538 } else { 0x800E0534 };
            }
            0x800E0534 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E0534); return;
            }
            0x800E0538 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E0550 } else { 0x800E0544 };
            }
            0x800E0544 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E0550 } else { 0x800E054C };
            }
            0x800E054C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E054C); return;
            }
            0x800E0550 => {
                cyc += 1;
                p.r[17] = p.lo;
                cur_pc = 0x800E0554;
            }
            0x800E0554 => {
                cyc += 2;
                                p.r[18] = p.r[18].wrapping_add(p.r[17]);
                cur_pc = 0x800E055C;
            }
            0x800E055C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E059C } else { 0x800E0570 };
            }
            0x800E0570 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[18]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x800E05C8 } else { 0x800E0594 };
            }
            0x800E0594 => {
                cyc += 2;
                cur_pc = 0x800E05C0;
            }
            0x800E059C => {
                cyc += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x800E05C8 } else { 0x800E05C0 };
            }
            0x800E05C0 => {
                cyc += 2;
                p.r[31] = 0x800E05C8;
                p.r[5] = p.r[21];
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800E05C8 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E05F0 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0x00000001;
                p.r[2] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x800E0628 } else { 0x800E0620 };
            }
            0x800E0620 => {
                cyc += 2;
                p.r[2] = p.r[19].wrapping_add(0x00000234);
                cur_pc = 0x800E062C;
            }
            0x800E0628 => {
                cyc += 1;
                p.r[2] = p.r[19].wrapping_add(0x000000D8);
                cur_pc = 0x800E062C;
            }
            0x800E062C => {
                cyc += 4;
                p.r[17] = 0x00000000;
                p.r[20] = p.r[5] & 0xFF;
                p.r[16] = p.r[2];
                p.r[18] = p.r[16];
                cur_pc = 0x800E063C;
            }
            0x800E063C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = if b_taken { 0x800E0690 } else { 0x800E064C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e064c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E064C => {
                cyc += 4;
                p.r[5] = p.r[19];
                p.r[6] = p.r[20];
                p.r[31] = 0x800E065C;
                p.r[7] = p.r[21];
                p.cycles = cyc; p.pc = 0x800E06CC; return;
            }
            0x800E065C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E067C } else { 0x800E0668 };
            }
            0x800E0668 => {
                cyc += 5;
                p.r[21] = 0x00000000;
                p.w8(p.r[16].wrapping_add(0x0000019E), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x0000019D), 0u32 as u8);
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                cur_pc = 0x800E0694;
            }
            0x800E067C => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x0000019E), 0u32 as u8);
                p.r[4] = p.r[17];
                p.r[5] = p.r[19];
                p.r[31] = 0x800E0690;
                p.r[6] = p.r[20];
                p.cycles = cyc; p.pc = 0x800E0C28; return;
            }
            0x800E0690 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                cur_pc = 0x800E0694;
            }
            0x800E0694 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000020);
                if b_taken { p.cycles = cyc; p.pc = 0x800E063C; return; }
                cur_pc = 0x800E06A4;
            }
            0x800E06A4 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E06CC => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[21] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.r[30] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r[7];
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[4]);
                cur_pc = if b_taken { 0x800E0748 } else { 0x800E0714 };
            }
            0x800E0714 => {
                cyc += 10;
                p.r[20] = p.r[17].wrapping_add(0x0000009C);
                p.r[8] = p.r[17].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[4] = p.r16(p.r[17]) as u32;
                p.r[18] = p.r[17].wrapping_add(0x00000234);
                p.r[19] = p.r[17].wrapping_add(0x000006DC);
                p.r[22] = p.r[17].wrapping_add(0x000007C8);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E073C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800E073C => {
                cyc += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[4] = p.r[17].wrapping_add(0x000000D0);
                cur_pc = 0x800E0778;
            }
            0x800E0748 => {
                cyc += 10;
                p.r[20] = p.r[17].wrapping_add(0x0000006C);
                p.r[18] = p.r[17].wrapping_add(0x000000D8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r[17].wrapping_add(0x000004FC);
                p.r[19] = p.r[17].wrapping_add(0x0000071C);
                p.r[22] = p.r[17].wrapping_add(0x00000808);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E0770;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x800E0770 => {
                cyc += 2;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[4] = p.r[17].wrapping_add(0x00000044);
                cur_pc = 0x800E0778;
            }
            0x800E0778 => {
                cyc += 9;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r[8] << 5;
                p.r[2] = p.r[2].wrapping_add(0x0000001C);
                p.r[16] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E079C;
            }
            0x800E079C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0x00000BBA;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0A98; return; }
                cur_pc = 0x800E07B4;
            }
            0x800E07B4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E082C } else { 0x800E07D0 };
            }
            0x800E07D0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 481 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E082C } else { 0x800E07EC };
            }
            0x800E07EC => {
                cyc += 5;
                p.r[21] = 0x00000001;
                p.w32(p.r[16], 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E0800;
            }
            0x800E0800 => {
                cyc += 9;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[4] = p.r[17];
                p.r[7] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[5] = p.r[30] & 0xFF;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800E0824;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8010AFC8; return;
            }
            0x800E0824 => {
                cyc += 2;
                p.r[2] = p.r[21];
                p.cycles = cyc; p.pc = 0x800E0BF4; return;
            }
            0x800E082C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0x0000029A;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800E08DC; return; }
                cur_pc = 0x800E0844;
            }
            0x800E0844 => {
                cyc += 5;
                p.r[21] = 0x00000001;
                p.w32(p.r[16], 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E0858;
            }
            0x800E0858 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E0868;
            }
            0x800E0868 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E0878;
            }
            0x800E0878 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E08B4 } else { 0x800E0888 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0888(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E0888 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E0898;
            }
            0x800E0898 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E08B4;
            }
            0x800E08B4 => {
                cyc += 7;
                p.w8(p.r[20].wrapping_add(0x0000001A), p.r[21] as u8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.r[5] = 0x00000001;
                p.w16(p.r[8].wrapping_add(0x00000022), 0u32 as u16);
                p.r[31] = 0x800E08D0;
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x800E08D0 => {
                cyc += 3;
                p.w32(p.r[22].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r[21];
                p.cycles = cyc; p.pc = 0x800E0BF4; return;
            }
            0x800E08DC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 694 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0A08; return; }
                cur_pc = 0x800E08F8;
            }
            0x800E08F8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 698 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0A08; return; }
                cur_pc = 0x800E0914;
            }
            0x800E0914 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[21] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF0; return; }
                cur_pc = 0x800E091C;
            }
            0x800E091C => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800E0978 } else { 0x800E0928 };
            }
            0x800E0928 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000019E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000E0;
                cur_pc = if b_taken { 0x800E0968 } else { 0x800E0938 };
            }
            0x800E0938 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000001C2)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000E0;
                cur_pc = if b_taken { 0x800E0968 } else { 0x800E0948 };
            }
            0x800E0948 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000001E6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000E0;
                cur_pc = if b_taken { 0x800E0968 } else { 0x800E0958 };
            }
            0x800E0958 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000020A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x000000E0;
                cur_pc = if b_taken { 0x800E09B8 } else { 0x800E0968 };
            }
            0x800E0968 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800E09C0 } else { 0x800E0970 };
            }
            0x800E0970 => {
                cyc += 2;
                p.r[3] = 0x00000001;
                cur_pc = 0x800E09BC;
            }
            0x800E0978 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000019E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E09B8 } else { 0x800E0988 };
            }
            0x800E0988 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000001C2)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E09B8 } else { 0x800E0998 };
            }
            0x800E0998 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000001E6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E09B8 } else { 0x800E09A8 };
            }
            0x800E09A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000020A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800E09C0 } else { 0x800E09B8 };
            }
            0x800E09B8 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800E09BC;
            }
            0x800E09BC => {
                cyc += 1;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = 0x800E09C0;
            }
            0x800E09C0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E09C8;
            }
            0x800E09C8 => {
                cyc += 7;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[5] = p.r[17];
                p.r[6] = p.r[30] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x800E09E4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFD4A);
                p.cycles = cyc; p.pc = 0x8011566C; return;
            }
            0x800E09E4 => {
                cyc += 2;
                p.r[4] = 0x00000000;
                p.r[3] = p.r[18];
                cur_pc = 0x800E09EC;
            }
            0x800E09EC => {
                cyc += 5;
                p.w8(p.r[3].wrapping_add(0x0000019E), 0u32 as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000024);
                if !b_taken { p.cycles = cyc; p.pc = 0x800E0A00; return; }
                cur_pc = 0x800E09EC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0a00(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E0A00 => {
                cyc += 2;
                p.r[2] = p.r[21];
                p.cycles = cyc; p.pc = 0x800E0BF4; return;
            }
            0x800E0A08 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0x000001F4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800E0A38 } else { 0x800E0A20 };
            }
            0x800E0A20 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0x00000208;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E0A74 } else { 0x800E0A38 };
            }
            0x800E0A38 => {
                cyc += 5;
                p.r[21] = 0x00000001;
                p.w32(p.r[16], 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E0A4C;
            }
            0x800E0A4C => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E0A6C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            0x800E0A6C => {
                cyc += 2;
                p.r[2] = p.r[21];
                p.cycles = cyc; p.pc = 0x800E0BF4; return;
            }
            0x800E0A74 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0x00000E10;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x000000F0;
                cur_pc = if b_taken { 0x800E0AA8 } else { 0x800E0A8C };
            }
            0x800E0A8C => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E0A98;
            }
            0x800E0A98 => {
                cyc += 4;
                p.r[21] = 0x00000001;
                p.w32(p.r[16], 0u32);
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E0BF4; return;
            }
            0x800E0AA8 => {
                cyc += 2;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BF4; return; }
                cur_pc = 0x800E0AB0;
            }
            0x800E0AB0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0B1C } else { 0x800E0AC0 };
            }
            0x800E0AC0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000003C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0B1C } else { 0x800E0AD0 };
            }
            0x800E0AD0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0B1C } else { 0x800E0AE0 };
            }
            0x800E0AE0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000007C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0B1C } else { 0x800E0AF0 };
            }
            0x800E0AF0 => {
                cyc += 2;
                p.r[31] = 0x800E0AF8;
                p.cycles = cyc; p.pc = 0x8011C3EC; return;
            }
            0x800E0AF8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x800E0B10 } else { 0x800E0B04 };
            }
            0x800E0B04 => {
                cyc += 3;
                p.r[5] = p.r[17];
                p.r[31] = 0x800E0B10;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011566C; return;
            }
            0x800E0B10 => {
                cyc += 3;
                p.w32(p.r[16], 0u32);
                p.r[21] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E0BEC; return;
            }
            0x800E0B1C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0B70; return; }
                cur_pc = 0x800E0B2C;
            }
            0x800E0B2C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0B70; return; }
                cur_pc = 0x800E0B3C;
            }
            0x800E0B3C => {
                cyc += 2;
                p.r[31] = 0x800E0B44;
                p.cycles = cyc; p.pc = 0x8011C3EC; return;
            }
            0x800E0B44 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0BEC; return; }
                cur_pc = 0x800E0B50;
            }
            0x800E0B50 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000004;
                p.r[31] = 0x800E0B60;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800E0B60 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[4] = p.r[19].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.cycles = cyc; p.pc = 0x800E0BC0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0b70(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E0B70 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000003C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0BD4 } else { 0x800E0B80 };
            }
            0x800E0B80 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000007C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0BD4 } else { 0x800E0B90 };
            }
            0x800E0B90 => {
                cyc += 2;
                p.r[31] = 0x800E0B98;
                p.cycles = cyc; p.pc = 0x8011C3EC; return;
            }
            0x800E0B98 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800E0BEC } else { 0x800E0BA4 };
            }
            0x800E0BA4 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000004;
                p.r[31] = 0x800E0BB4;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800E0BB4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[4] = p.r[19].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800E0BC0;
            }
            0x800E0BC0 => {
                cyc += 3;
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800E0BCC;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E0BCC => {
                cyc += 2;
                cur_pc = 0x800E0BEC;
            }
            0x800E0BD4 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = 0x00000005;
                let b_taken = p.r[8] != p.r[2];
                cur_pc = if b_taken { 0x800E0BEC } else { 0x800E0BE4 };
            }
            0x800E0BE4 => {
                cyc += 2;
                p.r[21] = 0x00000001;
                p.w32(p.r[16], 0u32);
                cur_pc = 0x800E0BEC;
            }
            0x800E0BEC => {
                cyc += 1;
                p.w16(p.r[18].wrapping_add(0x00000010), 0u32 as u16);
                cur_pc = 0x800E0BF0;
            }
            0x800E0BF0 => {
                cyc += 1;
                p.r[2] = p.r[21];
                cur_pc = 0x800E0BF4;
            }
            0x800E0BF4 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000040));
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E0C28 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF68);
                p.w8(p.r[29].wrapping_add(0x00000038), p.r[6] as u8);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[23]);
                p.r[23] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[19]);
                p.r[19] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000040), 0u32 as u8);
                cur_pc = if b_taken { 0x800E0CE4 } else { 0x800E0C6C };
            }
            0x800E0C6C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[19]) as u32;
                p.r[8] = p.r32(p.r[19].wrapping_add(0x00000090));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[8]);
                p.r[31] = 0x800E0C88;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E0C88 => {
                cyc += 23;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[4]);
                p.r[30] = p.r[19].wrapping_add(0x0000009C);
                p.r[21] = p.r[19].wrapping_add(0x0000014C);
                p.r[16] = p.r[19].wrapping_add(0x00000234);
                p.r[17] = p.r[19].wrapping_add(0x000006DC);
                p.r[22] = p.r[19].wrapping_add(0x000007C8);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), 0u32);
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                cur_pc = 0x800E0D1C;
            }
            0x800E0CE4 => {
                cyc += 14;
                p.r[8] = p.r32(p.r[19].wrapping_add(0x00000030));
                p.r[30] = p.r[19].wrapping_add(0x0000006C);
                p.r[16] = p.r[19].wrapping_add(0x000000D8);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[8]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r32(p.r[19].wrapping_add(0x00000028));
                p.r[21] = p.r[19].wrapping_add(0x000004FC);
                p.r[17] = p.r[19].wrapping_add(0x0000071C);
                p.r[22] = p.r[19].wrapping_add(0x00000808);
                p.w32(p.r[29].wrapping_add(0x00000050), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[2]);
                cur_pc = 0x800E0D1C;
            }
            0x800E0D1C => {
                cyc += 10;
                p.r[2] = p.r[23] << 5;
                p.r[2] = p.r[2].wrapping_add(0x0000001C);
                p.r[20] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = p.r[23] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[23]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(0x0000019C);
                let b_taken = p.r[3] != 0u32;
                p.r[18] = p.r[16].wrapping_add(p.r[2]);
                cur_pc = if b_taken { 0x800E0D4C } else { 0x800E0D44 };
            }
            0x800E0D44 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[20].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x800E0D4C;
            }
            0x800E0D4C => {
                cyc += 4;
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[31] = 0x800E0D5C;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E0D5C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                                let b_taken = (p.r[3] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = if b_taken { 0x800E0DD0 } else { 0x800E0D6C };
            }
            0x800E0D6C => {
                cyc += 21;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000004));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[5] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x0000000C));
                p.r[4] = p.lo;
                                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[5].wrapping_add(p.r[4]);
                p.r[3] = p.lo;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0DD4; return; }
                cur_pc = 0x800E0DC0;
            }
            0x800E0DC0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000C4));
                p.r[8] = 0x00000001;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800E0DD0;
            }
            0x800E0DD0 => {
                cyc += 1;
                p.r[2] = 0x00000005;
                p.cycles = cyc; p.pc = 0x800E0DD4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0dd4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E0DD4 => {
                cyc += 2;
                let b_taken = p.r[23] != p.r[2];
                cur_pc = if b_taken { 0x800E0DEC } else { 0x800E0DDC };
            }
            0x800E0DDC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000C4));
                p.r[2] = 0x00000800;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x800E0DEC;
            }
            0x800E0DEC => {
                cyc += 2;
                p.r[31] = 0x800E0DF4;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E0DF4 => {
                cyc += 9;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[4] as u16);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000C4));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                cur_pc = if b_taken { 0x800E0E20 } else { 0x800E0E18 };
            }
            0x800E0E18 => {
                cyc += 2;
                p.r[2] = p.r[3].wrapping_add(0x00000800);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x800E0E20;
            }
            0x800E0E20 => {
                cyc += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000024);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[31] = 0x800E0E34;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E0E34 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[2] = 0x00000800;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E0E50;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E0E50 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[4] = p.r[18].wrapping_add(0x00000018);
                p.r[5] = p.r[20].wrapping_add(0x00000004);
                p.r[6] = 0x0000000C;
                p.w16(p.r[18].wrapping_add(0x0000000C), p.r[2] as u16);
                p.w8(p.r[18].wrapping_add(0x00000003), p.r[23] as u8);
                p.r[31] = 0x800E0E70;
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800E0E70 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000010));
                                p.w16(p.r[18].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000014));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1560; return; }
                cur_pc = 0x800E0E8C;
            }
            0x800E0E8C => {
                cyc += 7;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000118));
                                p.r[2] = if (p.r[2] as i32) < 6000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1560; return; }
                cur_pc = 0x800E0EA8;
            }
            0x800E0EA8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000118));
                p.r[2] = 0x00000008;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1560; return; }
                cur_pc = 0x800E0EB8;
            }
            0x800E0EB8 => {
                cyc += 6;
                p.w8(p.r[18].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[18], 0u32 as u8);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000014));
                p.r[5] = p.r[29].wrapping_add(0x0000002C);
                p.r[31] = 0x800E0ED0;
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.cycles = cyc; p.pc = 0x8011D1CC; return;
            }
            0x800E0ED0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1014; return; }
                cur_pc = 0x800E0EDC;
            }
            0x800E0EDC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x0000002C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0F5C } else { 0x800E0EEC };
            }
            0x800E0EEC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[31] = 0x800E0EF8;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800E0EF8 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[30].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[16] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0FDC; return; }
                cur_pc = 0x800E0F08;
            }
            0x800E0F08 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0FDC; return; }
                cur_pc = 0x800E0F18;
            }
            0x800E0F18 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E0FDC; return; }
                cur_pc = 0x800E0F28;
            }
            0x800E0F28 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000006FC);
                if b_taken { p.cycles = cyc; p.pc = 0x800E0FDC; return; }
                cur_pc = 0x800E0F38;
            }
            0x800E0F38 => {
                cyc += 6;
                p.r[5] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x000000B6), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x0000016E), 0u32 as u16);
                p.r[31] = 0x800E0F50;
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x800E0F50 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x0000080C), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E0FC4; return;
            }
            0x800E0F5C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[31] = 0x800E0F68;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800E0F68 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[30].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[16] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800E0FDC; return; }
                cur_pc = 0x800E0F78;
            }
            0x800E0F78 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800E0FDC } else { 0x800E0F88 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e0f88(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E0F88 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000086)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E0FDC } else { 0x800E0F98 };
            }
            0x800E0F98 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x0000073C);
                cur_pc = if b_taken { 0x800E0FDC } else { 0x800E0FA8 };
            }
            0x800E0FA8 => {
                cyc += 6;
                p.r[5] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000086), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x0000051E), 0u32 as u16);
                p.r[31] = 0x800E0FC0;
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x800E0FC0 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x0000084C), p.r[2]);
                cur_pc = 0x800E0FC4;
            }
            0x800E0FC4 => {
                cyc += 5;
                p.w8(p.r[30].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E0FDC } else { 0x800E0FD8 };
            }
            0x800E0FD8 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800E0FDC;
            }
            0x800E0FDC => {
                cyc += 12;
                p.r[7] = p.r8(p.r[29].wrapping_add(0x0000002C)) as u32;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[4] = p.r[19];
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[6] = p.r[16];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x800E100C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E184C; return;
            }
            0x800E100C => {
                cyc += 2;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800E1794; return;
            }
            0x800E1014 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000014));
                                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000118));
                p.r[2] = 0x00000064;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x800E103C } else { 0x800E102C };
            }
            0x800E102C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000118));
                p.r[2] = 0x00000065;
                let b_taken = p.r[3] != p.r[2];
                p.r[8] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1558; return; }
                cur_pc = 0x800E103C;
            }
            0x800E103C => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = if (p.r[8] as i32) < 4001 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1558; return; }
                cur_pc = 0x800E1050;
            }
            0x800E1050 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000118));
                p.r[31] = 0x800E105C;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFF9C);
                p.cycles = cyc; p.pc = 0x80117B20; return;
            }
            0x800E105C => {
                cyc += 7;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[4] = p.r[6].wrapping_sub(p.r[4]);
                p.r[31] = 0x800E1078;
                p.r[5] = p.r[3].wrapping_sub(p.r[5]);
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E1078 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000014));
                                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000118));
                p.r[16] = p.r[2];
                p.r[31] = 0x800E1090;
                p.r[4] = p.r[4].wrapping_add(0xFFFFFF9C);
                p.cycles = cyc; p.pc = 0x80117AF0; return;
            }
            0x800E1090 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.r[31] = 0x800E10A4;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E10A4 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[8] == p.r[2];
                p.r[22] = 0x00000019;
                if b_taken { p.cycles = cyc; p.pc = 0x800E14B8; return; }
                cur_pc = 0x800E10B4;
            }
            0x800E10B4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x800E10C8 } else { 0x800E10C4 };
            }
            0x800E10C4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E10C8;
            }
            0x800E10C8 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 341 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800E1248; return; }
                cur_pc = 0x800E10D4;
            }
            0x800E10D4 => {
                cyc += 8;
                p.r[2] = 0x00000001;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[16] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[19] = 0x51EB0000;
                p.r[19] = 0x51EB851F;
                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800E10F4;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E10F4 => {
                cyc += 18;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[22] = 0x00000001;
                cur_pc = if b_taken { 0x800E1184 } else { 0x800E113C };
            }
            0x800E113C => {
                cyc += 2;
                p.r[31] = 0x800E1144;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E1144 => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                cur_pc = 0x800E1184;
            }
            0x800E1184 => {
                cyc += 2;
                p.r[31] = 0x800E118C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e118c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E118C => {
                cyc += 18;
                p.r[3] = 0x300C0000;
                p.r[3] = 0x300C0301;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[5] = ((p.r[8] as i32) >> 7) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[4] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 1;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[3]);
                cur_pc = if b_taken { 0x800E1210 } else { 0x800E11D4 };
            }
            0x800E11D4 => {
                cyc += 15;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = 0x00000001;
                cur_pc = 0x800E13D4;
            }
            0x800E1210 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[17], p.r[3] as u16);
                p.r[2] = 0x00000001;
                cur_pc = 0x800E13D4;
            }
            0x800E1248 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800E13E4 } else { 0x800E1250 };
            }
            0x800E1250 => {
                cyc += 3;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[31] = 0x800E125C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800E125C => {
                cyc += 10;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                p.r[31] = 0x800E1284;
                p.r[22] = 0x00000004;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800E1284 => {
                cyc += 18;
                p.r[3] = 0x300C0000;
                p.r[3] = 0x300C0301;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[5] = ((p.r[8] as i32) >> 7) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[4] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 1;
                p.r[3] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) <= 0;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[3]);
                cur_pc = if b_taken { 0x800E1308 } else { 0x800E12CC };
            }
            0x800E12CC => {
                cyc += 15;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[17], p.r[2] as u16);
                cur_pc = 0x800E1338;
            }
            0x800E1308 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000064)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[17], p.r[3] as u16);
                cur_pc = 0x800E1338;
            }
            0x800E1338 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E1350;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E1350 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x800E1364 } else { 0x800E1360 };
            }
            0x800E1360 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E1364;
            }
            0x800E1364 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 456 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 1479 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800E13BC } else { 0x800E1370 };
            }
            0x800E1370 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E13BC } else { 0x800E1378 };
            }
            0x800E1378 => {
                cyc += 7;
                p.w8(p.r[30].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.w16(p.r[21].wrapping_add(0x00000020), 0u32 as u16);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800E13A4 } else { 0x800E1394 };
            }
            0x800E1394 => {
                cyc += 4;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800E13B8;
            }
            0x800E13A4 => {
                cyc += 5;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800E13B8;
            }
            0x800E13B8 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                cur_pc = 0x800E13BC;
            }
            0x800E13BC => {
                cyc += 5;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[4] = p.r[19];
                p.r[6] = 0x0000000A;
                p.r[31] = 0x800E13D0;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800E13D0 => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x800E13D4;
            }
            0x800E13D4 => {
                cyc += 4;
                p.r[8] = 0x00000001;
                p.w8(p.r[30].wrapping_add(0x00000001), p.r[2] as u8);
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.cycles = cyc; p.pc = 0x800E14B8; return;
            }
            0x800E13E4 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800E13F8 } else { 0x800E13F4 };
            }
            0x800E13F4 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000003);
                cur_pc = 0x800E13F8;
            }
            0x800E13F8 => {
                cyc += 2;
                p.r[31] = 0x800E1400;
                p.r[4] = ((p.r[4] as i32) >> 2) as u32;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1400(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E1400 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E141C } else { 0x800E1418 };
            }
            0x800E1418 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E141C;
            }
            0x800E141C => {
                cyc += 5;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x000000B8));
                p.r[8] = p.lo;
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[3] = p.r[8];
                cur_pc = if b_taken { 0x800E1434 } else { 0x800E1430 };
            }
            0x800E1430 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E1434;
            }
            0x800E1434 => {
                cyc += 5;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E144C } else { 0x800E1448 };
            }
            0x800E1448 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E1448); return;
            }
            0x800E144C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E1464 } else { 0x800E1458 };
            }
            0x800E1458 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E1464 } else { 0x800E1460 };
            }
            0x800E1460 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E1460); return;
            }
            0x800E1464 => {
                cyc += 4;
                p.r[4] = p.lo;
                                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1478 } else { 0x800E1474 };
            }
            0x800E1474 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000FFF);
                cur_pc = 0x800E1478;
            }
            0x800E1478 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[22] = 0x00000002;
                p.r[2] = ((p.r[4] as i32) >> 12) as u32;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                let b_taken = (p.r[3] as i32) <= 0;
                cur_pc = if b_taken { 0x800E149C } else { 0x800E1490 };
            }
            0x800E1490 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_add(0x00000071);
                cur_pc = 0x800E14A8;
            }
            0x800E149C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFF8F);
                cur_pc = 0x800E14A8;
            }
            0x800E14A8 => {
                cyc += 4;
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[2] as u8);
                p.w8(p.r[18], p.r[2] as u8);
                cur_pc = 0x800E14B8;
            }
            0x800E14B8 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x800E14F8 } else { 0x800E14C8 };
            }
            0x800E14C8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[31] = 0x800E14D4;
                p.cycles = cyc; p.pc = 0x8011D280; return;
            }
            0x800E14D4 => {
                cyc += 9;
                p.r[4] = p.r[2];
                p.r[5] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E14F8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x800E14F8 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[8] == p.r[2];
                cur_pc = if b_taken { 0x800E1520 } else { 0x800E1508 };
            }
            0x800E1508 => {
                cyc += 2;
                p.r[31] = 0x800E1510;
                p.cycles = cyc; p.pc = 0x80155370; return;
            }
            0x800E1510 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x5;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800E1794; return; }
                cur_pc = 0x800E1520;
            }
            0x800E1520 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000014));
                                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[2] = 0x00000064;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0x000001FB;
                cur_pc = if b_taken { 0x800E1544 } else { 0x800E1538 };
            }
            0x800E1538 => {
                cyc += 3;
                p.r[4] = 0x000001FA;
                p.r[5] = 0x00000004;
                p.cycles = cyc; p.pc = 0x800E1548; return;
            }
            0x800E1544 => {
                cyc += 1;
                p.r[5] = 0x00000005;
                p.cycles = cyc; p.pc = 0x800E1548; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1548(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E1548 => {
                cyc += 2;
                p.r[31] = 0x800E1550;
                p.r[6] = p.r[22];
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            0x800E1550 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800E1794; return;
            }
            0x800E1558 => {
                cyc += 2;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.cycles = cyc; p.pc = 0x800E1794; return;
            }
            0x800E1560 => {
                cyc += 21;
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[2] as u8);
                p.w8(p.r[18], p.r[2] as u8);
                p.w16(p.r[18].wrapping_add(0x00000004), 0u32 as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000018));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000001C));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E15B8 } else { 0x800E15B4 };
            }
            0x800E15B4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E15B8;
            }
            0x800E15B8 => {
                cyc += 3;
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1794; return; }
                cur_pc = 0x800E15C4;
            }
            0x800E15C4 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800E15D8 } else { 0x800E15D4 };
            }
            0x800E15D4 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000003);
                cur_pc = 0x800E15D8;
            }
            0x800E15D8 => {
                cyc += 2;
                p.r[31] = 0x800E15E0;
                p.r[4] = ((p.r[4] as i32) >> 2) as u32;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800E15E0 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E15FC } else { 0x800E15F8 };
            }
            0x800E15F8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E15FC;
            }
            0x800E15FC => {
                cyc += 5;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x000000B8));
                p.r[8] = p.lo;
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[3] = p.r[8];
                cur_pc = if b_taken { 0x800E1614 } else { 0x800E1610 };
            }
            0x800E1610 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E1614;
            }
            0x800E1614 => {
                cyc += 6;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800E1630 } else { 0x800E162C };
            }
            0x800E162C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E162C); return;
            }
            0x800E1630 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E1648 } else { 0x800E163C };
            }
            0x800E163C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E1648 } else { 0x800E1644 };
            }
            0x800E1644 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E1644); return;
            }
            0x800E1648 => {
                cyc += 4;
                p.r[3] = p.lo;
                                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x800E1660 } else { 0x800E1658 };
            }
            0x800E1658 => {
                cyc += 2;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.r[2] = ((p.r[3] as i32) >> 12) as u32;
                cur_pc = 0x800E1660;
            }
            0x800E1660 => {
                cyc += 20;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r16(p.r[21].wrapping_add(0x0000007A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x3E0F0000;
                p.r[3] = 0x3E0F83E1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 3) as u32;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E16D4 } else { 0x800E16B0 };
            }
            0x800E16B0 => {
                cyc += 9;
                p.r[4] = p.r16(p.r[20].wrapping_add(0x0000001E)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[5] = p.r16(p.r[20].wrapping_add(0x0000001C)) as u32;
                p.r[6] = p.r[16];
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E16D4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            0x800E16D4 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1794; return; }
                cur_pc = 0x800E16DC;
            }
            0x800E16DC => {
                cyc += 13;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000014));
                p.r[5] = p.r16(p.r[20].wrapping_add(0x0000001E)) as u32;
                p.r[6] = p.r16(p.r[20].wrapping_add(0x0000001C)) as u32;
                p.r[7] = p.r[16];
                p.r[2] = p.r[17].wrapping_add(0x00000038);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000118));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800E1710;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1710(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E1710 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800E1728 } else { 0x800E1724 };
            }
            0x800E1724 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                cur_pc = 0x800E1728;
            }
            0x800E1728 => {
                cyc += 4;
                p.r[2] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E1794 } else { 0x800E1738 };
            }
            0x800E1738 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000001E)) as u32;
                p.r[3] = 0x000001F4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800E1794 } else { 0x800E1750 };
            }
            0x800E1750 => {
                cyc += 7;
                p.w16(p.r[18].wrapping_add(0x00000004), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1770 } else { 0x800E176C };
            }
            0x800E176C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                cur_pc = 0x800E1770;
            }
            0x800E1770 => {
                cyc += 9;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w16(p.r[18].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.w16(p.r[18].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[18].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800E1794;
            }
            0x800E1794 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000040)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E17A8 } else { 0x800E17A4 };
            }
            0x800E17A4 => {
                cyc += 1;
                p.w32(p.r[20], 0u32);
                cur_pc = 0x800E17A8;
            }
            0x800E17A8 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[29] = p.r[29].wrapping_add(0x00000098);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E17DC => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000474), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E1824 } else { 0x800E181C };
            }
            0x800E181C => {
                cyc += 2;
                p.r[31] = 0x800E1824;
                p.cycles = cyc; p.pc = 0x800EC890; return;
            }
            0x800E1824 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000041)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000001E;
                cur_pc = if b_taken { 0x800E1838 } else { 0x800E1834 };
            }
            0x800E1834 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000476), p.r[2] as u16);
                cur_pc = 0x800E1838;
            }
            0x800E1838 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800E184C => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFED8);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000140)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000114), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000013C));
                p.w32(p.r[29].wrapping_add(0x00000100), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000110), p.r[20]);
                p.r[20] = p.r[5];
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000124), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000120), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000011C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000118), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000010C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000108), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000104), p.r[17]);
                p.w8(p.r[29].wrapping_add(0x00000070), 0u32 as u8);
                let b_taken = p.r[2] == 0u32;
                p.w16(p.r[29].wrapping_add(0x00000068), p.r[8] as u16);
                cur_pc = if b_taken { 0x800E18D0 } else { 0x800E1898 };
            }
            0x800E1898 => {
                cyc += 14;
                p.r[9] = p.r[16].wrapping_add(0x0000009C);
                p.r[8] = p.r[16].wrapping_add(0x00000234);
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x000000D0), p.r[8]);
                p.r[3] = p.r16(p.r[16]) as u32;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[9] = p.r[16].wrapping_add(0x000005A4);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[9]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[30] = p.r[16].wrapping_add(0x0000014C);
                p.r[23] = p.r[16].wrapping_add(0x000006DC);
                p.r[17] = p.r[16].wrapping_add(0x000007C8);
                p.w32(p.r[29].wrapping_add(0x000000B0), 0u32);
                cur_pc = 0x800E1908;
            }
            0x800E18D0 => {
                cyc += 14;
                p.r[8] = p.r[16].wrapping_add(0x0000006C);
                p.r[30] = p.r[16].wrapping_add(0x000004FC);
                p.r[9] = p.r[16].wrapping_add(0x000000D8);
                p.w32(p.r[29].wrapping_add(0x000000E0), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x000000D0), p.r[9]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[23] = p.r[16].wrapping_add(0x0000071C);
                p.r[8] = p.r[16].wrapping_add(0x000005E4);
                p.r[9] = p.r[16].wrapping_add(0x00000034);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[9]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[17] = 0x00000000;
                cur_pc = 0x800E1908;
            }
            0x800E1908 => {
                cyc += 9;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[2]);
                p.r[2] = p.r[7] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x0000009C);
                cur_pc = if b_taken { 0x800E1980 } else { 0x800E192C };
            }
            0x800E192C => {
                cyc += 13;
                p.r[9] = p.r[6].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x000000E8), p.r[8]);
                p.r[8] = p.r[6].wrapping_add(0x00000234);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[9]);
                p.r[9] = p.r[6].wrapping_add(0x000006DC);
                p.w32(p.r[29].wrapping_add(0x000000D8), p.r[8]);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[9]);
                p.r[2] = p.r16(p.r[6]) as u32;
                p.r[8] = p.r[6].wrapping_add(0x000005A4);
                p.w32(p.r[29].wrapping_add(0x000000F8), p.r[8]);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.w32(p.r[29].wrapping_add(0x000000B8), 0u32);
                cur_pc = 0x800E19B8;
            }
            0x800E1960 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[2] = p.r[5].wrapping_add(0x00000274);
                p.r[18] = p.r[9].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800E1A04; return;
            }
            0x800E1970 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[2] = p.r[5].wrapping_add(0x00000274);
                p.r[19] = p.r[8].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800E1A38; return;
            }
            0x800E1980 => {
                cyc += 14;
                p.r[9] = p.r[6].wrapping_add(0x0000006C);
                p.r[8] = p.r[6].wrapping_add(0x000004FC);
                p.w32(p.r[29].wrapping_add(0x000000E8), p.r[9]);
                p.r[9] = p.r[6].wrapping_add(0x000000D8);
                p.w32(p.r[29].wrapping_add(0x000000C0), p.r[8]);
                p.r[8] = p.r[6].wrapping_add(0x0000071C);
                p.w32(p.r[29].wrapping_add(0x000000D8), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x000000C8), p.r[8]);
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r[6].wrapping_add(0x000005E4);
                p.w32(p.r[29].wrapping_add(0x000000F8), p.r[9]);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000006)) as u32;
                p.r[8] = p.r[6].wrapping_add(0x00000034);
                p.w32(p.r[29].wrapping_add(0x000000B8), p.r[8]);
                cur_pc = 0x800E19B8;
            }
            0x800E19B8 => {
                cyc += 11;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[3]);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[3] = 0x00000000;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D0));
                p.r[5] = 0x00000000;
                p.r[18] = p.r[9].wrapping_add(0x00000328);
                p.cycles = cyc; p.pc = 0x800E19E4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e19e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E19E4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000274)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                if b_taken { p.cycles = cyc; p.pc = 0x800E1960; return; }
                cur_pc = 0x800E19F4;
            }
            0x800E19F4 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x800E19E4 } else { 0x800E1A04 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800E1A04 => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[3] = 0x00000000;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000000D8));
                p.r[5] = 0x00000000;
                p.r[19] = p.r[8].wrapping_add(0x00000328);
                cur_pc = 0x800E1A18;
            }
            0x800E1A18 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000274)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                if b_taken { p.cycles = cyc; p.pc = 0x800E1970; return; }
                cur_pc = 0x800E1A28;
            }
            0x800E1A28 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000024);
                cur_pc = if b_taken { 0x800E1A18 } else { 0x800E1A38 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800E1A38 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[30].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E1AEC } else { 0x800E1A48 };
            }
            0x800E1A48 => {
                cyc += 6;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000E0));
                                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[8] = 0x00000001;
                cur_pc = if b_taken { 0x800E1A68 } else { 0x800E1A60 };
            }
            0x800E1A60 => {
                cyc += 2;
                p.w8(p.r[29].wrapping_add(0x00000070), p.r[8] as u8);
                cur_pc = 0x800E1B08;
            }
            0x800E1A68 => {
                cyc += 3;
                p.r[2] = if p.r[21] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x800E1A84 } else { 0x800E1A74 };
            }
            0x800E1A74 => {
                cyc += 3;
                p.r[2] = 0x00000004;
                let b_taken = p.r[21] != p.r[2];
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800E1A84 } else { 0x800E1A80 };
            }
            0x800E1A80 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800E1A84;
            }
            0x800E1A84 => {
                cyc += 6;
                p.r[2] = p.r[21].wrapping_add(0xFFFFFFFE);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                p.r[4] = p.r[2];
                p.r[2] = p.r[3] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] & 0xFF;
                cur_pc = if b_taken { 0x800E1AB4 } else { 0x800E1A9C };
            }
            0x800E1A9C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800E1AD0 } else { 0x800E1AB0 };
            }
            0x800E1AB0 => {
                cyc += 1;
                p.r[2] = p.r[4] & 0xFF;
                cur_pc = 0x800E1AB4;
            }
            0x800E1AB4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E1B08 } else { 0x800E1ABC };
            }
            0x800E1ABC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1B08 } else { 0x800E1AD0 };
            }
            0x800E1AD0 => {
                cyc += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[16];
                p.r[5] = p.r[20] & 0xFF;
                p.r[31] = 0x800E1AE4;
                p.r[7] = p.r[7] & 0xFF;
                p.cycles = cyc; p.pc = 0x800E6D14; return;
            }
            0x800E1AE4 => {
                cyc += 2;
                p.r[2] = p.r[2] & 0xFF;
                cur_pc = 0x800E1AF8;
            }
            0x800E1AEC => {
                cyc += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000E8));
                                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000015)) as u32;
                cur_pc = 0x800E1AF8;
            }
            0x800E1AF8 => {
                cyc += 3;
                                let b_taken = p.r[2] == 0u32;
                p.r[9] = 0x00000001;
                cur_pc = if b_taken { 0x800E1B08 } else { 0x800E1B04 };
            }
            0x800E1B04 => {
                cyc += 1;
                p.w8(p.r[29].wrapping_add(0x00000070), p.r[9] as u8);
                cur_pc = 0x800E1B08;
            }
            0x800E1B08 => {
                cyc += 2;
                p.r[31] = 0x800E1B10;
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x800E1B10 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x000000C0;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1B9C; return; }
                cur_pc = 0x800E1B18;
            }
            0x800E1B18 => {
                cyc += 2;
                let b_taken = p.r[22] != p.r[2];
                p.r[2] = if p.r[21] < 0x00000002 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800E1B9C } else { 0x800E1B20 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1b20(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E1B20 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x800E1B30 } else { 0x800E1B28 };
            }
            0x800E1B28 => {
                cyc += 2;
                let b_taken = p.r[21] != p.r[2];
                cur_pc = if b_taken { 0x800E1B9C } else { 0x800E1B30 };
            }
            0x800E1B30 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800E1B9C } else { 0x800E1B44 };
            }
            0x800E1B44 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x800E1B9C } else { 0x800E1B4C };
            }
            0x800E1B4C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000048));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E1B9C } else { 0x800E1B5C };
            }
            0x800E1B5C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2]) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E1B9C } else { 0x800E1B6C };
            }
            0x800E1B6C => {
                cyc += 2;
                p.r[31] = 0x800E1B74;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8010EEA8; return;
            }
            0x800E1B74 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000048));
                p.r[3] = 0x00000001;
                p.w8(p.r[2].wrapping_add(0x0000000B), p.r[3] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000048));
                                p.w8(p.r[2], p.r[3] as u8);
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E1B9C } else { 0x800E1B98 };
            }
            0x800E1B98 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000458), p.r[3] as u8);
                cur_pc = 0x800E1B9C;
            }
            0x800E1B9C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800E2D90; return; }
                cur_pc = 0x800E1BAC;
            }
            0x800E1BAC => {
                cyc += 8;
                p.w16(p.r[18].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[19].wrapping_add(0x0000000C), 0u32 as u16);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r32(p.r[30].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1BD0 } else { 0x800E1BCC };
            }
            0x800E1BCC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E1BD0;
            }
            0x800E1BD0 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800E1BE8 } else { 0x800E1BDC };
            }
            0x800E1BDC => {
                cyc += 3;
                p.r[22] = p.r32(p.r[23].wrapping_add(0x000000C4));
                cur_pc = 0x800E1BEC;
            }
            0x800E1BE8 => {
                cyc += 1;
                p.r[22] = p.r32(p.r[23].wrapping_add(0x00000034));
                cur_pc = 0x800E1BEC;
            }
            0x800E1BEC => {
                cyc += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r32(p.r[9].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1C10 } else { 0x800E1C0C };
            }
            0x800E1C0C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E1C10;
            }
            0x800E1C10 => {
                cyc += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800E1C28 } else { 0x800E1C1C };
            }
            0x800E1C1C => {
                cyc += 3;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x000000C4));
                p.r[4] = p.r[29].wrapping_add(0x00000060);
                cur_pc = 0x800E1C30;
            }
            0x800E1C28 => {
                cyc += 2;
                p.r[21] = p.r32(p.r[8].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000060);
                cur_pc = 0x800E1C30;
            }
            0x800E1C30 => {
                cyc += 3;
                p.r[2] = p.r[22].wrapping_sub(p.r[21]);
                p.r[31] = 0x800E1C3C;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800E1C3C => {
                cyc += 12;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[5] = p.r16(p.r[23].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r16(p.r[9].wrapping_add(0x00000018)) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[3] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000001A)) as u32;
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1C70 } else { 0x800E1C6C };
            }
            0x800E1C6C => {
                cyc += 1;
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                cur_pc = 0x800E1C70;
            }
            0x800E1C70 => {
                cyc += 8;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x0000001C)) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800E1C94 } else { 0x800E1C90 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1c90(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E1C90 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E1C94;
            }
            0x800E1C94 => {
                cyc += 9;
                p.r[4] = p.r16(p.r[9].wrapping_add(0x0000001C)) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1CBC } else { 0x800E1CB8 };
            }
            0x800E1CB8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E1CBC;
            }
            0x800E1CBC => {
                cyc += 2;
                p.r[31] = 0x800E1CC4;
                p.r[17] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800E1CC4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[23].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800E1CDC } else { 0x800E1CCC };
            }
            0x800E1CCC => {
                cyc += 2;
                p.r[31] = 0x800E1CD4;
                p.r[4] = p.r[23].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800E1CD4 => {
                cyc += 2;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFC18);
                cur_pc = 0x800E1CE8;
            }
            0x800E1CDC => {
                cyc += 2;
                p.r[31] = 0x800E1CE4;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800E1CE4 => {
                cyc += 1;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFC18);
                cur_pc = 0x800E1CE8;
            }
            0x800E1CE8 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x000003E8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E1D40 } else { 0x800E1CF4 };
            }
            0x800E1CF4 => {
                cyc += 2;
                p.r[31] = 0x800E1CFC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E1CFC => {
                cyc += 2;
                p.r[31] = 0x800E1D04;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800E1D04 => {
                cyc += 15;
                p.r[4] = 0x10620000;
                p.r[4] = 0x10624DD3;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 4;
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0x00000005;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[7] = ((p.r[8] as i32) >> 7) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000033);
                cur_pc = 0x800E1D60;
            }
            0x800E1D40 => {
                cyc += 2;
                p.r[31] = 0x800E1D48;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E1D48 => {
                cyc += 2;
                p.r[31] = 0x800E1D50;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800E1D50 => {
                cyc += 4;
                p.r[4] = 0x00000005;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                cur_pc = 0x800E1D60;
            }
            0x800E1D60 => {
                cyc += 2;
                p.r[31] = 0x800E1D68;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800E1D68 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 1000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E1DC4 } else { 0x800E1D74 };
            }
            0x800E1D74 => {
                cyc += 2;
                p.r[31] = 0x800E1D7C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E1D7C => {
                cyc += 2;
                p.r[31] = 0x800E1D84;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800E1D84 => {
                cyc += 16;
                p.r[4] = 0x10620000;
                p.r[4] = 0x10624DD3;
                p.r[3] = p.r[17] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = 0x00000003;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[7] = ((p.r[9] as i32) >> 6) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[3]);
                p.r[7] = p.r[7].wrapping_add(0x00000032);
                p.cycles = cyc; p.pc = 0x800E1DE4; return;
            }
            0x800E1DC4 => {
                cyc += 2;
                p.r[31] = 0x800E1DCC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800E1DCC => {
                cyc += 2;
                p.r[31] = 0x800E1DD4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800E1DD4 => {
                cyc += 4;
                p.r[4] = 0x00000003;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800E1DE4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1de4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E1DE4 => {
                cyc += 2;
                p.r[31] = 0x800E1DEC;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800E1DEC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[31] = 0x800E1DFC;
                p.cycles = cyc; p.pc = 0x8011EB78; return;
            }
            0x800E1DFC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[31] = 0x800E1E0C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011EB78; return;
            }
            0x800E1E0C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                                let b_taken = p.r[3] != 0u32;
                p.r[17] = p.r[2];
                cur_pc = if b_taken { 0x800E1E24 } else { 0x800E1E1C };
            }
            0x800E1E1C => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x800E1E24;
            }
            0x800E1E24 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[31] = 0x800E1E34;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E1E34 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[17]);
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[31] = 0x800E1E44;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800E1E44 => {
                cyc += 16;
                p.r[5] = p.r[2];
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[16] as u16);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[5] as u16);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000090)) as u32;
                                p.w16(p.r[19].wrapping_add(0x00000014), p.r[8] as u16);
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000098)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000014), p.r[9] as u16);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000068)) as u32;
                                p.r[2] = p.r[8] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[4] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800E1F04 } else { 0x800E1E84 };
            }
            0x800E1E84 => {
                cyc += 7;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C8));
                p.r[3] = p.r16(p.r[23].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1EA4 } else { 0x800E1EA0 };
            }
            0x800E1EA0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E1EA4;
            }
            0x800E1EA4 => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800E1EB8 } else { 0x800E1EB4 };
            }
            0x800E1EB4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E1EB8;
            }
            0x800E1EB8 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E1EE0 } else { 0x800E1EC4 };
            }
            0x800E1EC4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x800E1EE0 } else { 0x800E1EDC };
            }
            0x800E1EDC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E1EE0;
            }
            0x800E1EE0 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x800E1EEC } else { 0x800E1EE8 };
            }
            0x800E1EE8 => {
                cyc += 1;
                p.r[2] = p.r[3].wrapping_add(0x0000001F);
                cur_pc = 0x800E1EEC;
            }
            0x800E1EEC => {
                cyc += 4;
                p.r[3] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800E1F00 } else { 0x800E1EFC };
            }
            0x800E1EFC => {
                cyc += 1;
                p.w16(p.r[29].wrapping_add(0x00000068), p.r[3] as u16);
                cur_pc = 0x800E1F00;
            }
            0x800E1F00 => {
                cyc += 1;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000068)) as u32;
                cur_pc = 0x800E1F04;
            }
            0x800E1F04 => {
                cyc += 19;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x0000007A)) as u32;
                p.r[3] = p.r16(p.r[30].wrapping_add(0x0000007A)) as u32;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000000C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[9].wrapping_add(0x0000007A)) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_div(p.r[4], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800E1F54 } else { 0x800E1F50 };
            }
            0x800E1F50 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E1F50); return;
            }
            0x800E1F54 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800E1F6C; return; }
                cur_pc = 0x800E1F60;
            }
            0x800E1F60 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x800E1F6C } else { 0x800E1F68 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e1f68(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800E1F68 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E1F68); return;
            }
            0x800E1F6C => {
                cyc += 9;
                p.r[20] = p.lo;
                p.r[21] = p.r[21].wrapping_sub(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[21]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[22] = p.r[22].wrapping_sub(p.r[16]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[22]);
                p.r[2] = 0x00000064;
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[3] = p.r[8];
                cur_pc = if b_taken { 0x800E1F94 } else { 0x800E1F90 };
            }
            0x800E1F90 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800E1F94;
            }
            0x800E1F94 => {
                cyc += 3;
                p.r[21] = p.r[2].wrapping_sub(p.r[20]);
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[2] = p.r[22];
                cur_pc = if b_taken { 0x800E1FA4 } else { 0x800E1FA0 };
            }
            0x800E1FA0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800E1FA4;
            }
            0x800E1FA4 => {
                cyc += 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                p.w8(p.r[29].wrapping_add(0x00000078), p.r[2] as u8);
                p.r[2] = if (p.r[21] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] << 1;
                cur_pc = if b_taken { 0x800E1FFC } else { 0x800E1FB8 };
            }
            0x800E1FB8 => {
                cyc += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[21]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[20]);
                let b_taken = p.r[20] != 0u32;
                cur_pc = if b_taken { 0x800E1FD8 } else { 0x800E1FD4 };
            }
            0x800E1FD4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E1FD4); return;
            }
            0x800E1FD8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[20] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800E1FF0 } else { 0x800E1FE4 };
            }
            0x800E1FE4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800E1FF0 } else { 0x800E1FEC };
            }
            0x800E1FEC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800E1FEC); return;
            }
            0x800E1FF0 => {
                cyc += 3;
                p.r[21] = p.lo;
                p.r[20] = 0x00000064;
                p.cycles = cyc; p.pc = 0x800E2040; return;
            }
            0x800E1FFC => {
                cyc += 8;
                p.r[2] = p.r[20] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.op_div(p.r[2], p.r[21]);
                let b_taken = p.r[21] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800E2020 } else { 0x800E201C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

