// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8013471C {
        if v_pc >= 0x801339B0 && v_pc <= 0x80133AB8 { f_801339b0(p); return; }
        if v_pc >= 0x80133AD8 && v_pc <= 0x80133CA4 { f_80133ad8(p); return; }
        if v_pc >= 0x80133CAC && v_pc <= 0x80133E2C { f_80133cac(p); return; }
        if v_pc >= 0x80133E38 && v_pc <= 0x80133F74 { f_80133e38(p); return; }
        if v_pc >= 0x80133F80 && v_pc <= 0x801340B0 { f_80133f80(p); return; }
        if v_pc >= 0x801340C8 && v_pc <= 0x80134328 { f_801340c8(p); return; }
        if v_pc >= 0x80134348 && v_pc <= 0x80134520 { f_80134348(p); return; }
        if v_pc >= 0x8013452C && v_pc <= 0x80134700 { f_8013452c(p); return; }
    } else {
        if v_pc >= 0x8013471C && v_pc <= 0x80134918 { f_8013471c(p); return; }
        if v_pc >= 0x80134934 && v_pc <= 0x80134B34 { f_80134934(p); return; }
        if v_pc >= 0x80134B4C && v_pc <= 0x80134D48 { f_80134b4c(p); return; }
        if v_pc >= 0x80134D64 && v_pc <= 0x80134F5C { f_80134d64(p); return; }
        if v_pc >= 0x80134F64 && v_pc <= 0x80135038 { f_80134f64(p); return; }
        if v_pc >= 0x80135040 && v_pc <= 0x801351E4 { f_80135040(p); return; }
        if v_pc >= 0x80135200 && v_pc <= 0x801353E8 { f_80135200(p); return; }
        if v_pc >= 0x80135408 && v_pc <= 0x80135594 { f_80135408(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_801339b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801339B0 => {
                p.cycles += 6;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801339C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x801339C8 => {
                p.cycles += 6;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801339E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574;
                return;
            }
            0x801339E0 => {
                p.cycles += 6;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801339F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574;
                return;
            }
            0x801339F8 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFA4);
                p.r[31] = 0x80133A08;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x80133A08 => {
                p.cycles += 2;
                p.r[31] = 0x80133A10;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80121FE8;
                return;
            }
            0x80133A10 => {
                p.cycles += 4;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[31] = 0x80133A20;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x80133A20 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80133A40 } else { 0x80133A2C };
            }
            0x80133A2C => {
                p.cycles += 2;
                p.r[31] = 0x80133A34;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x80133A34 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80133A44 } else { 0x80133A40 };
            }
            0x80133A40 => {
                p.cycles += 1;
                p.r[23] = 0u32 | 0x1;
                p.pc = 0x80133A44;
            }
            0x80133A44 => {
                p.cycles += 2;
                let b_taken = p.r[23] == 0u32;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80133A8C } else { 0x80133A4C };
            }
            0x80133A4C => {
                p.cycles += 1;
                p.r[16] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80133A50;
            }
            0x80133A50 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80133A60;
                p.pc = 0x80137808;
                return;
            }
            0x80133A60 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80133A8C } else { 0x80133A70 };
            }
            0x80133A70 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[5] = 0u32 | 0x1;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x80133A84;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x80122078;
                return;
            }
            0x80133A84 => {
                p.cycles += 2;
                p.pc = 0x80133A50;
                if p.cycles >= p.next_event { return; }
            }
            0x80133A8C => {
                p.cycles += 4;
                p.r[16] = 0x80180000;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000E18));
                p.r[31] = 0x80133A9C;
                p.pc = 0x800D362C;
                return;
            }
            0x80133A9C => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80133AB8 } else { 0x80133AB4 };
            }
            0x80133AB4 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80133AB8;
            }
            0x80133AB8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[9] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80133ADC } else { 0x80133AD8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133ad8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80133AD8 => {
                p.cycles += 1;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80133ADC;
            }
            0x80133ADC => {
                p.cycles += 20;
                p.r[8] = 0x80180000;
                p.r[8] = p.r32(p.r[8].wrapping_add(0x00000BC8));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                p.r[5] = 0u32 | 0x1B;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32 | 0x63;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80133B2C;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80133B2C => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000BC8));
                p.r[31] = 0x80133B3C;
                p.pc = 0x80160428;
                return;
            }
            0x80133B3C => {
                p.cycles += 11;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000BC8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80133B68;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.pc = j_tgt;
                return;
            }
            0x80133B68 => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80133B84 } else { 0x80133B80 };
            }
            0x80133B80 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80133B84;
            }
            0x80133B84 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[4]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80133BA8 } else { 0x80133BA4 };
            }
            0x80133BA4 => {
                p.cycles += 1;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80133BA8;
            }
            0x80133BA8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000303C);
                p.r[31] = 0x80133BC0;
                p.pc = 0x80122B34;
                return;
            }
            0x80133BC0 => {
                p.cycles += 4;
                p.r[4] = p.r[29].wrapping_add(0x00000118);
                p.r[5] = 0u32 | 0x2;
                p.r[31] = 0x80133BD0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137394;
                return;
            }
            0x80133BD0 => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80133BD4;
            }
            0x80133BD4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000244));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000240));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000023C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000238));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000234));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000230));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000022C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000228));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000224));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000220));
                p.r[29] = p.r[29].wrapping_add(0x00000248);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80133C08 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFF818);
                p.w32(p.r[29].wrapping_add(0x000007C0), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000E18));
                p.w32(p.r[29].wrapping_add(0x000007E4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000007E0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000007DC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000007D8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000007D4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000007D0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000007CC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000007C8), p.r[18]);
                p.r[31] = 0x80133C40;
                p.w32(p.r[29].wrapping_add(0x000007C4), p.r[17]);
                p.pc = 0x800D362C;
                return;
            }
            0x80133C40 => {
                p.cycles += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000E24));
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80133C5C } else { 0x80133C58 };
            }
            0x80133C58 => {
                p.cycles += 1;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = 0x80133C5C;
            }
            0x80133C5C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80133C80 } else { 0x80133C7C };
            }
            0x80133C7C => {
                p.cycles += 1;
                p.r[3] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80133C80;
            }
            0x80133C80 => {
                p.cycles += 7;
                p.r[4] = 0u32 | 0x1B;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[31] = 0x80133C9C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80133C9C => {
                p.cycles += 2;
                p.r[31] = 0x80133CA4;
                p.pc = 0x800D34C0;
                return;
            }
            0x80133CA4 => {
                p.cycles += 2;
                p.r[31] = 0x80133CAC;
                p.pc = 0x800D34E8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133cac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80133CAC => {
                p.cycles += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000E24));
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80133CC8 } else { 0x80133CC4 };
            }
            0x80133CC4 => {
                p.cycles += 1;
                p.r[4] = p.r[3].wrapping_add(0u32);
                p.pc = 0x80133CC8;
            }
            0x80133CC8 => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000E28));
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[4]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80133CEC } else { 0x80133CE8 };
            }
            0x80133CE8 => {
                p.cycles += 1;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80133CEC;
            }
            0x80133CEC => {
                p.cycles += 13;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000303C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[17] = 0x80130000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFDF84);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00000E18), p.r[3]);
                p.r[31] = 0x80133D20;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x80133D20 => {
                p.cycles += 8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFB50);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80133D40;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            0x80133D40 => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFB8);
                p.r[6] = 0x80040000;
                p.r[31] = 0x80133D58;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            0x80133D58 => {
                p.cycles += 6;
                p.r[19] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2329;
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x80133D70;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x80133D70 => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFF908);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80133D84;
                p.r[7] = 0u32 | 0x168;
                p.pc = 0x80123E1C;
                return;
            }
            0x80133D84 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80133D90;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80133D90 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80133D9C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80133D9C => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80133DA8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80133DA8 => {
                p.cycles += 6;
                p.r[20] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232A;
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x80133DC0;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x80133DC0 => {
                p.cycles += 5;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFDB8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80133DD4;
                p.r[7] = 0u32 | 0xB0;
                p.pc = 0x80123E1C;
                return;
            }
            0x80133DD4 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80133DE0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80133DE0 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80133DEC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80133DEC => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80133DF8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80133DF8 => {
                p.cycles += 8;
                p.r[21] = p.r[29].wrapping_add(0x000000C0);
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232B;
                p.r[6] = 0u32 | 0x1;
                p.r[17] = 0x80130000;
                p.r[17] = p.r[17].wrapping_add(0x00005088);
                p.r[31] = 0x80133E18;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x80133E18 => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFF908);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80133E2C;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFF8);
                p.pc = 0x80123E1C;
                return;
            }
            0x80133E2C => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80133E38;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133e38(p: &mut Psx) {
    match p.pc {
            0x80133E38 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80133E44;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80133E44 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80133E50;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80133E50 => {
                p.cycles += 6;
                p.r[18] = p.r[29].wrapping_add(0x000000F8);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2331;
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x80133E68;
                p.r[7] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x80133E68 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFDB8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80133E7C;
                p.r[7] = 0u32.wrapping_add(0xFFFFFF40);
                p.pc = 0x80123E1C;
                return;
            }
            0x80133E7C => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80133E88;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80133E88 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80133E94;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80133E94 => {
                p.cycles += 3;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80133EA0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80133EA0 => {
                p.cycles += 7;
                p.r[22] = p.r[29].wrapping_add(0x00000130);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232C;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x00005844);
                p.r[31] = 0x80133EBC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x80133EBC => {
                p.cycles += 5;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFF908);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80133ED0;
                p.r[7] = 0u32.wrapping_add(0xFFFFFE88);
                p.pc = 0x80123E1C;
                return;
            }
            0x80133ED0 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x80133EDC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80133EDC => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x80133EE8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80133EE8 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x80133EF4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80133EF4 => {
                p.cycles += 7;
                p.r[30] = p.r[29].wrapping_add(0x00000168);
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232D;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x0000629C);
                p.r[31] = 0x80133F10;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x80133F10 => {
                p.cycles += 5;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFDB8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80133F24;
                p.r[7] = 0u32.wrapping_add(0xFFFFFDD0);
                p.pc = 0x80123E1C;
                return;
            }
            0x80133F24 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80133F30;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80133F30 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80133F3C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80133F3C => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80133F48;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80133F48 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000001A0);
                p.w32(p.r[29].wrapping_add(0x00000698), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[5] = 0u32 | 0x232E;
                p.r[31] = 0x80133F60;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80133F60 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[5] = 0u32.wrapping_add(0xFFFFFEC0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80133F74;
                p.r[7] = 0u32 | 0x168;
                p.pc = 0x80123E1C;
                return;
            }
            0x80133F74 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x80133F80;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80133f80(p: &mut Psx) {
    match p.pc {
            0x80133F80 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x80133F8C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80133F8C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x80133F98;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80133F98 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000001D8);
                p.w32(p.r[29].wrapping_add(0x000006A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[5] = 0u32 | 0x232F;
                p.r[31] = 0x80133FB0;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80133FB0 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[5] = 0u32.wrapping_add(0xFFFFFEC0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80133FC4;
                p.r[7] = 0u32 | 0xB0;
                p.pc = 0x80123E1C;
                return;
            }
            0x80133FC4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80133FD0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80133FD0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80133FDC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x80133FDC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80133FE8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80133FE8 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000210);
                p.w32(p.r[29].wrapping_add(0x000006A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[5] = 0u32 | 0x2330;
                p.r[31] = 0x80134000;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80134000 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[5] = 0u32.wrapping_add(0xFFFFFEC0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134014;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFF8);
                p.pc = 0x80123E1C;
                return;
            }
            0x80134014 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x80134020;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80134020 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x8013402C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8013402C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x80134038;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80134038 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000248);
                p.w32(p.r[29].wrapping_add(0x000006B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[5] = 0u32 | 0x2332;
                p.r[31] = 0x80134050;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80134050 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[5] = 0u32.wrapping_add(0xFFFFFEC0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134064;
                p.r[7] = 0u32.wrapping_add(0xFFFFFF40);
                p.pc = 0x80123E1C;
                return;
            }
            0x80134064 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x80134070;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80134070 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x8013407C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E5C;
                return;
            }
            0x8013407C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x80134088;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80134088 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000280);
                p.w32(p.r[29].wrapping_add(0x000006B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B8));
                p.r[31] = 0x8013409C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137B8C;
                return;
            }
            0x8013409C => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000290);
                p.w32(p.r[29].wrapping_add(0x000006C0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006C0));
                p.r[31] = 0x801340B0;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137B34;
                return;
            }
            0x801340B0 => {
                p.cycles += 6;
                p.r[23] = p.r[29].wrapping_add(0x000002A0);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801340C8;
                p.r[7] = 0u32 | 0x7D0;
                p.pc = 0x80123828;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801340c8(p: &mut Psx) {
    match p.pc {
            0x801340C8 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x000002B8);
                p.w32(p.r[29].wrapping_add(0x000006C8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x2;
                p.r[31] = 0x801340E4;
                p.r[7] = 0u32 | 0x7D0;
                p.pc = 0x80123828;
                return;
            }
            0x801340E4 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002D0);
                p.w32(p.r[29].wrapping_add(0x000006D0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801340FC;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123870;
                return;
            }
            0x801340FC => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002E8);
                p.w32(p.r[29].wrapping_add(0x000006D8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80134114;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123870;
                return;
            }
            0x80134114 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000300);
                p.w32(p.r[29].wrapping_add(0x000006E0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006E0));
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013412C;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80123870;
                return;
            }
            0x8013412C => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x00000318);
                p.w32(p.r[29].wrapping_add(0x000006E8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[17] = 0u32 | 0xF;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80134154;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20;
                return;
            }
            0x80134154 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000338);
                p.w32(p.r[29].wrapping_add(0x000006F0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006F0));
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80134178;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20;
                return;
            }
            0x80134178 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000358);
                p.w32(p.r[29].wrapping_add(0x000006F8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013419C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20;
                return;
            }
            0x8013419C => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000378);
                p.w32(p.r[29].wrapping_add(0x00000700), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000700));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801341C0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20;
                return;
            }
            0x801341C0 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000398);
                p.w32(p.r[29].wrapping_add(0x00000708), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000708));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801341E4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20;
                return;
            }
            0x801341E4 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000003B8);
                p.w32(p.r[29].wrapping_add(0x00000710), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000710));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80134208;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20;
                return;
            }
            0x80134208 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003D8);
                p.w32(p.r[29].wrapping_add(0x00000718), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134228;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134228 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003F8);
                p.w32(p.r[29].wrapping_add(0x00000720), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000720));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80134248;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134248 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x00000728), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000728));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134268;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134268 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000438);
                p.w32(p.r[29].wrapping_add(0x00000730), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80134288;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134288 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000458);
                p.w32(p.r[29].wrapping_add(0x00000738), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801342A8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801342A8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000478);
                p.w32(p.r[29].wrapping_add(0x00000740), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x801342C8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801342C8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000498);
                p.w32(p.r[29].wrapping_add(0x00000748), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801342E8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801342E8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000004B8);
                p.w32(p.r[29].wrapping_add(0x00000750), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80134308;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134308 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000004D8);
                p.w32(p.r[29].wrapping_add(0x00000758), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134328;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134328 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000004F8);
                p.w32(p.r[29].wrapping_add(0x00000760), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80134348;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80134348(p: &mut Psx) {
    match p.pc {
            0x80134348 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000518);
                p.w32(p.r[29].wrapping_add(0x00000768), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134368;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134368 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000538);
                p.w32(p.r[29].wrapping_add(0x00000770), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80134388;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134388 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000558);
                p.w32(p.r[29].wrapping_add(0x00000778), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801343A8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801343A8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000578);
                p.w32(p.r[29].wrapping_add(0x00000780), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x801343C8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801343C8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000598);
                p.w32(p.r[29].wrapping_add(0x00000788), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801343E8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x801343E8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000005B8);
                p.w32(p.r[29].wrapping_add(0x00000790), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80134408;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134408 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000005D8);
                p.w32(p.r[29].wrapping_add(0x00000798), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134428;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134428 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000005F8);
                p.w32(p.r[29].wrapping_add(0x000007A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80134448;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134448 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000618);
                p.w32(p.r[29].wrapping_add(0x000007A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134468;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134468 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000638);
                p.w32(p.r[29].wrapping_add(0x000007B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80134488;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80134488 => {
                p.cycles += 8;
                p.r[17] = p.r[29].wrapping_add(0x00000658);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801344A8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x801344A8 => {
                p.cycles += 9;
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[8] = p.r[29].wrapping_add(0x00000678);
                p.w32(p.r[29].wrapping_add(0x000007B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801344CC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x801344CC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801344D8;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50;
                return;
            }
            0x801344D8 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801344E4;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x801344E4 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x801344F0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x801344F0 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801344FC;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x801344FC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80134508;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80134508 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80134514;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80134514 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x80134520;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80134520 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013452C;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8013452c(p: &mut Psx) {
    match p.pc {
            0x8013452C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x80134538;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80134538 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80134544;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80134544 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80134550;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80134550 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134568;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80134568 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C0));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134584;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134584 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013459C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x8013459C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006B8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801345B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801345B8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801345D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801345D4 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801345EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801345EC => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134608;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134608 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134624;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134624 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134640;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134640 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134658;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134658 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134674;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134674 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006E0));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134690;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134690 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801346AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801346AC => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F0));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801346C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801346C8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801346E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801346E4 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000700));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134700;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134700 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000708));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013471C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8013471c(p: &mut Psx) {
    match p.pc {
            0x8013471C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000710));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134738;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134738 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134750;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80134750 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013476C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8013476C => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134784;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134784 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000720));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801347A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801347A0 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801347BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801347BC => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000720));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801347D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801347D8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801347F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801347F4 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013480C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x8013480C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134828;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134828 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134840;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80134840 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000728));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013485C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8013485C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134878;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134878 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134894;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134894 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801348B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801348B0 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801348CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801348CC => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801348E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x801348E4 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134900;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134900 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134918;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80134918 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134934;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80134934(p: &mut Psx) {
    match p.pc {
            0x80134934 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134950;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134950 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013496C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8013496C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134988;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134988 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801349A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801349A4 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801349BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801349BC => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801349D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801349D8 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801349F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x801349F0 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134A0C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134A0C => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134A24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80134A24 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134A40;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134A40 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134A5C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134A5C => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134A74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134A74 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134A90;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134A90 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134AAC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134AAC => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134AC4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134AC4 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134AE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134AE0 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134AFC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134AFC => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134B18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134B18 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134B34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134B34 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134B4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80134b4c(p: &mut Psx) {
    match p.pc {
            0x80134B4C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134B68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134B68 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134B84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134B84 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134BA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134BA0 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134BB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134BB8 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134BD0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80134BD0 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134BEC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134BEC => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134C04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x80134C04 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134C20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134C20 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134C3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134C3C => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134C54;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134C54 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134C70;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134C70 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134C8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134C8C => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134CA4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134CA4 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134CC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134CC0 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134CDC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134CDC => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134CF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134CF8 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134D10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134D10 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134D2C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134D2C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134D48;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134D48 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134D64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80134d64(p: &mut Psx) {
    match p.pc {
            0x80134D64 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134D80;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134D80 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134D98;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134D98 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134DB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134DB4 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134DD0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134DD0 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134DE8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134DE8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134E04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134E04 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134E20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134E20 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134E3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134E3C => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134E58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134E58 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134E74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134E74 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134E90;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134E90 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134EA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134EA8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134EC4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134EC4 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134EE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134EE0 => {
                p.cycles += 6;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80134EF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80134EF8 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80134F14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134F14 => {
                p.cycles += 7;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134F30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134F30 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80134F4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80134F4C => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFCC);
                p.r[31] = 0x80134F5C;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x80134F5C => {
                p.cycles += 2;
                p.r[31] = 0x80134F64;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80121FE8;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80134f64(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80134F64 => {
                p.cycles += 4;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[31] = 0x80134F74;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801377D8;
                return;
            }
            0x80134F74 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x80134F80;
                p.r[5] = p.r[2] & 0xFF;
                p.pc = 0x80122078;
                return;
            }
            0x80134F80 => {
                p.cycles += 2;
                p.r[31] = 0x80134F88;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801377C0;
                return;
            }
            0x80134F88 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80134F94;
                p.r[5] = p.r[2] & 0xFF;
                p.pc = 0x80122078;
                return;
            }
            0x80134F94 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80134FA0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137798;
                return;
            }
            0x80134FA0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x80134FAC;
                p.r[5] = p.r[2] & 0xFF;
                p.pc = 0x80122078;
                return;
            }
            0x80134FAC => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80134FB8;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80137798;
                return;
            }
            0x80134FB8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x80134FC4;
                p.r[5] = p.r[2] & 0xFF;
                p.pc = 0x80122078;
                return;
            }
            0x80134FC4 => {
                p.cycles += 2;
                p.r[31] = 0x80134FCC;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            0x80134FCC => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80134FD8;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x80134FD8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80134FEC } else { 0x80134FE0 };
            }
            0x80134FE0 => {
                p.cycles += 3;
                p.w8(p.r[28].wrapping_add(0x00000348), 0u32 as u8);
                p.pc = 0x80134FF0;
            }
            0x80134FEC => {
                p.cycles += 1;
                p.w8(p.r[28].wrapping_add(0x00000348), p.r[2] as u8);
                p.pc = 0x80134FF0;
            }
            0x80134FF0 => {
                p.cycles += 2;
                p.r[31] = 0x80134FF8;
                p.r[4] = p.r[29].wrapping_add(0x000001A0);
                p.pc = 0x801220B0;
                return;
            }
            0x80134FF8 => {
                p.cycles += 5;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8013500C;
                p.r[5] = p.r[2] & 0xFF;
                p.pc = 0x801377E4;
                return;
            }
            0x8013500C => {
                p.cycles += 2;
                p.r[31] = 0x80135014;
                p.r[4] = p.r[29].wrapping_add(0x000001D8);
                p.pc = 0x801220B0;
                return;
            }
            0x80135014 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80135020;
                p.r[5] = p.r[2] & 0xFF;
                p.pc = 0x801377CC;
                return;
            }
            0x80135020 => {
                p.cycles += 2;
                p.r[31] = 0x80135028;
                p.r[4] = p.r[29].wrapping_add(0x00000210);
                p.pc = 0x801220B0;
                return;
            }
            0x80135028 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135038;
                p.r[6] = p.r[2] & 0xFF;
                p.pc = 0x801377AC;
                return;
            }
            0x80135038 => {
                p.cycles += 2;
                p.r[31] = 0x80135040;
                p.r[4] = p.r[29].wrapping_add(0x00000248);
                p.pc = 0x801220B0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80135040(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80135040 => {
                p.cycles += 4;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[31] = 0x80135050;
                p.r[6] = p.r[2] & 0xFF;
                p.pc = 0x801377AC;
                return;
            }
            0x80135050 => {
                p.cycles += 14;
                p.r[2] = p.r[17].wrapping_add(0u32);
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
            0x80135088 => {
                p.cycles += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFBF8);
                p.w32(p.r[29].wrapping_add(0x000003E0), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000303C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0x80130000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDF84);
                p.r[6] = 0x80130000;
                p.r[6] = p.r[6].wrapping_add(0x00003C08);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.w32(p.r[29].wrapping_add(0x00000404), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000400), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000003FC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000003F8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000003F4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000003F0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000003EC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000003E8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000003E4), p.r[17]);
                p.r[31] = 0x801350E0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x801350E0 => {
                p.cycles += 8;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFB50);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80135100;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            0x80135100 => {
                p.cycles += 5;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80135114;
                p.pc = 0x80137798;
                return;
            }
            0x80135114 => {
                p.cycles += 4;
                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                p.pc = if b_taken { 0x80135168 } else { 0x80135124 };
            }
            0x80135124 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8013513C } else { 0x8013512C };
            }
            0x8013512C => {
                p.cycles += 2;
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80135158 } else { 0x80135134 };
            }
            0x80135134 => {
                p.cycles += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80135194;
            }
            0x8013513C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80135178 } else { 0x80135148 };
            }
            0x80135148 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80135188 } else { 0x80135150 };
            }
            0x80135150 => {
                p.cycles += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80135194;
            }
            0x80135158 => {
                p.cycles += 4;
                p.r[17] = 0x800D0000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFE0);
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80135194;
            }
            0x80135168 => {
                p.cycles += 4;
                p.r[17] = 0x800D0000;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFF8);
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80135194;
            }
            0x80135178 => {
                p.cycles += 4;
                p.r[17] = 0x800D0000;
                p.r[17] = p.r[17].wrapping_add(0x00000010);
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80135194;
            }
            0x80135188 => {
                p.cycles += 3;
                p.r[17] = 0x800D0000;
                p.r[17] = p.r[17].wrapping_add(0x00000028);
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80135194;
            }
            0x80135194 => {
                p.cycles += 4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0x80040000;
                p.r[31] = 0x801351A4;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            0x801351A4 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000050);
                p.w32(p.r[29].wrapping_add(0x00000380), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000380));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[16] = 0x80130000;
                p.r[16] = p.r[16].wrapping_add(0x00003C08);
                p.r[31] = 0x801351C8;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x801351C8 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000088);
                p.w32(p.r[29].wrapping_add(0x00000388), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000388));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801351E4;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x801351E4 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x000000C0);
                p.w32(p.r[29].wrapping_add(0x00000390), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000390));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135200;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80135200(p: &mut Psx) {
    match p.pc {
            0x80135200 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x000000F8);
                p.w32(p.r[29].wrapping_add(0x00000398), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000398));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013521C;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x8013521C => {
                p.cycles += 5;
                p.r[19] = p.r[29].wrapping_add(0x00000130);
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232C;
                p.r[31] = 0x80135230;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80135230 => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFE60);
                p.r[6] = 0u32.wrapping_add(0xFFFFFE70);
                p.r[31] = 0x80135244;
                p.r[7] = 0u32 | 0x28;
                p.pc = 0x80123E1C;
                return;
            }
            0x80135244 => {
                p.cycles += 5;
                p.r[17] = p.r[29].wrapping_add(0x00000168);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232C;
                p.r[31] = 0x80135258;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80135258 => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1A0;
                p.r[6] = 0u32.wrapping_add(0xFFFFFE70);
                p.r[31] = 0x8013526C;
                p.r[7] = 0u32 | 0x28;
                p.pc = 0x80123E1C;
                return;
            }
            0x8013526C => {
                p.cycles += 5;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135280;
                p.r[7] = 0u32 | 0x800;
                p.pc = 0x80123E08;
                return;
            }
            0x80135280 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000001A0);
                p.w32(p.r[29].wrapping_add(0x000003A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003A0));
                p.r[30] = 0x80160000;
                p.r[30] = p.r[30].wrapping_add(0x0000303C);
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFE0);
                p.r[31] = 0x801352A4;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137C04;
                return;
            }
            0x801352A4 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x000001D8);
                p.w32(p.r[29].wrapping_add(0x000003A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003A8));
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFFF8);
                p.r[31] = 0x801352C0;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137C04;
                return;
            }
            0x801352C0 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000210);
                p.w32(p.r[29].wrapping_add(0x000003B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003B0));
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                p.r[31] = 0x801352DC;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137C04;
                return;
            }
            0x801352DC => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000248);
                p.w32(p.r[29].wrapping_add(0x000003B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003B8));
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0x00000028);
                p.r[31] = 0x801352F8;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137C04;
                return;
            }
            0x801352F8 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000280);
                p.w32(p.r[29].wrapping_add(0x000003C0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003C0));
                p.r[31] = 0x8013530C;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B8C;
                return;
            }
            0x8013530C => {
                p.cycles += 4;
                p.r[22] = p.r[29].wrapping_add(0x00000290);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8013531C;
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137B34;
                return;
            }
            0x8013531C => {
                p.cycles += 8;
                p.r[18] = p.r[29].wrapping_add(0x000002A0);
                p.r[6] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x7D0;
                p.r[6] = if 0u32 < p.r[6] { 1 } else { 0 };
                p.r[31] = 0x8013533C;
                p.r[6] = p.r[6] << 1;
                p.pc = 0x80123828;
                return;
            }
            0x8013533C => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002B8);
                p.w32(p.r[29].wrapping_add(0x000003C8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003C8));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135354;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123870;
                return;
            }
            0x80135354 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002D0);
                p.w32(p.r[29].wrapping_add(0x000003D0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003D0));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8013536C;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123870;
                return;
            }
            0x8013536C => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002E8);
                p.w32(p.r[29].wrapping_add(0x000003D8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003D8));
                p.r[5] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135384;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80123870;
                return;
            }
            0x80135384 => {
                p.cycles += 9;
                p.r[23] = p.r[29].wrapping_add(0x00000300);
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x200;
                p.r[16] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801353A8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x801353A8 => {
                p.cycles += 8;
                p.r[21] = p.r[29].wrapping_add(0x00000320);
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x200;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801353C8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x801353C8 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000340);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801353E8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x801353E8 => {
                p.cycles += 8;
                p.r[20] = p.r[29].wrapping_add(0x00000360);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135408;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135408(p: &mut Psx) {
    match p.pc {
            0x80135408 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135414;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50;
                return;
            }
            0x80135414 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000380));
                p.r[31] = 0x80135420;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80135420 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000388));
                p.r[31] = 0x8013542C;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8013542C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000390));
                p.r[31] = 0x80135438;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80135438 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000398));
                p.r[31] = 0x80135444;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80135444 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80135450;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80135450 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x8013545C;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x8013545C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80135474;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574;
                return;
            }
            0x80135474 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013548C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8013548C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801354A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801354A4 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801354BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574;
                return;
            }
            0x801354BC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000380));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003B8));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801354D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801354D8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000388));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003A0));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801354F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x801354F4 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000390));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003A8));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135510;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135510 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000398));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003B0));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013552C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x8013552C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135544;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x80135544 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013555C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574;
                return;
            }
            0x8013555C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003C0));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135578;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135578 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000380));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003A8));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80135594;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            0x80135594 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000388));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003B0));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801355B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

