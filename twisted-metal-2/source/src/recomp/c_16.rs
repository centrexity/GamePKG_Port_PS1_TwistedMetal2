// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800ECFC0 {
        if v_pc < 0x800EC6F4 {
            if v_pc >= 0x800EC024 && v_pc <= 0x800EC1EC { f_800ec024(p); return; }
            if v_pc >= 0x800EC1FC && v_pc <= 0x800EC338 { f_800ec1fc(p); return; }
            if v_pc >= 0x800EC340 && v_pc <= 0x800EC4DC { f_800ec340(p); return; }
            if v_pc >= 0x800EC4E8 && v_pc <= 0x800EC6E4 { f_800ec4e8(p); return; }
        } else {
            if v_pc >= 0x800EC6F4 && v_pc <= 0x800EC878 { f_800ec6f4(p); return; }
            if v_pc >= 0x800EC890 && v_pc <= 0x800ECA88 { f_800ec890(p); return; }
            if v_pc >= 0x800ECA98 && v_pc <= 0x800ECC18 { f_800eca98(p); return; }
            if v_pc >= 0x800ECC28 && v_pc <= 0x800ECE0C { f_800ecc28(p); return; }
            if v_pc >= 0x800ECE20 && v_pc <= 0x800ECFB4 { f_800ece20(p); return; }
        }
    } else {
        if v_pc < 0x800ED89C {
            if v_pc >= 0x800ECFC0 && v_pc <= 0x800ED1EC { f_800ecfc0(p); return; }
            if v_pc >= 0x800ED1F4 && v_pc <= 0x800ED3D4 { f_800ed1f4(p); return; }
            if v_pc >= 0x800ED3E0 && v_pc <= 0x800ED500 { f_800ed3e0(p); return; }
            if v_pc >= 0x800ED508 && v_pc <= 0x800ED6B0 { f_800ed508(p); return; }
            if v_pc >= 0x800ED6B8 && v_pc <= 0x800ED894 { f_800ed6b8(p); return; }
        } else {
            if v_pc >= 0x800ED89C && v_pc <= 0x800EDA34 { f_800ed89c(p); return; }
            if v_pc >= 0x800EDA40 && v_pc <= 0x800EDB90 { f_800eda40(p); return; }
            if v_pc >= 0x800EDBA8 && v_pc <= 0x800EDD98 { f_800edba8(p); return; }
            if v_pc >= 0x800EDDB0 && v_pc <= 0x800EDF58 { f_800eddb0(p); return; }
            if v_pc >= 0x800EDF60 && v_pc <= 0x800EDFFC { f_800edf60(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800ec024(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EC024 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2].wrapping_add(0x000006DC);
                cur_pc = if b_taken { 0x800EC038 } else { 0x800EC034 };
            }
            0x800EC034 => {
                cyc += 1;
                p.r[16] = p.r[2].wrapping_add(0x0000071C);
                cur_pc = 0x800EC038;
            }
            0x800EC038 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EC050;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EC050 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EC160 } else { 0x800EC060 };
            }
            0x800EC060 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EC074 } else { 0x800EC070 };
            }
            0x800EC070 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EC074;
            }
            0x800EC074 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC0A8 } else { 0x800EC080 };
            }
            0x800EC080 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800EC0A8 } else { 0x800EC094 };
            }
            0x800EC094 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800EC164;
            }
            0x800EC0A8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800EC160 } else { 0x800EC0BC };
            }
            0x800EC0BC => {
                cyc += 6;
                p.r[16] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[18] = 0x51EB0000;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800EC0D8 } else { 0x800EC0D4 };
            }
            0x800EC0D4 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800EC0D8;
            }
            0x800EC0D8 => {
                cyc += 2;
                p.r[31] = 0x800EC0E0;
                p.r[18] = p.r[18] | 0x851F;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EC0E0 => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[18]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x800EC160 } else { 0x800EC120 };
            }
            0x800EC120 => {
                cyc += 2;
                p.r[31] = 0x800EC128;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EC128 => {
                cyc += 14;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[18]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                cur_pc = 0x800EC164;
            }
            0x800EC160 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005C0));
                cur_pc = 0x800EC164;
            }
            0x800EC164 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EC180 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000054)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800EC1B4 } else { 0x800EC1A4 };
            }
            0x800EC1A4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000077)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800EC1B4;
            }
            0x800EC1B4 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000053)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800EC1D8 } else { 0x800EC1C8 };
            }
            0x800EC1C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000077)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800EC1D8;
            }
            0x800EC1D8 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000053)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800EC1FC; return; }
                cur_pc = 0x800EC1EC;
            }
            0x800EC1EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000054)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EC200 } else { 0x800EC1FC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec1fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EC1FC => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800EC200;
            }
            0x800EC200 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000072), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000057)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800EC224 } else { 0x800EC214 };
            }
            0x800EC214 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC228 } else { 0x800EC224 };
            }
            0x800EC224 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800EC228;
            }
            0x800EC228 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000057), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000056)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800EC25C } else { 0x800EC23C };
            }
            0x800EC23C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EC25C } else { 0x800EC24C };
            }
            0x800EC24C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000007E)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800EC25C;
            }
            0x800EC25C => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000056), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000052)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800EC290 } else { 0x800EC270 };
            }
            0x800EC270 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EC290 } else { 0x800EC280 };
            }
            0x800EC280 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000007E)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800EC290;
            }
            0x800EC290 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000052), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000089)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC2AC } else { 0x800EC2A4 };
            }
            0x800EC2A4 => {
                cyc += 2;
                p.w8(p.r[16].wrapping_add(0x00000056), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000047), 0u32 as u8);
                cur_pc = 0x800EC2AC;
            }
            0x800EC2AC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000047)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0x00000001;
                cur_pc = if b_taken { 0x800EC2E4 } else { 0x800EC2BC };
            }
            0x800EC2BC => {
                cyc += 2;
                p.r[31] = 0x800EC2C4;
                p.r[17] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x800EC2C4 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EC2E8 } else { 0x800EC2CC };
            }
            0x800EC2CC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005C4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.r[17] = p.r[3];
                cur_pc = 0x800EC2E4;
            }
            0x800EC2E4 => {
                cyc += 1;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = 0x800EC2E8;
            }
            0x800EC2E8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EC364; return; }
                cur_pc = 0x800EC2F0;
            }
            0x800EC2F0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800EC2FC;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800EC2FC => {
                cyc += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000054E)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[2];
                cur_pc = if b_taken { 0x800EC320 } else { 0x800EC31C };
            }
            0x800EC31C => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000003);
                cur_pc = 0x800EC320;
            }
            0x800EC320 => {
                cyc += 4;
                p.r[2] = ((p.r[4] as i32) >> 2) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EC338 } else { 0x800EC330 };
            }
            0x800EC330 => {
                cyc += 2;
                p.r[17] = 0x00000000;
                p.r[2] = 0x00000000;
                cur_pc = 0x800EC338;
            }
            0x800EC338 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EC364 } else { 0x800EC340 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec340(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EC340 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000088)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EC38C } else { 0x800EC350 };
            }
            0x800EC350 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000088), p.r[2] as u8);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                cur_pc = 0x800EC384;
            }
            0x800EC364 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000088)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC38C } else { 0x800EC374 };
            }
            0x800EC374 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000088), 0u32 as u8);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x800EC384;
            }
            0x800EC384 => {
                cyc += 2;
                p.r[31] = 0x800EC38C;
                p.r[4] = p.r[4].wrapping_add(0x00000006);
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x800EC38C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EC3A4 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EC3CC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800EC3CC => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[17] = p.r[2].wrapping_add(0x000006DC);
                cur_pc = if b_taken { 0x800EC3E0 } else { 0x800EC3DC };
            }
            0x800EC3DC => {
                cyc += 1;
                p.r[17] = p.r[2].wrapping_add(0x0000071C);
                cur_pc = 0x800EC3E0;
            }
            0x800EC3E0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000077)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EC428 } else { 0x800EC3F0 };
            }
            0x800EC3F0 => {
                cyc += 8;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[5].wrapping_sub(p.r[4]);
                cur_pc = if b_taken { 0x800EC414 } else { 0x800EC410 };
            }
            0x800EC410 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800EC414;
            }
            0x800EC414 => {
                cyc += 2;
                p.r[31] = 0x800EC41C;
                p.r[5] = p.r[3];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800EC41C => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[31] = 0x800EC428;
                p.r[4] = p.r[16].wrapping_add(0x00000022);
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800EC428 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000020), p.r[2] as u16);
                p.r[31] = 0x800EC444;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800EC444 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF800);
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[31] = 0x800EC464;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800EC464 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EC480 } else { 0x800EC47C };
            }
            0x800EC47C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EC480;
            }
            0x800EC480 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1537 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EC498 } else { 0x800EC48C };
            }
            0x800EC48C => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000000D4), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EC4EC; return;
            }
            0x800EC498 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 513 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800EC4C0 } else { 0x800EC4B4 };
            }
            0x800EC4B4 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000000D4), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EC4EC; return;
            }
            0x800EC4C0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x800EC4E8; return; }
                cur_pc = 0x800EC4DC;
            }
            0x800EC4DC => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000000D4), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EC4EC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec4e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EC4E8 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x000000D4), 0u32);
                cur_pc = 0x800EC4EC;
            }
            0x800EC4EC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EC504 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x800EC534 } else { 0x800EC528 };
            }
            0x800EC528 => {
                cyc += 3;
                p.r[2] = 0x0000001E;
                p.w16(p.r[16].wrapping_add(0x00000476), p.r[2] as u16);
                p.w8(p.r[16].wrapping_add(0x00000041), 0u32 as u8);
                cur_pc = 0x800EC534;
            }
            0x800EC534 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800EC540;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EB5F4; return;
            }
            0x800EC540 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000079)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC5F4 } else { 0x800EC550 };
            }
            0x800EC550 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EC570 } else { 0x800EC560 };
            }
            0x800EC560 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EC878; return; }
                cur_pc = 0x800EC570;
            }
            0x800EC570 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800EC5B4 } else { 0x800EC584 };
            }
            0x800EC584 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005C8));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800EC5DC } else { 0x800EC5AC };
            }
            0x800EC5AC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800EC878; return;
            }
            0x800EC5B4 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005C8));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800EC878; return; }
                cur_pc = 0x800EC5DC;
            }
            0x800EC5DC => {
                cyc += 4;
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.r[4] = p.r[16].wrapping_add(0x0000071C);
                p.r[31] = 0x800EC5EC;
                p.r[5] = p.r[16].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800EC5EC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800EC878; return;
            }
            0x800EC5F4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000041)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC6E4 } else { 0x800EC604 };
            }
            0x800EC604 => {
                cyc += 2;
                p.r[31] = 0x800EC60C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EC60C => {
                cyc += 7;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000476)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000071C);
                p.r[5] = p.r[16].wrapping_add(0x0000006C);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000476), p.r[3] as u16);
                p.r[31] = 0x800EC628;
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800EC628 => {
                cyc += 2;
                p.r[31] = 0x800EC630;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EC630 => {
                cyc += 21;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[6] = 0x0000005F;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[7] = p.hi;
                p.r[5] = ((p.r[7] as i32) >> 5) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EC684;
                p.r[5] = p.r[5] << 5;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800EC684 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[31] = 0x800EC694;
                p.cycles = cyc; p.pc = 0x800E89E8; return;
            }
            0x800EC694 => {
                cyc += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000048E)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0x0000005F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EC6AC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800EC6AC => {
                cyc += 8;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000476)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 31 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EC878; return; }
                cur_pc = 0x800EC6CC;
            }
            0x800EC6CC => {
                cyc += 6;
                p.w8(p.r[16].wrapping_add(0x00000453), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000041), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000476), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800EC878; return;
            }
            0x800EC6E4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000059C));
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EC70C } else { 0x800EC6F4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec6f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EC6F4 => {
                cyc += 2;
                p.r[31] = 0x800EC6FC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EC6FC => {
                cyc += 4;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000000DE)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x000000DE), p.r[3] as u16);
                cur_pc = 0x800EC70C;
            }
            0x800EC70C => {
                cyc += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0x0000005F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EC724;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800EC724 => {
                cyc += 8;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000DE)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 31 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC76C } else { 0x800EC744 };
            }
            0x800EC744 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA60)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC82C } else { 0x800EC76C };
            }
            0x800EC76C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC82C } else { 0x800EC77C };
            }
            0x800EC77C => {
                cyc += 2;
                p.r[31] = 0x800EC784;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F02D0; return;
            }
            0x800EC784 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EC79C } else { 0x800EC790 };
            }
            0x800EC790 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000005C8));
                cur_pc = 0x800EC7B8;
            }
            0x800EC79C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005C8));
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[3] = p.r[7].wrapping_sub(p.r[2]);
                cur_pc = 0x800EC7B8;
            }
            0x800EC7B8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800EC7FC } else { 0x800EC7CC };
            }
            0x800EC7CC => {
                cyc += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EC834 } else { 0x800EC7F0 };
            }
            0x800EC7F0 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = 0x800EC834;
            }
            0x800EC7FC => {
                cyc += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EC834 } else { 0x800EC820 };
            }
            0x800EC820 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = 0x800EC834;
            }
            0x800EC82C => {
                cyc += 2;
                p.r[17] = 0x00000001;
                p.r[2] = 0x00000001;
                cur_pc = 0x800EC834;
            }
            0x800EC834 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x0000071C);
                cur_pc = if b_taken { 0x800EC878 } else { 0x800EC83C };
            }
            0x800EC83C => {
                cyc += 2;
                p.r[31] = 0x800EC844;
                p.r[5] = p.r[16].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800EC844 => {
                cyc += 2;
                p.r[31] = 0x800EC84C;
                p.r[4] = p.r[16].wrapping_add(0x000000D8);
                p.cycles = cyc; p.pc = 0x800E4D54; return;
            }
            0x800EC84C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EC868 } else { 0x800EC85C };
            }
            0x800EC85C => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000041), p.r[2] as u8);
                cur_pc = 0x800EC870;
            }
            0x800EC868 => {
                cyc += 2;
                p.w8(p.r[16].wrapping_add(0x00000041), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000453), 0u32 as u8);
                cur_pc = 0x800EC870;
            }
            0x800EC870 => {
                cyc += 2;
                p.r[31] = 0x800EC878;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800E9578; return;
            }
            0x800EC878 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ec890(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EC890 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x0000003D), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EC8A0 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x800EC8C0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800EC8C0 => {
                cyc += 2;
                p.r[31] = 0x800EC8C8;
                p.r[17] = p.r[2].wrapping_add(0x000006FC);
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x800EC8C8 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800EC8E8 } else { 0x800EC8D4 };
            }
            0x800EC8D4 => {
                cyc += 2;
                p.r[31] = 0x800EC8DC;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800EC8DC => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EC904 } else { 0x800EC8E8 };
            }
            0x800EC8E8 => {
                cyc += 3;
                p.w8(p.r[16], 0u32 as u8);
                p.r[31] = 0x800EC8F4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011C98C; return;
            }
            0x800EC8F4 => {
                cyc += 2;
                p.r[31] = 0x800EC8FC;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800EC8FC => {
                cyc += 2;
                cur_pc = 0x800EC91C;
            }
            0x800EC904 => {
                cyc += 4;
                p.w8(p.r[16], p.r[2] as u8);
                p.r[4] = p.r[17];
                p.r[31] = 0x800EC914;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x8011C8E4; return;
            }
            0x800EC914 => {
                cyc += 2;
                p.r[31] = 0x800EC91C;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800EC91C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EC938 => {
                cyc += 21;
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000010), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000F), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000012), 0u32 as u8);
                p.w8(p.r[4], 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000019), p.r[2] as u8);
                p.w8(p.r[4].wrapping_add(0x00000017), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000018), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001B), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001C), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000005), 0u32 as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EC98C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EC994 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[5];
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800EC9EC } else { 0x800EC9D0 };
            }
            0x800EC9D0 => {
                cyc += 7;
                p.r[18] = p.r[21].wrapping_add(0x000006DC);
                p.r[22] = p.r[21].wrapping_add(0x0000014C);
                p.r[19] = p.r[21].wrapping_add(0x0000009C);
                p.r[17] = p.r[21].wrapping_add(0x000005A4);
                p.r[20] = p.r[21].wrapping_add(0x00000234);
                p.r[30] = p.r[21].wrapping_add(0x000000D0);
                cur_pc = 0x800ECA04;
            }
            0x800EC9EC => {
                cyc += 6;
                p.r[18] = p.r[21].wrapping_add(0x0000071C);
                p.r[22] = p.r[21].wrapping_add(0x000004FC);
                p.r[19] = p.r[21].wrapping_add(0x0000006C);
                p.r[17] = p.r[21].wrapping_add(0x000005E4);
                p.r[20] = p.r[21].wrapping_add(0x000000D8);
                p.r[30] = p.r[21].wrapping_add(0x00000044);
                cur_pc = 0x800ECA04;
            }
            0x800ECA04 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[16] = p.r[17].wrapping_add(0x00000018);
                p.r[31] = 0x800ECA14;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EDBA8; return;
            }
            0x800ECA14 => {
                cyc += 7;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[6] = p.r[16];
                p.r[7] = p.r[2] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECA30;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EE3A4; return;
            }
            0x800ECA30 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[16] = p.r[17].wrapping_add(0x00000060);
                p.r[31] = 0x800ECA40;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EDBA8; return;
            }
            0x800ECA40 => {
                cyc += 7;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[6] = p.r[16];
                p.r[7] = p.r[2] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECA5C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EE3A4; return;
            }
            0x800ECA5C => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[16] = p.r[17].wrapping_add(0x000000A8);
                p.r[31] = 0x800ECA6C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EDBA8; return;
            }
            0x800ECA6C => {
                cyc += 7;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[6] = p.r[16];
                p.r[7] = p.r[2] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECA88;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EE3A4; return;
            }
            0x800ECA88 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.r[16] = p.r[17].wrapping_add(0x000000F0);
                p.r[31] = 0x800ECA98;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EDBA8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eca98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ECA98 => {
                cyc += 7;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[6] = p.r[16];
                p.r[7] = p.r[2] & 0xFF;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECAB4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EE3A4; return;
            }
            0x800ECAB4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800ECAF4 } else { 0x800ECAC4 };
            }
            0x800ECAC4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ECAF4 } else { 0x800ECAD4 };
            }
            0x800ECAD4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ECAF4 } else { 0x800ECAE4 };
            }
            0x800ECAE4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECAF8 } else { 0x800ECAF4 };
            }
            0x800ECAF4 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800ECAF8;
            }
            0x800ECAF8 => {
                cyc += 5;
                p.w8(p.r[19].wrapping_add(0x0000000B), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800ECB3C } else { 0x800ECB0C };
            }
            0x800ECB0C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECB3C } else { 0x800ECB1C };
            }
            0x800ECB1C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECB3C } else { 0x800ECB2C };
            }
            0x800ECB2C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800ECB3C;
            }
            0x800ECB3C => {
                cyc += 5;
                p.w8(p.r[19].wrapping_add(0x0000000C), p.r[3] as u8);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800ECB88 } else { 0x800ECB50 };
            }
            0x800ECB50 => {
                cyc += 7;
                p.w8(p.r[19].wrapping_add(0x0000001B), p.r[2] as u8);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800ECB70 } else { 0x800ECB6C };
            }
            0x800ECB6C => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800ECB70;
            }
            0x800ECB70 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECB88 } else { 0x800ECB84 };
            }
            0x800ECB84 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000002), p.r[4] as u16);
                cur_pc = 0x800ECB88;
            }
            0x800ECB88 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800ECBA4 } else { 0x800ECB98 };
            }
            0x800ECB98 => {
                cyc += 2;
                p.r[31] = 0x800ECBA0;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800ECBA0 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x800ECBA4;
            }
            0x800ECBA4 => {
                cyc += 5;
                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800ECC08 } else { 0x800ECBB8 };
            }
            0x800ECBB8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000019)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000001;
                cur_pc = if b_taken { 0x800ECBE8 } else { 0x800ECBC8 };
            }
            0x800ECBC8 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000084)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECC08 } else { 0x800ECBE8 };
            }
            0x800ECBE8 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000002E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x800ECC08;
            }
            0x800ECC08 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ECC98; return; }
                cur_pc = 0x800ECC18;
            }
            0x800ECC18 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000061)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000001;
                p.cycles = cyc; p.pc = if b_taken { 0x800ECC48 } else { 0x800ECC28 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ecc28(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ECC28 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000084)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECC98 } else { 0x800ECC48 };
            }
            0x800ECC48 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800ECC78 } else { 0x800ECC5C };
            }
            0x800ECC5C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000076)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800ECC98 } else { 0x800ECC78 };
            }
            0x800ECC78 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000006A)) as u32;
                                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000076)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x800ECC98;
            }
            0x800ECC98 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECD28 } else { 0x800ECCA8 };
            }
            0x800ECCA8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000A9)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000001;
                cur_pc = if b_taken { 0x800ECCD8 } else { 0x800ECCB8 };
            }
            0x800ECCB8 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000CC)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECD28 } else { 0x800ECCD8 };
            }
            0x800ECCD8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800ECD08 } else { 0x800ECCEC };
            }
            0x800ECCEC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BE)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800ECD28 } else { 0x800ECD08 };
            }
            0x800ECD08 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B2)) as u32;
                                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000BE)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x800ECD28;
            }
            0x800ECD28 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x800ECDBC } else { 0x800ECD38 };
            }
            0x800ECD38 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F1)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000001;
                cur_pc = if b_taken { 0x800ECD68 } else { 0x800ECD48 };
            }
            0x800ECD48 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000114)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x800ECDBC } else { 0x800ECD68 };
            }
            0x800ECD68 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17]) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                cur_pc = if b_taken { 0x800ECD98 } else { 0x800ECD7C };
            }
            0x800ECD7C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000106)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = if b_taken { 0x800ECDBC } else { 0x800ECD98 };
            }
            0x800ECD98 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000FA)) as u32;
                                p.w16(p.r[17], p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000106)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[16] & 0xFF;
                cur_pc = 0x800ECDBC;
            }
            0x800ECDBC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECDDC } else { 0x800ECDC4 };
            }
            0x800ECDC4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000000E;
                cur_pc = if b_taken { 0x800ECE0C } else { 0x800ECDD4 };
            }
            0x800ECDD4 => {
                cyc += 2;
                cur_pc = 0x800ECE08;
            }
            0x800ECDDC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[21];
                cur_pc = if b_taken { 0x800ECE0C } else { 0x800ECDEC };
            }
            0x800ECDEC => {
                cyc += 6;
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000001;
                p.r[2] = p.r[23] & 0xFF;
                p.r[31] = 0x800ECE04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E4D8C; return;
            }
            0x800ECE04 => {
                cyc += 1;
                p.r[2] = 0x00000027;
                cur_pc = 0x800ECE08;
            }
            0x800ECE08 => {
                cyc += 1;
                p.w16(p.r[20].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x800ECE0C;
            }
            0x800ECE0C => {
                cyc += 5;
                p.w8(p.r[19].wrapping_add(0x0000000A), p.r[16] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x800ECE50 } else { 0x800ECE20 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ece20(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ECE20 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000068)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ECE50 } else { 0x800ECE30 };
            }
            0x800ECE30 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ECE50 } else { 0x800ECE40 };
            }
            0x800ECE40 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F8)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ECE54 } else { 0x800ECE50 };
            }
            0x800ECE50 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800ECE54;
            }
            0x800ECE54 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0x00000000;
                cur_pc = if b_taken { 0x800ECE94 } else { 0x800ECE64 };
            }
            0x800ECE64 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000068)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800ECE98 } else { 0x800ECE74 };
            }
            0x800ECE74 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B0)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800ECE98 } else { 0x800ECE84 };
            }
            0x800ECE84 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000F8)) as u32;
                                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.r[20] = p.r[2];
                cur_pc = 0x800ECE94;
            }
            0x800ECE94 => {
                cyc += 1;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = 0x800ECE98;
            }
            0x800ECE98 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED018; return; }
                cur_pc = 0x800ECEA0;
            }
            0x800ECEA0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ECED0 } else { 0x800ECEB0 };
            }
            0x800ECEB0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000025)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800ECED0 } else { 0x800ECEC0 };
            }
            0x800ECEC0 => {
                cyc += 4;
                p.w16(p.r[18].wrapping_add(0x0000000A), 0u32 as u16);
                p.w8(p.r[19].wrapping_add(0x00000025), p.r[2] as u8);
                p.r[2] = p.r[23] & 0xFF;
                p.cycles = cyc; p.pc = 0x800ED020; return;
            }
            0x800ECED0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000025)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED020; return; }
                cur_pc = 0x800ECEE0;
            }
            0x800ECEE0 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000026)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECEF4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80118EFC; return;
            }
            0x800ECEF4 => {
                cyc += 21;
                p.r[4] = p.r[2];
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[4]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000026)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECF48;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80118F18; return;
            }
            0x800ECF48 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000034), p.r[3]);
                p.r[2] = p.r8(p.r[30].wrapping_add(0x00000013)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x800ECF78 } else { 0x800ECF68 };
            }
            0x800ECF68 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0xFFFFFFFE;
                cur_pc = if b_taken { 0x800ECF84 } else { 0x800ECF70 };
            }
            0x800ECF70 => {
                cyc += 2;
                p.r[16] = 0x00000002;
                cur_pc = 0x800ECF84;
            }
            0x800ECF78 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800ECF84 } else { 0x800ECF80 };
            }
            0x800ECF80 => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x800ECF84;
            }
            0x800ECF84 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000026)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ECF98;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80117B20; return;
            }
            0x800ECF98 => {
                cyc += 7;
                p.r[4] = p.r[2];
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800ECFC0; return; }
                cur_pc = 0x800ECFB4;
            }
            0x800ECFB4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.cycles = cyc; p.pc = 0x800ECFCC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ecfc0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ECFC0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                cur_pc = 0x800ECFCC;
            }
            0x800ECFCC => {
                cyc += 7;
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800ED000 } else { 0x800ECFE8 };
            }
            0x800ECFE8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = 0x800ED020;
            }
            0x800ED000 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = 0x800ED020;
            }
            0x800ED018 => {
                cyc += 2;
                p.w8(p.r[19].wrapping_add(0x00000025), 0u32 as u8);
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = 0x800ED020;
            }
            0x800ED020 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[21];
                cur_pc = if b_taken { 0x800ED0EC } else { 0x800ED028 };
            }
            0x800ED028 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800ED03C } else { 0x800ED038 };
            }
            0x800ED038 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800ED03C;
            }
            0x800ED03C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 57 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ED0EC } else { 0x800ED048 };
            }
            0x800ED048 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ED0EC } else { 0x800ED058 };
            }
            0x800ED058 => {
                cyc += 24;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000060)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0x300C0000;
                p.r[3] = 0x300C0301;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 6) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.op_mult(p.r[4], p.r[3]);
                p.r[3] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800ED0BC } else { 0x800ED0B8 };
            }
            0x800ED0B8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800ED0B8); return;
            }
            0x800ED0BC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800ED0D4 } else { 0x800ED0C8 };
            }
            0x800ED0C8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800ED0D4 } else { 0x800ED0D0 };
            }
            0x800ED0D0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800ED0D0); return;
            }
            0x800ED0D4 => {
                cyc += 6;
                p.r[3] = p.lo;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[4] = p.r[21];
                cur_pc = 0x800ED0EC;
            }
            0x800ED0EC => {
                cyc += 2;
                p.r[31] = 0x800ED0F4;
                p.r[5] = p.r[23] & 0xFF;
                p.cycles = cyc; p.pc = 0x800ED128; return;
            }
            0x800ED0F4 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800ED128 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r[5];
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                cur_pc = if b_taken { 0x800ED1AC } else { 0x800ED164 };
            }
            0x800ED164 => {
                cyc += 14;
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000090));
                p.r[22] = p.r[18].wrapping_add(0x000006DC);
                p.r[21] = p.r[18].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[6]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000001F4));
                p.r[4] = p.r16(p.r[18]) as u32;
                p.r[19] = p.r[18].wrapping_add(0x0000009C);
                p.r[16] = p.r[18].wrapping_add(0x000005A4);
                p.r[6] = p.r[18].wrapping_add(0x000007C8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                p.r[30] = p.r[2];
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ED19C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x800ED19C => {
                cyc += 4;
                p.r[20] = p.r[2];
                p.r[17] = p.r32(p.r[18].wrapping_add(0x000000CC));
                p.cycles = cyc; p.pc = 0x800ED1FC; return;
            }
            0x800ED1AC => {
                cyc += 11;
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[22] = p.r[18].wrapping_add(0x0000071C);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[6]);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[21] = p.r[18].wrapping_add(0x000004FC);
                p.r[19] = p.r[18].wrapping_add(0x0000006C);
                p.r[6] = p.r[18].wrapping_add(0x00000808);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[6]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800ED1D8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x800ED1D8 => {
                cyc += 5;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[20] = p.r[2];
                p.r[2] = 0x000000E0;
                let b_taken = p.r[6] != p.r[2];
                p.r[16] = p.r[18].wrapping_add(0x000005E4);
                if b_taken { p.cycles = cyc; p.pc = 0x800ED1F4; return; }
                cur_pc = 0x800ED1EC;
            }
            0x800ED1EC => {
                cyc += 2;
                p.r[30] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800ED1F8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed1f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ED1F4 => {
                cyc += 1;
                p.r[30] = p.r8(p.r[18].wrapping_add(0x0000003A)) as u32;
                cur_pc = 0x800ED1F8;
            }
            0x800ED1F8 => {
                cyc += 1;
                p.r[17] = p.r32(p.r[18].wrapping_add(0x00000098));
                cur_pc = 0x800ED1FC;
            }
            0x800ED1FC => {
                cyc += 2;
                p.r[31] = 0x800ED204;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800ED204 => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800ED2A4 } else { 0x800ED210 };
            }
            0x800ED210 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[3] = 0x00000007;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800ED240 } else { 0x800ED228 };
            }
            0x800ED228 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800ED284 } else { 0x800ED240 };
            }
            0x800ED240 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000023)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800ED268 } else { 0x800ED250 };
            }
            0x800ED250 => {
                cyc += 6;
                p.w8(p.r[19].wrapping_add(0x00000023), p.r[2] as u8);
                p.r[5] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800ED268;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80119174; return;
            }
            0x800ED268 => {
                cyc += 2;
                p.r[31] = 0x800ED270;
                p.r[4] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80153E3C; return;
            }
            0x800ED270 => {
                cyc += 5;
                p.w32(p.r[20].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x00000064;
                p.w16(p.r[21].wrapping_add(0x00000022), p.r[2] as u16);
                cur_pc = 0x800ED2A4;
            }
            0x800ED284 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000023)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x800ED2A4 } else { 0x800ED294 };
            }
            0x800ED294 => {
                cyc += 3;
                p.w8(p.r[19].wrapping_add(0x00000023), 0u32 as u8);
                p.r[31] = 0x800ED2A0;
                p.cycles = cyc; p.pc = 0x80153E3C; return;
            }
            0x800ED2A0 => {
                cyc += 1;
                p.w32(p.r[20].wrapping_add(0x00000004), p.r[2]);
                cur_pc = 0x800ED2A4;
            }
            0x800ED2A4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED89C; return; }
                cur_pc = 0x800ED2B4;
            }
            0x800ED2B4 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000070)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800ED89C; return; }
                cur_pc = 0x800ED2D4;
            }
            0x800ED2D4 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000B8)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800ED89C; return; }
                cur_pc = 0x800ED2F4;
            }
            0x800ED2F4 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000100)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800ED89C; return; }
                cur_pc = 0x800ED314;
            }
            0x800ED314 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                p.r[20] = p.r[2] & 0xFF;
                p.r[2] = 0x00000004;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = p.r[20].wrapping_add(0xFFFFFFFD);
                if b_taken { p.cycles = cyc; p.pc = 0x800ED3FC; return; }
                cur_pc = 0x800ED344;
            }
            0x800ED344 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                let b_taken = p.r[2] == p.r[20];
                cur_pc = if b_taken { 0x800ED378 } else { 0x800ED36C };
            }
            0x800ED36C => {
                cyc += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x800ED3E0; return;
            }
            0x800ED378 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                let b_taken = p.r[2] == p.r[20];
                cur_pc = if b_taken { 0x800ED3AC } else { 0x800ED3A0 };
            }
            0x800ED3A0 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000B8)) as u32;
                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x800ED3E0; return;
            }
            0x800ED3AC => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                let b_taken = p.r[2] == p.r[20];
                p.r[2] = p.r[20].wrapping_add(0xFFFFFFFD);
                if b_taken { p.cycles = cyc; p.pc = 0x800ED3FC; return; }
                cur_pc = 0x800ED3D4;
            }
            0x800ED3D4 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x800ED3E0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed3e0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ED3E0 => {
                cyc += 7;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                p.r[20] = p.r[2] & 0xFF;
                p.r[2] = p.r[20].wrapping_add(0xFFFFFFFD);
                cur_pc = 0x800ED3FC;
            }
            0x800ED3FC => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ED438 } else { 0x800ED408 };
            }
            0x800ED408 => {
                cyc += 3;
                p.w8(p.r[19].wrapping_add(0x00000021), 0u32 as u8);
                let b_taken = p.r[17] == 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x800ED43C } else { 0x800ED414 };
            }
            0x800ED414 => {
                cyc += 4;
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ED430 } else { 0x800ED424 };
            }
            0x800ED424 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x000000CC), 0u32);
                p.r[17] = 0x00000000;
                cur_pc = 0x800ED438;
            }
            0x800ED430 => {
                cyc += 2;
                p.w32(p.r[18].wrapping_add(0x00000098), 0u32);
                p.r[17] = 0x00000000;
                cur_pc = 0x800ED438;
            }
            0x800ED438 => {
                cyc += 1;
                p.r[2] = 0x00000004;
                cur_pc = 0x800ED43C;
            }
            0x800ED43C => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800ED44C } else { 0x800ED444 };
            }
            0x800ED444 => {
                cyc += 2;
                p.w8(p.r[19].wrapping_add(0x00000024), 0u32 as u8);
                p.r[2] = 0x00000002;
                cur_pc = 0x800ED44C;
            }
            0x800ED44C => {
                cyc += 2;
                let b_taken = p.r[20] == p.r[2];
                cur_pc = if b_taken { 0x800ED460 } else { 0x800ED454 };
            }
            0x800ED454 => {
                cyc += 3;
                p.w8(p.r[19].wrapping_add(0x00000022), 0u32 as u8);
                p.r[2] = p.r[20].wrapping_add(0xFFFFFFFD);
                p.cycles = cyc; p.pc = 0x800ED580; return;
            }
            0x800ED460 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED574; return; }
                cur_pc = 0x800ED47C;
            }
            0x800ED47C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ED4BC } else { 0x800ED48C };
            }
            0x800ED48C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800ED4AC } else { 0x800ED49C };
            }
            0x800ED49C => {
                cyc += 2;
                p.r[31] = 0x800ED4A4;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x8011930C; return;
            }
            0x800ED4A4 => {
                cyc += 2;
                p.w8(p.r[21].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = 0x00000001;
                cur_pc = 0x800ED4AC;
            }
            0x800ED4AC => {
                cyc += 4;
                p.w8(p.r[19].wrapping_add(0x00000022), p.r[2] as u8);
                p.w16(p.r[21].wrapping_add(0x00000022), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800ED508; return;
            }
            0x800ED4BC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED508; return; }
                cur_pc = 0x800ED4CC;
            }
            0x800ED4CC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000BC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800ED4E8 } else { 0x800ED4E4 };
            }
            0x800ED4E4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800ED4E8;
            }
            0x800ED4E8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800ED4FC } else { 0x800ED4F4 };
            }
            0x800ED4F4 => {
                cyc += 2;
                p.r[5] = 0x00000001;
                cur_pc = 0x800ED500;
            }
            0x800ED4FC => {
                cyc += 1;
                p.r[5] = 0x00000002;
                cur_pc = 0x800ED500;
            }
            0x800ED500 => {
                cyc += 2;
                p.r[31] = 0x800ED508;
                p.cycles = cyc; p.pc = 0x800ED920; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed508(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ED508 => {
                cyc += 2;
                p.r[31] = 0x800ED510;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800ED510 => {
                cyc += 11;
                p.r[3] = p.r8(p.r[21].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[21].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 61 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED8EC; return; }
                cur_pc = 0x800ED53C;
            }
            0x800ED53C => {
                cyc += 4;
                p.w8(p.r[21].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED8EC; return; }
                cur_pc = 0x800ED54C;
            }
            0x800ED54C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED8EC; return; }
                cur_pc = 0x800ED55C;
            }
            0x800ED55C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFD);
                p.w32(p.r[21].wrapping_add(0x000000A4), p.r[2]);
                p.cycles = cyc; p.pc = 0x800ED8EC; return;
            }
            0x800ED574 => {
                cyc += 3;
                p.w8(p.r[21].wrapping_add(0x00000006), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800ED8EC; return;
            }
            0x800ED580 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED8EC; return; }
                cur_pc = 0x800ED58C;
            }
            0x800ED58C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ED604 } else { 0x800ED59C };
            }
            0x800ED59C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800ED68C } else { 0x800ED5AC };
            }
            0x800ED5AC => {
                cyc += 5;
                p.r[5] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800ED5C0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80119174; return;
            }
            0x800ED5C0 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.w8(p.r[19].wrapping_add(0x00000021), p.r[2] as u8);
                p.w8(p.r[21].wrapping_add(0x00000006), 0u32 as u8);
                p.r[31] = 0x800ED5D4;
                p.cycles = cyc; p.pc = 0x801195C0; return;
            }
            0x800ED5D4 => {
                cyc += 4;
                p.r[17] = p.r[2];
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ED5F8 } else { 0x800ED5E4 };
            }
            0x800ED5E4 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x800ED68C } else { 0x800ED5EC };
            }
            0x800ED5EC => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x000000CC), p.r[17]);
                cur_pc = 0x800ED68C;
            }
            0x800ED5F8 => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x00000098), p.r[17]);
                cur_pc = 0x800ED68C;
            }
            0x800ED604 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x800ED68C } else { 0x800ED60C };
            }
            0x800ED60C => {
                cyc += 18;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000020));
                                p.w32(p.r[17].wrapping_add(0x000000A8), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000024));
                                p.w32(p.r[17].wrapping_add(0x000000AC), p.r[2]);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF0);
                p.w32(p.r[17].wrapping_add(0x000000B0), p.r[2]);
                p.w16(p.r[17].wrapping_add(0x000000A0), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x000000A2), 0u32 as u16);
                p.r[2] = p.r32(p.r[22].wrapping_add(0x00000034));
                p.r[4] = p.r[17].wrapping_add(0x000000A0);
                p.r[5] = p.r[17].wrapping_add(0x00000080);
                p.w16(p.r[17].wrapping_add(0x000000A4), p.r[2] as u16);
                p.r[31] = 0x800ED654;
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x800ED654 => {
                cyc += 6;
                p.r[2] = 0x00000001;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x800ED68C } else { 0x800ED66C };
            }
            0x800ED66C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ED684 } else { 0x800ED674 };
            }
            0x800ED674 => {
                cyc += 4;
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[18].wrapping_add(0x000000CC), 0u32);
                cur_pc = 0x800ED68C;
            }
            0x800ED684 => {
                cyc += 2;
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[18].wrapping_add(0x00000098), 0u32);
                cur_pc = 0x800ED68C;
            }
            0x800ED68C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800ED6B0 } else { 0x800ED69C };
            }
            0x800ED69C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED6B8; return; }
                cur_pc = 0x800ED6B0;
            }
            0x800ED6B0 => {
                cyc += 2;
                p.r[3] = 0x00000001;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800ED6B8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed6b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ED6B8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x800ED70C } else { 0x800ED6C0 };
            }
            0x800ED6C0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x800ED70C } else { 0x800ED6D4 };
            }
            0x800ED6D4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000118)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000004;
                cur_pc = if b_taken { 0x800ED70C } else { 0x800ED6E8 };
            }
            0x800ED6E8 => {
                cyc += 7;
                p.w8(p.r[19].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ED708 } else { 0x800ED704 };
            }
            0x800ED704 => {
                cyc += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800ED708;
            }
            0x800ED708 => {
                cyc += 1;
                p.r[2] = 0x00000004;
                cur_pc = 0x800ED70C;
            }
            0x800ED70C => {
                cyc += 2;
                let b_taken = p.r[20] != p.r[2];
                cur_pc = if b_taken { 0x800ED76C } else { 0x800ED714 };
            }
            0x800ED714 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800ED76C } else { 0x800ED724 };
            }
            0x800ED724 => {
                cyc += 4;
                p.w8(p.r[19].wrapping_add(0x00000024), p.r[2] as u8);
                p.w8(p.r[19].wrapping_add(0x0000001F), p.r[2] as u8);
                p.r[31] = 0x800ED734;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800ED734 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x800ED750 } else { 0x800ED740 };
            }
            0x800ED740 => {
                cyc += 4;
                p.w16(p.r[16].wrapping_add(0x0000002E), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000076), 0u32 as u16);
                cur_pc = 0x800ED758;
            }
            0x800ED750 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x0000002E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000076), p.r[2] as u16);
                cur_pc = 0x800ED758;
            }
            0x800ED758 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.w16(p.r[16].wrapping_add(0x000000BE), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000106), 0u32 as u16);
                p.r[31] = 0x800ED76C;
                p.cycles = cyc; p.pc = 0x80114E88; return;
            }
            0x800ED76C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800ED8EC; return; }
                cur_pc = 0x800ED77C;
            }
            0x800ED77C => {
                cyc += 3;
                p.w8(p.r[19].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[31] = 0x800ED788;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800ED788 => {
                cyc += 46;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[21].wrapping_add(0x000000A4), p.r[3]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[22].wrapping_add(0x0000000A), p.r[3] as u16);
                p.r[2] = p.r16(p.r[22]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[22], p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.w16(p.r[16].wrapping_add(0x0000002E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.w16(p.r[16].wrapping_add(0x00000076), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000BE)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.w16(p.r[16].wrapping_add(0x000000BE), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000106)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.w16(p.r[16].wrapping_add(0x00000106), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ED858 } else { 0x800ED840 };
            }
            0x800ED840 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x0000002E), p.r[2] as u16);
                cur_pc = 0x800ED868;
            }
            0x800ED858 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x00000076), p.r[2] as u16);
                cur_pc = 0x800ED868;
            }
            0x800ED868 => {
                cyc += 2;
                p.r[31] = 0x800ED870;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800ED870 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800ED88C } else { 0x800ED87C };
            }
            0x800ED87C => {
                cyc += 2;
                p.r[31] = 0x800ED884;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800ED920; return;
            }
            0x800ED884 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800ED8EC; return;
            }
            0x800ED88C => {
                cyc += 2;
                p.r[31] = 0x800ED894;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800ED920; return;
            }
            0x800ED894 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800ED8EC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed89c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800ED89C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ED8B8 } else { 0x800ED8AC };
            }
            0x800ED8AC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800ED8B8;
                p.cycles = cyc; p.pc = 0x80114E10; return;
            }
            0x800ED8B8 => {
                cyc += 5;
                p.w8(p.r[19].wrapping_add(0x00000021), 0u32 as u8);
                p.w8(p.r[19].wrapping_add(0x00000024), 0u32 as u8);
                p.w8(p.r[19].wrapping_add(0x00000022), 0u32 as u8);
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x800ED8EC } else { 0x800ED8CC };
            }
            0x800ED8CC => {
                cyc += 4;
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800ED8E8 } else { 0x800ED8DC };
            }
            0x800ED8DC => {
                cyc += 3;
                p.w32(p.r[18].wrapping_add(0x000000CC), 0u32);
                cur_pc = 0x800ED8EC;
            }
            0x800ED8E8 => {
                cyc += 1;
                p.w32(p.r[18].wrapping_add(0x00000098), 0u32);
                cur_pc = 0x800ED8EC;
            }
            0x800ED8EC => {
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
            0x800ED920 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800ED93C;
                p.r[17] = p.r[5];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800ED93C => {
                cyc += 11;
                p.r[3] = 0x66660000;
                p.r[3] = 0x66666667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800EDB90; return; }
                cur_pc = 0x800ED968;
            }
            0x800ED968 => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800ED9F8 } else { 0x800ED970 };
            }
            0x800ED970 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x00000054);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800ED984;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800ED984 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800ED990;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011244C; return;
            }
            0x800ED990 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000009C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800ED9A4;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800ED9A4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800ED9B0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011244C; return;
            }
            0x800ED9B0 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000E4);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800ED9C4;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800ED9C4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800ED9D0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011244C; return;
            }
            0x800ED9D0 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000012C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800ED9E4;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800ED9E4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800ED9F0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011244C; return;
            }
            0x800ED9F0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800EDB90; return;
            }
            0x800ED9F8 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x800EDA88; return; }
                cur_pc = 0x800EDA00;
            }
            0x800EDA00 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x00000054);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDA14;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDA14 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDA20;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801124BC; return;
            }
            0x800EDA20 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000009C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDA34;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDA34 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDA40;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801124BC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eda40(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EDA40 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000E4);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDA54;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDA54 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDA60;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801124BC; return;
            }
            0x800EDA60 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000012C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDA74;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDA74 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDA80;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801124BC; return;
            }
            0x800EDA80 => {
                cyc += 2;
                cur_pc = 0x800EDB90;
            }
            0x800EDA88 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x00000054);
                cur_pc = if b_taken { 0x800EDB14 } else { 0x800EDA90 };
            }
            0x800EDA90 => {
                cyc += 4;
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDAA0;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDAA0 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDAAC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112528; return;
            }
            0x800EDAAC => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000009C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDAC0;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDAC0 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDACC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112528; return;
            }
            0x800EDACC => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000E4);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDAE0;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDAE0 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDAEC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112528; return;
            }
            0x800EDAEC => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000012C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDB00;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDB00 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDB0C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112528; return;
            }
            0x800EDB0C => {
                cyc += 2;
                cur_pc = 0x800EDB90;
            }
            0x800EDB14 => {
                cyc += 4;
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDB24;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDB24 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDB30;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x800EDB30 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000009C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDB44;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDB44 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDB50;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x800EDB50 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000E4);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDB64;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDB64 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDB70;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x800EDB70 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000012C);
                p.r[5] = 0x00000555;
                p.r[6] = 0x00000555;
                p.r[31] = 0x800EDB84;
                p.r[7] = 0x00000555;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800EDB84 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800EDB90;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112594; return;
            }
            0x800EDB90 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800edba8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EDBA8 => {
                cyc += 32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r8(p.r[17]) as u32;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[19] = 0x00000000;
                p.r[2] = p.r[2] << 16;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[5] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[21] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = if 0u32 < p.r[4] { 1 } else { 0 };
                p.r[18] = p.r[2] & 0xFF;
                p.r[16] = p.r[5];
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[22] = p.r[4];
                cur_pc = if b_taken { 0x800EDC58 } else { 0x800EDC28 };
            }
            0x800EDC28 => {
                cyc += 4;
                p.r[4] = p.r[20];
                p.r[5] = p.r[17];
                p.r[31] = 0x800EDC38;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EE5F0; return;
            }
            0x800EDC38 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EDC48 } else { 0x800EDC44 };
            }
            0x800EDC44 => {
                cyc += 1;
                p.r[19] = 0x00000001;
                cur_pc = 0x800EDC48;
            }
            0x800EDC48 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EDC28 } else { 0x800EDC58 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800EDC58 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EDC6C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011ECF4; return;
            }
            0x800EDC6C => {
                cyc += 4;
                p.r[5] = p.r[2];
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                let b_taken = (p.r[5] as i32) <= 0;
                p.r[2] = p.r[19] & 0xFF;
                cur_pc = if b_taken { 0x800EDCF8 } else { 0x800EDC7C };
            }
            0x800EDC7C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x602B3];
                                p.r[18] = p.r[2];
                p.r[16] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = if (p.r[16] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] & 0xFF;
                cur_pc = if b_taken { 0x800EDCF8 } else { 0x800EDC9C };
            }
            0x800EDC9C => {
                cyc += 1;
                p.r[4] = p.r[20];
                cur_pc = 0x800EDCA0;
            }
            0x800EDCA0 => {
                cyc += 3;
                p.r[5] = p.r[17];
                p.r[31] = 0x800EDCAC;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EE5F0; return;
            }
            0x800EDCAC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EDCE4 } else { 0x800EDCB8 };
            }
            0x800EDCB8 => {
                cyc += 11;
                p.r[19] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000008), p.r[19] as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x602B3];
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x800EDCE4;
            }
            0x800EDCE4 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[20];
                cur_pc = if b_taken { 0x800EDCA0 } else { 0x800EDCF4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800EDCF4 => {
                cyc += 1;
                p.r[2] = p.r[19] & 0xFF;
                cur_pc = 0x800EDCF8;
            }
            0x800EDCF8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[22] & 0xFF;
                cur_pc = if b_taken { 0x800EDD2C } else { 0x800EDD00 };
            }
            0x800EDD00 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EDD14 } else { 0x800EDD10 };
            }
            0x800EDD10 => {
                cyc += 1;
                p.r[19] = 0x00000001;
                cur_pc = 0x800EDD14;
            }
            0x800EDD14 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000026)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r[19] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[22] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800EDDE0; return; }
                cur_pc = 0x800EDD2C;
            }
            0x800EDD2C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800EDDE8; return; }
                cur_pc = 0x800EDD34;
            }
            0x800EDD34 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[4] = 0x00000001;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w8(p.r[17], p.r[4] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EDE9C; return; }
                cur_pc = 0x800EDD60;
            }
            0x800EDD60 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EDD84 } else { 0x800EDD70 };
            }
            0x800EDD70 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[4] as u8);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                cur_pc = 0x800EDD84;
            }
            0x800EDD84 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.w16(p.r[17].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x800EDD98;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EDD98 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0xFFFFFFE0;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EDDB4 } else { 0x800EDDB0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eddb0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EDDB0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EDDB0); return;
            }
            0x800EDDB4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EDDCC } else { 0x800EDDC0 };
            }
            0x800EDDC0 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EDDCC } else { 0x800EDDC8 };
            }
            0x800EDDC8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EDDC8); return;
            }
            0x800EDDCC => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[3] as u16);
                cur_pc = 0x800EDE9C;
            }
            0x800EDDE0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] & 0xFF;
                cur_pc = if b_taken { 0x800EDEA0 } else { 0x800EDDE8 };
            }
            0x800EDDE8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EDE30 } else { 0x800EDDF0 };
            }
            0x800EDDF0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EDE9C } else { 0x800EDE00 };
            }
            0x800EDE00 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EDE9C } else { 0x800EDE28 };
            }
            0x800EDE28 => {
                cyc += 2;
                cur_pc = 0x800EDE78;
            }
            0x800EDE30 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[21] == p.r[2];
                p.r[2] = p.r[19];
                cur_pc = if b_taken { 0x800EDEA4 } else { 0x800EDE48 };
            }
            0x800EDE48 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800EDE9C } else { 0x800EDE64 };
            }
            0x800EDE64 => {
                cyc += 2;
                p.r[31] = 0x800EDE6C;
                p.r[5] = p.r[21];
                p.cycles = cyc; p.pc = 0x800EDED0; return;
            }
            0x800EDE6C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EDE9C } else { 0x800EDE78 };
            }
            0x800EDE78 => {
                cyc += 9;
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[4] = p.r[20];
                p.r[5] = p.r[17];
                p.r[6] = p.r[21];
                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[31] = 0x800EDE9C;
                p.cycles = cyc; p.pc = 0x800EE038; return;
            }
            0x800EDE9C => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000028), 0u32 as u16);
                cur_pc = 0x800EDEA0;
            }
            0x800EDEA0 => {
                cyc += 1;
                p.r[2] = p.r[19];
                cur_pc = 0x800EDEA4;
            }
            0x800EDEA4 => {
                cyc += 11;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EDED0 => {
                cyc += 12;
                p.r[8] = 0x00000001;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[5] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[7] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[7]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000418)) as u32;
                p.r[2] = 0x00000002;
                p.r[3] = p.r[3] << 16;
                let b_taken = p.r[6] != p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800EDF54 } else { 0x800EDF00 };
            }
            0x800EDF00 => {
                cyc += 9;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000418)) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.r[2] = p.r[8] & 0xFF;
                cur_pc = if b_taken { 0x800EDF58 } else { 0x800EDF24 };
            }
            0x800EDF24 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[7]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000419)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] & 0xFF;
                cur_pc = if b_taken { 0x800EDF58 } else { 0x800EDF3C };
            }
            0x800EDF3C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000419)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[8] = p.r[2];
                cur_pc = 0x800EDF54;
            }
            0x800EDF54 => {
                cyc += 1;
                p.r[2] = p.r[8] & 0xFF;
                cur_pc = 0x800EDF58;
            }
            0x800EDF58 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EE030 } else { 0x800EDF60 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800edf60(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EDF60 => {
                cyc += 12;
                p.r[2] = p.r[5] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[4] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00000424)) as i16 as i32) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000426)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EE030; return; }
                cur_pc = 0x800EDF90;
            }
            0x800EDF90 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000428)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EE030; return; }
                cur_pc = 0x800EDFA8;
            }
            0x800EDFA8 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000042A)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EE030; return; }
                cur_pc = 0x800EDFC0;
            }
            0x800EDFC0 => {
                cyc += 9;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000424)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EE030; return; }
                cur_pc = 0x800EDFE4;
            }
            0x800EDFE4 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000426)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EE030; return; }
                cur_pc = 0x800EDFFC;
            }
            0x800EDFFC => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000428)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x800EE030 } else { 0x800EE014 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

