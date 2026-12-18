// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800EDCF4 {
        if v_pc >= 0x800ED1AC && v_pc <= 0x800ED2F4 { f_800ed1ac(p); return; }
        if v_pc >= 0x800ED314 && v_pc <= 0x800ED47C { f_800ed314(p); return; }
        if v_pc >= 0x800ED48C && v_pc <= 0x800ED59C { f_800ed48c(p); return; }
        if v_pc >= 0x800ED5AC && v_pc <= 0x800ED704 { f_800ed5ac(p); return; }
        if v_pc >= 0x800ED708 && v_pc <= 0x800ED89C { f_800ed708(p); return; }
        if v_pc >= 0x800ED8AC && v_pc <= 0x800EDA00 { f_800ed8ac(p); return; }
        if v_pc >= 0x800EDA14 && v_pc <= 0x800EDB24 { f_800eda14(p); return; }
        if v_pc >= 0x800EDB30 && v_pc <= 0x800EDCE4 { f_800edb30(p); return; }
    } else {
        if v_pc >= 0x800EDCF4 && v_pc <= 0x800EDE00 { f_800edcf4(p); return; }
        if v_pc >= 0x800EDE28 && v_pc <= 0x800EDFE4 { f_800ede28(p); return; }
        if v_pc >= 0x800EDFFC && v_pc <= 0x800EE1F8 { f_800edffc(p); return; }
        if v_pc >= 0x800EE1FC && v_pc <= 0x800EE3D4 { f_800ee1fc(p); return; }
        if v_pc >= 0x800EE3D8 && v_pc <= 0x800EE4C0 { f_800ee3d8(p); return; }
        if v_pc >= 0x800EE4EC && v_pc <= 0x800EE65C { f_800ee4ec(p); return; }
        if v_pc >= 0x800EE664 && v_pc <= 0x800EE7D4 { f_800ee664(p); return; }
        if v_pc >= 0x800EE7E4 && v_pc <= 0x800EE9DC { f_800ee7e4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800ed1ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ED1AC => {
                p.cycles += 11;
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
                p.pc = 0x8011CB70;
                return;
            }
            0x800ED1D8 => {
                p.cycles += 5;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[20] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[6] != p.r[2];
                p.r[16] = p.r[18].wrapping_add(0x000005E4);
                p.pc = if b_taken { 0x800ED1F4 } else { 0x800ED1EC };
            }
            0x800ED1EC => {
                p.cycles += 2;
                p.r[30] = 0u32.wrapping_add(0u32);
                p.pc = 0x800ED1F8;
            }
            0x800ED1F4 => {
                p.cycles += 1;
                p.r[30] = p.r8(p.r[18].wrapping_add(0x0000003A)) as u32;
                p.pc = 0x800ED1F8;
            }
            0x800ED1F8 => {
                p.cycles += 1;
                p.r[17] = p.r32(p.r[18].wrapping_add(0x00000098));
                p.pc = 0x800ED1FC;
            }
            0x800ED1FC => {
                p.cycles += 2;
                p.r[31] = 0x800ED204;
                p.pc = 0x80129AF8;
                return;
            }
            0x800ED204 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800ED2A4 } else { 0x800ED210 };
            }
            0x800ED210 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[3] = 0u32 | 0x7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800ED240 } else { 0x800ED228 };
            }
            0x800ED228 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800ED284 } else { 0x800ED240 };
            }
            0x800ED240 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000023)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ED268 } else { 0x800ED250 };
            }
            0x800ED250 => {
                p.cycles += 6;
                p.w8(p.r[19].wrapping_add(0x00000023), p.r[2] as u8);
                p.r[5] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800ED268;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80119174;
                return;
            }
            0x800ED268 => {
                p.cycles += 2;
                p.r[31] = 0x800ED270;
                p.r[4] = 0u32 | 0x2;
                p.pc = 0x80153E3C;
                return;
            }
            0x800ED270 => {
                p.cycles += 5;
                p.w32(p.r[20].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0u32 | 0x64;
                p.w16(p.r[21].wrapping_add(0x00000022), p.r[2] as u16);
                p.pc = 0x800ED2A4;
            }
            0x800ED284 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000023)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800ED2A4 } else { 0x800ED294 };
            }
            0x800ED294 => {
                p.cycles += 3;
                p.w8(p.r[19].wrapping_add(0x00000023), 0u32 as u8);
                p.r[31] = 0x800ED2A0;
                p.pc = 0x80153E3C;
                return;
            }
            0x800ED2A0 => {
                p.cycles += 1;
                p.w32(p.r[20].wrapping_add(0x00000004), p.r[2]);
                p.pc = 0x800ED2A4;
            }
            0x800ED2A4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED89C } else { 0x800ED2B4 };
                if b_taken { return; }
            }
            0x800ED2B4 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000070)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800ED89C } else { 0x800ED2D4 };
                if b_taken { return; }
            }
            0x800ED2D4 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000B8)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800ED89C } else { 0x800ED2F4 };
                if b_taken { return; }
            }
            0x800ED2F4 => {
                p.cycles += 8;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000100)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x800ED89C } else { 0x800ED314 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed314(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ED314 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                p.r[20] = p.r[2] & 0xFF;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = p.r[20].wrapping_add(0xFFFFFFFD);
                p.pc = if b_taken { 0x800ED3FC } else { 0x800ED344 };
            }
            0x800ED344 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                let b_taken = p.r[2] == p.r[20];
                p.pc = if b_taken { 0x800ED378 } else { 0x800ED36C };
            }
            0x800ED36C => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800ED3E0;
            }
            0x800ED378 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                let b_taken = p.r[2] == p.r[20];
                p.pc = if b_taken { 0x800ED3AC } else { 0x800ED3A0 };
            }
            0x800ED3A0 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000B8)) as u32;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800ED3E0;
            }
            0x800ED3AC => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                let b_taken = p.r[2] == p.r[20];
                p.r[2] = p.r[20].wrapping_add(0xFFFFFFFD);
                p.pc = if b_taken { 0x800ED3FC } else { 0x800ED3D4 };
            }
            0x800ED3D4 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.pc = 0x800ED3E0;
            }
            0x800ED3E0 => {
                p.cycles += 7;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                                p.r[20] = p.r[2] & 0xFF;
                p.r[2] = p.r[20].wrapping_add(0xFFFFFFFD);
                p.pc = 0x800ED3FC;
            }
            0x800ED3FC => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED438 } else { 0x800ED408 };
            }
            0x800ED408 => {
                p.cycles += 3;
                p.w8(p.r[19].wrapping_add(0x00000021), 0u32 as u8);
                let b_taken = p.r[17] == 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800ED43C } else { 0x800ED414 };
            }
            0x800ED414 => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED430 } else { 0x800ED424 };
            }
            0x800ED424 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x000000CC), 0u32);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x800ED438;
            }
            0x800ED430 => {
                p.cycles += 2;
                p.w32(p.r[18].wrapping_add(0x00000098), 0u32);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x800ED438;
            }
            0x800ED438 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x800ED43C;
            }
            0x800ED43C => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800ED44C } else { 0x800ED444 };
            }
            0x800ED444 => {
                p.cycles += 2;
                p.w8(p.r[19].wrapping_add(0x00000024), 0u32 as u8);
                p.r[2] = 0u32 | 0x2;
                p.pc = 0x800ED44C;
            }
            0x800ED44C => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.pc = if b_taken { 0x800ED460 } else { 0x800ED454 };
            }
            0x800ED454 => {
                p.cycles += 3;
                p.w8(p.r[19].wrapping_add(0x00000022), 0u32 as u8);
                p.r[2] = p.r[20].wrapping_add(0xFFFFFFFD);
                p.pc = 0x800ED580;
                return;
            }
            0x800ED460 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED574 } else { 0x800ED47C };
                if b_taken { return; }
            }
            0x800ED47C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000022)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED4BC } else { 0x800ED48C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed48c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ED48C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ED4AC } else { 0x800ED49C };
            }
            0x800ED49C => {
                p.cycles += 2;
                p.r[31] = 0x800ED4A4;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.pc = 0x8011930C;
                return;
            }
            0x800ED4A4 => {
                p.cycles += 2;
                p.w8(p.r[21].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x800ED4AC;
            }
            0x800ED4AC => {
                p.cycles += 4;
                p.w8(p.r[19].wrapping_add(0x00000022), p.r[2] as u8);
                p.w16(p.r[21].wrapping_add(0x00000022), 0u32 as u16);
                p.pc = 0x800ED508;
            }
            0x800ED4BC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED508 } else { 0x800ED4CC };
            }
            0x800ED4CC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[21].wrapping_add(0x000000BC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800ED4E8 } else { 0x800ED4E4 };
            }
            0x800ED4E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800ED4E8;
            }
            0x800ED4E8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800ED4FC } else { 0x800ED4F4 };
            }
            0x800ED4F4 => {
                p.cycles += 2;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800ED500;
            }
            0x800ED4FC => {
                p.cycles += 1;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x800ED500;
            }
            0x800ED500 => {
                p.cycles += 2;
                p.r[31] = 0x800ED508;
                p.pc = 0x800ED920;
                return;
            }
            0x800ED508 => {
                p.cycles += 2;
                p.r[31] = 0x800ED510;
                p.pc = 0x8015531C;
                return;
            }
            0x800ED510 => {
                p.cycles += 11;
                p.r[3] = p.r8(p.r[21].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[21].wrapping_add(0x00000006), p.r[3] as u8);
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 61 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED8EC } else { 0x800ED53C };
                if b_taken { return; }
            }
            0x800ED53C => {
                p.cycles += 4;
                p.w8(p.r[21].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED8EC } else { 0x800ED54C };
                if b_taken { return; }
            }
            0x800ED54C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED8EC } else { 0x800ED55C };
                if b_taken { return; }
            }
            0x800ED55C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFD);
                p.w32(p.r[21].wrapping_add(0x000000A4), p.r[2]);
                p.pc = 0x800ED8EC;
                return;
            }
            0x800ED574 => {
                p.cycles += 3;
                p.w8(p.r[21].wrapping_add(0x00000006), 0u32 as u8);
                p.pc = 0x800ED8EC;
                return;
            }
            0x800ED580 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED8EC } else { 0x800ED58C };
                if b_taken { return; }
            }
            0x800ED58C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED604 } else { 0x800ED59C };
                if b_taken { return; }
            }
            0x800ED59C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800ED68C } else { 0x800ED5AC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed5ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ED5AC => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[22].wrapping_add(0x00000020);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800ED5C0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80119174;
                return;
            }
            0x800ED5C0 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[19].wrapping_add(0x00000021), p.r[2] as u8);
                p.w8(p.r[21].wrapping_add(0x00000006), 0u32 as u8);
                p.r[31] = 0x800ED5D4;
                p.pc = 0x801195C0;
                return;
            }
            0x800ED5D4 => {
                p.cycles += 4;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED5F8 } else { 0x800ED5E4 };
            }
            0x800ED5E4 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x800ED68C } else { 0x800ED5EC };
            }
            0x800ED5EC => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x000000CC), p.r[17]);
                p.pc = 0x800ED68C;
            }
            0x800ED5F8 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x00000098), p.r[17]);
                p.pc = 0x800ED68C;
            }
            0x800ED604 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x800ED68C } else { 0x800ED60C };
            }
            0x800ED60C => {
                p.cycles += 18;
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
                p.pc = 0x801409D4;
                return;
            }
            0x800ED654 => {
                p.cycles += 6;
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800ED68C } else { 0x800ED66C };
            }
            0x800ED66C => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED684 } else { 0x800ED674 };
            }
            0x800ED674 => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[18].wrapping_add(0x000000CC), 0u32);
                p.pc = 0x800ED68C;
            }
            0x800ED684 => {
                p.cycles += 2;
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[18].wrapping_add(0x00000098), 0u32);
                p.pc = 0x800ED68C;
            }
            0x800ED68C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800ED6B0 } else { 0x800ED69C };
            }
            0x800ED69C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800ED6B8 } else { 0x800ED6B0 };
            }
            0x800ED6B0 => {
                p.cycles += 2;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = 0x800ED6B8;
            }
            0x800ED6B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800ED70C } else { 0x800ED6C0 };
                if b_taken { return; }
            }
            0x800ED6C0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800ED70C } else { 0x800ED6D4 };
                if b_taken { return; }
            }
            0x800ED6D4 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000118)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800ED70C } else { 0x800ED6E8 };
                if b_taken { return; }
            }
            0x800ED6E8 => {
                p.cycles += 7;
                p.w8(p.r[19].wrapping_add(0x0000001A), 0u32 as u8);
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000044));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED708 } else { 0x800ED704 };
                if b_taken { return; }
            }
            0x800ED704 => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x800ED708;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed708(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ED708 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x4;
                p.pc = 0x800ED70C;
            }
            0x800ED70C => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[2];
                p.pc = if b_taken { 0x800ED76C } else { 0x800ED714 };
            }
            0x800ED714 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ED76C } else { 0x800ED724 };
            }
            0x800ED724 => {
                p.cycles += 4;
                p.w8(p.r[19].wrapping_add(0x00000024), p.r[2] as u8);
                p.w8(p.r[19].wrapping_add(0x0000001F), p.r[2] as u8);
                p.r[31] = 0x800ED734;
                p.pc = 0x80138888;
                return;
            }
            0x800ED734 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800ED750 } else { 0x800ED740 };
            }
            0x800ED740 => {
                p.cycles += 4;
                p.w16(p.r[16].wrapping_add(0x0000002E), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000076), 0u32 as u16);
                p.pc = 0x800ED758;
            }
            0x800ED750 => {
                p.cycles += 2;
                p.w16(p.r[16].wrapping_add(0x0000002E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000076), p.r[2] as u16);
                p.pc = 0x800ED758;
            }
            0x800ED758 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.w16(p.r[16].wrapping_add(0x000000BE), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000106), 0u32 as u16);
                p.r[31] = 0x800ED76C;
                p.pc = 0x80114E88;
                return;
            }
            0x800ED76C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ED8EC } else { 0x800ED77C };
                if b_taken { return; }
            }
            0x800ED77C => {
                p.cycles += 3;
                p.w8(p.r[19].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[31] = 0x800ED788;
                p.pc = 0x8015531C;
                return;
            }
            0x800ED788 => {
                p.cycles += 46;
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
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[22].wrapping_add(0x00000000), p.r[3] as u16);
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
                p.pc = if b_taken { 0x800ED858 } else { 0x800ED840 };
            }
            0x800ED840 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x0000002E), p.r[2] as u16);
                p.pc = 0x800ED868;
            }
            0x800ED858 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[16].wrapping_add(0x00000076), p.r[2] as u16);
                p.pc = 0x800ED868;
            }
            0x800ED868 => {
                p.cycles += 2;
                p.r[31] = 0x800ED870;
                p.pc = 0x80138888;
                return;
            }
            0x800ED870 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800ED88C } else { 0x800ED87C };
            }
            0x800ED87C => {
                p.cycles += 2;
                p.r[31] = 0x800ED884;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x800ED920;
                return;
            }
            0x800ED884 => {
                p.cycles += 2;
                p.pc = 0x800ED8EC;
                return;
            }
            0x800ED88C => {
                p.cycles += 2;
                p.r[31] = 0x800ED894;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x800ED920;
                return;
            }
            0x800ED894 => {
                p.cycles += 2;
                p.pc = 0x800ED8EC;
                return;
            }
            0x800ED89C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000024)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED8B8 } else { 0x800ED8AC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ed8ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800ED8AC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800ED8B8;
                p.pc = 0x80114E10;
                return;
            }
            0x800ED8B8 => {
                p.cycles += 5;
                p.w8(p.r[19].wrapping_add(0x00000021), 0u32 as u8);
                p.w8(p.r[19].wrapping_add(0x00000024), 0u32 as u8);
                p.w8(p.r[19].wrapping_add(0x00000022), 0u32 as u8);
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x800ED8EC } else { 0x800ED8CC };
            }
            0x800ED8CC => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800ED8E8 } else { 0x800ED8DC };
            }
            0x800ED8DC => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x000000CC), 0u32);
                p.pc = 0x800ED8EC;
            }
            0x800ED8E8 => {
                p.cycles += 1;
                p.w32(p.r[18].wrapping_add(0x00000098), 0u32);
                p.pc = 0x800ED8EC;
            }
            0x800ED8EC => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x800ED920 => {
                p.cycles += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800ED93C;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.pc = 0x80138888;
                return;
            }
            0x800ED93C => {
                p.cycles += 11;
                p.r[3] = 0x66660000;
                p.r[3] = p.r[3] | 0x6667;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800EDB90 } else { 0x800ED968 };
                if b_taken { return; }
            }
            0x800ED968 => {
                p.cycles += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800ED9F8 } else { 0x800ED970 };
            }
            0x800ED970 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x00000054);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800ED984;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800ED984 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800ED990;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011244C;
                return;
            }
            0x800ED990 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000009C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800ED9A4;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800ED9A4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800ED9B0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011244C;
                return;
            }
            0x800ED9B0 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000E4);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800ED9C4;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800ED9C4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800ED9D0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011244C;
                return;
            }
            0x800ED9D0 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000012C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800ED9E4;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800ED9E4 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800ED9F0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011244C;
                return;
            }
            0x800ED9F0 => {
                p.cycles += 2;
                p.pc = 0x800EDB90;
                return;
            }
            0x800ED9F8 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800EDA88 } else { 0x800EDA00 };
                if b_taken { return; }
            }
            0x800EDA00 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x00000054);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDA14;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eda14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EDA14 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDA20;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801124BC;
                return;
            }
            0x800EDA20 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000009C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDA34;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDA34 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDA40;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801124BC;
                return;
            }
            0x800EDA40 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000E4);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDA54;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDA54 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDA60;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801124BC;
                return;
            }
            0x800EDA60 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000012C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDA74;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDA74 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDA80;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801124BC;
                return;
            }
            0x800EDA80 => {
                p.cycles += 2;
                p.pc = 0x800EDB90;
                return;
            }
            0x800EDA88 => {
                p.cycles += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[4] = p.r[16].wrapping_add(0x00000054);
                p.pc = if b_taken { 0x800EDB14 } else { 0x800EDA90 };
            }
            0x800EDA90 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDAA0;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDAA0 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDAAC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112528;
                return;
            }
            0x800EDAAC => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000009C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDAC0;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDAC0 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDACC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112528;
                return;
            }
            0x800EDACC => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000E4);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDAE0;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDAE0 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDAEC;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112528;
                return;
            }
            0x800EDAEC => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000012C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDB00;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDB00 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDB0C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112528;
                return;
            }
            0x800EDB0C => {
                p.cycles += 2;
                p.pc = 0x800EDB90;
                return;
            }
            0x800EDB14 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDB24;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDB24 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDB30;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800edb30(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EDB30 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000009C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDB44;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDB44 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDB50;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x800EDB50 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000E4);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDB64;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDB64 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDB70;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x800EDB70 => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x0000012C);
                p.r[5] = 0u32 | 0x555;
                p.r[6] = 0u32 | 0x555;
                p.r[31] = 0x800EDB84;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800EDB84 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EDB90;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112594;
                return;
            }
            0x800EDB90 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EDBA8 => {
                p.cycles += 32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.r[19] = 0u32.wrapping_add(0u32);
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
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EDC58 } else { 0x800EDC28 };
            }
            0x800EDC28 => {
                p.cycles += 4;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800EDC38;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EE5F0;
                return;
            }
            0x800EDC38 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EDC48 } else { 0x800EDC44 };
            }
            0x800EDC44 => {
                p.cycles += 1;
                p.r[19] = 0u32 | 0x1;
                p.pc = 0x800EDC48;
            }
            0x800EDC48 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EDC28 } else { 0x800EDC58 };
                if p.cycles >= p.next_event { return; }
            }
            0x800EDC58 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EDC6C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011ECF4;
                return;
            }
            0x800EDC6C => {
                p.cycles += 4;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                let b_taken = (p.r[5] as i32) <= 0;
                p.r[2] = p.r[19] & 0xFF;
                p.pc = if b_taken { 0x800EDCF8 } else { 0x800EDC7C };
                if b_taken { return; }
            }
            0x800EDC7C => {
                p.cycles += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000ACC));
                                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[16] = p.r[2].wrapping_sub(p.r[5]);
                p.r[2] = if (p.r[16] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] & 0xFF;
                p.pc = if b_taken { 0x800EDCF8 } else { 0x800EDC9C };
                if b_taken { return; }
            }
            0x800EDC9C => {
                p.cycles += 1;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800EDCA0;
            }
            0x800EDCA0 => {
                p.cycles += 3;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800EDCAC;
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800EE5F0;
                return;
            }
            0x800EDCAC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EDCE4 } else { 0x800EDCB8 };
            }
            0x800EDCB8 => {
                p.cycles += 11;
                p.r[19] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000008), p.r[19] as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000ACC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x800EDCE4;
            }
            0x800EDCE4 => {
                p.cycles += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EDCA0 } else { 0x800EDCF4 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800edcf4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EDCF4 => {
                p.cycles += 1;
                p.r[2] = p.r[19] & 0xFF;
                p.pc = 0x800EDCF8;
            }
            0x800EDCF8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800EDD2C } else { 0x800EDD00 };
            }
            0x800EDD00 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EDD14 } else { 0x800EDD10 };
            }
            0x800EDD10 => {
                p.cycles += 1;
                p.r[19] = 0u32 | 0x1;
                p.pc = 0x800EDD14;
            }
            0x800EDD14 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000026)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r[19] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800EDDE0 } else { 0x800EDD2C };
            }
            0x800EDD2C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] & 0xFF;
                p.pc = if b_taken { 0x800EDDE8 } else { 0x800EDD34 };
            }
            0x800EDD34 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[4] = 0u32 | 0x1;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x00000000), p.r[4] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EDE9C } else { 0x800EDD60 };
                if b_taken { return; }
            }
            0x800EDD60 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EDD84 } else { 0x800EDD70 };
            }
            0x800EDD70 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[4] as u8);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.pc = 0x800EDD84;
            }
            0x800EDD84 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.w16(p.r[17].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[31] = 0x800EDD98;
                p.pc = 0x8015531C;
                return;
            }
            0x800EDD98 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFE0);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EDDB4 } else { 0x800EDDB0 };
            }
            0x800EDDB0 => {
                p.cycles += 1;
                p.on_break(0x800EDDB0);
                return;
            }
            0x800EDDB4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EDDCC } else { 0x800EDDC0 };
            }
            0x800EDDC0 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EDDCC } else { 0x800EDDC8 };
            }
            0x800EDDC8 => {
                p.cycles += 1;
                p.on_break(0x800EDDC8);
                return;
            }
            0x800EDDCC => {
                p.cycles += 5;
                p.r[3] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[3] as u16);
                p.pc = 0x800EDE9C;
                return;
            }
            0x800EDDE0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] & 0xFF;
                p.pc = if b_taken { 0x800EDEA0 } else { 0x800EDDE8 };
                if b_taken { return; }
            }
            0x800EDDE8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EDE30 } else { 0x800EDDF0 };
                if b_taken { return; }
            }
            0x800EDDF0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EDE9C } else { 0x800EDE00 };
                if b_taken { return; }
            }
            0x800EDE00 => {
                p.cycles += 10;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EDE9C } else { 0x800EDE28 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ede28(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EDE28 => {
                p.cycles += 2;
                p.pc = 0x800EDE78;
            }
            0x800EDE30 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[21] == p.r[2];
                p.r[2] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EDEA4 } else { 0x800EDE48 };
            }
            0x800EDE48 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EDE9C } else { 0x800EDE64 };
            }
            0x800EDE64 => {
                p.cycles += 2;
                p.r[31] = 0x800EDE6C;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800EDED0;
                return;
            }
            0x800EDE6C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800EDE9C } else { 0x800EDE78 };
            }
            0x800EDE78 => {
                p.cycles += 9;
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[31] = 0x800EDE9C;
                p.pc = 0x800EE038;
                return;
            }
            0x800EDE9C => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000028), 0u32 as u16);
                p.pc = 0x800EDEA0;
            }
            0x800EDEA0 => {
                p.cycles += 1;
                p.r[2] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800EDEA4;
            }
            0x800EDEA4 => {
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
            0x800EDED0 => {
                p.cycles += 12;
                p.r[8] = 0u32 | 0x1;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[5] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                p.r[7] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[7]);
                p.r[6] = p.r8(p.r[1].wrapping_add(0x00000418)) as u32;
                p.r[2] = 0u32 | 0x2;
                p.r[3] = p.r[3] << 16;
                let b_taken = p.r[6] != p.r[2];
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x800EDF54 } else { 0x800EDF00 };
            }
            0x800EDF00 => {
                p.cycles += 9;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000418)) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.r[2] = p.r[8] & 0xFF;
                p.pc = if b_taken { 0x800EDF58 } else { 0x800EDF24 };
            }
            0x800EDF24 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[7]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000419)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] & 0xFF;
                p.pc = if b_taken { 0x800EDF58 } else { 0x800EDF3C };
            }
            0x800EDF3C => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000419)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EDF54;
            }
            0x800EDF54 => {
                p.cycles += 1;
                p.r[2] = p.r[8] & 0xFF;
                p.pc = 0x800EDF58;
            }
            0x800EDF58 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EE030 } else { 0x800EDF60 };
                if b_taken { return; }
            }
            0x800EDF60 => {
                p.cycles += 12;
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
                p.pc = if b_taken { 0x800EE030 } else { 0x800EDF90 };
                if b_taken { return; }
            }
            0x800EDF90 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000428)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x800EE030 } else { 0x800EDFA8 };
                if b_taken { return; }
            }
            0x800EDFA8 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000042A)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x800EE030 } else { 0x800EDFC0 };
                if b_taken { return; }
            }
            0x800EDFC0 => {
                p.cycles += 9;
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000424)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x800EE030 } else { 0x800EDFE4 };
                if b_taken { return; }
            }
            0x800EDFE4 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000426)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x800EE030 } else { 0x800EDFFC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800edffc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EDFFC => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00000428)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x800EE030 } else { 0x800EE014 };
            }
            0x800EE014 => {
                p.cycles += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000042A)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                p.pc = if b_taken { 0x800EE030 } else { 0x800EE02C };
            }
            0x800EE02C => {
                p.cycles += 1;
                p.r[8] = 0u32.wrapping_add(0u32);
                p.pc = 0x800EE030;
            }
            0x800EE030 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[8].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x800EE038 => {
                p.cycles += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.r[2] = p.r[6] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE094 } else { 0x800EE084 };
            }
            0x800EE084 => {
                p.cycles += 2;
                p.r[31] = 0x800EE08C;
                p.pc = 0x800EE244;
                return;
            }
            0x800EE08C => {
                p.cycles += 2;
                p.pc = 0x800EE220;
                return;
            }
            0x800EE094 => {
                p.cycles += 19;
                p.r[4] = p.r32(p.r[20].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[6] = p.r32(p.r[20].wrapping_add(0x00000040));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[18] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[17] = p.r[6].wrapping_sub(p.r[5]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_sub(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EE0E4 } else { 0x800EE0E0 };
            }
            0x800EE0E0 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800EE0E4;
            }
            0x800EE0E4 => {
                p.cycles += 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_add(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE128 } else { 0x800EE124 };
            }
            0x800EE124 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800EE128;
            }
            0x800EE128 => {
                p.cycles += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[31] = 0x800EE138;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800EE950;
                return;
            }
            0x800EE138 => {
                p.cycles += 17;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[18] = p.r[18].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[3]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[17] = p.r[17].wrapping_sub(p.r[5]);
                p.r[4] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[3]);
                p.r[3] = p.lo;
                p.r[3] = p.r[4].wrapping_sub(p.r[3]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE180 } else { 0x800EE17C };
            }
            0x800EE17C => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800EE180;
            }
            0x800EE180 => {
                p.cycles += 16;
                p.r[2] = ((p.r[3] as i32) >> 12) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_add(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE1C4 } else { 0x800EE1C0 };
            }
            0x800EE1C0 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800EE1C4;
            }
            0x800EE1C4 => {
                p.cycles += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[31] = 0x800EE1D4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800EE950;
                return;
            }
            0x800EE1D4 => {
                p.cycles += 2;
                p.r[31] = 0x800EE1DC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800EE1DC => {
                p.cycles += 7;
                p.r[16] = p.r[19].wrapping_sub(p.r[16]);
                p.r[16] = p.r[16] << 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE1FC } else { 0x800EE1F8 };
                if b_taken { return; }
            }
            0x800EE1F8 => {
                p.cycles += 1;
                p.on_break(0x800EE1F8);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee1fc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EE1FC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EE214 } else { 0x800EE208 };
            }
            0x800EE208 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800EE214 } else { 0x800EE210 };
            }
            0x800EE210 => {
                p.cycles += 1;
                p.on_break(0x800EE210);
                return;
            }
            0x800EE214 => {
                p.cycles += 3;
                p.r[16] = p.lo;
                                p.w16(p.r[20].wrapping_add(0x00000014), p.r[16] as u16);
                p.pc = 0x800EE220;
            }
            0x800EE220 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800EE244 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6] << 3;
                p.r[19] = p.r[19].wrapping_sub(p.r[6]);
                p.r[19] = p.r[19] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r[2].wrapping_add(0x00000418);
                p.r[19] = p.r[19].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[18] = p.r32(p.r[20].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000014));
                p.r[17] = p.r32(p.r[20].wrapping_add(0x00000040));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[18] = p.r[18].wrapping_sub(p.r[3]);
                p.r[17] = p.r[17].wrapping_sub(p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800EE2A8;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800EE2A8 => {
                p.cycles += 9;
                p.op_mult(p.r[18], p.r[18]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[17], p.r[17]);
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.r[8] = p.lo;
                p.r[31] = 0x800EE2CC;
                p.r[4] = p.r[3].wrapping_add(p.r[8]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800EE2CC => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EE2DC;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800EEE28;
                return;
            }
            0x800EE2DC => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[18] = p.r[18].wrapping_sub(p.r[3]);
                p.r[17] = p.r[17].wrapping_sub(p.r[4]);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x800EE2FC;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80140E04;
                return;
            }
            0x800EE2FC => {
                p.cycles += 9;
                p.op_mult(p.r[18], p.r[18]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[17], p.r[17]);
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.r[8] = p.lo;
                p.r[31] = 0x800EE320;
                p.r[4] = p.r[3].wrapping_add(p.r[8]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800EE320 => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x800EE330;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800EEE28;
                return;
            }
            0x800EE330 => {
                p.cycles += 2;
                p.r[31] = 0x800EE338;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800EE338 => {
                p.cycles += 7;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE358 } else { 0x800EE354 };
            }
            0x800EE354 => {
                p.cycles += 1;
                p.on_break(0x800EE354);
                return;
            }
            0x800EE358 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EE370 } else { 0x800EE364 };
            }
            0x800EE364 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800EE370 } else { 0x800EE36C };
            }
            0x800EE36C => {
                p.cycles += 1;
                p.on_break(0x800EE36C);
                return;
            }
            0x800EE370 => {
                p.cycles += 13;
                p.r[16] = p.lo;
                                p.w16(p.r[20].wrapping_add(0x00000014), p.r[16] as u16);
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
            0x800EE3A4 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                p.r[19] = p.r[5].wrapping_add(0u32);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE3D8 } else { 0x800EE3D4 };
                if b_taken { return; }
            }
            0x800EE3D4 => {
                p.cycles += 1;
                p.r[18] = 0u32.wrapping_sub(p.r[18]);
                p.pc = 0x800EE3D8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee3d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EE3D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE474 } else { 0x800EE3E0 };
            }
            0x800EE3E0 => {
                p.cycles += 2;
                let b_taken = (p.r[18] as i32) >= 0;
                p.r[16] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE3EC } else { 0x800EE3E8 };
            }
            0x800EE3E8 => {
                p.cycles += 1;
                p.r[16] = p.r[18].wrapping_add(0x0000003F);
                p.pc = 0x800EE3EC;
            }
            0x800EE3EC => {
                p.cycles += 3;
                p.r[16] = ((p.r[16] as i32) >> 6) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800EE3FC } else { 0x800EE3F8 };
            }
            0x800EE3F8 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800EE3FC;
            }
            0x800EE3FC => {
                p.cycles += 2;
                p.r[31] = 0x800EE404;
                p.r[16] = p.r[16] << 5;
                p.pc = 0x8015531C;
                return;
            }
            0x800EE404 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE41C } else { 0x800EE418 };
            }
            0x800EE418 => {
                p.cycles += 1;
                p.on_break(0x800EE418);
                return;
            }
            0x800EE41C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EE434 } else { 0x800EE428 };
            }
            0x800EE428 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800EE434 } else { 0x800EE430 };
            }
            0x800EE430 => {
                p.cycles += 1;
                p.on_break(0x800EE430);
                return;
            }
            0x800EE434 => {
                p.cycles += 8;
                p.r[16] = p.lo;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE470 } else { 0x800EE454 };
            }
            0x800EE454 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EE474 } else { 0x800EE470 };
            }
            0x800EE470 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[16] as u16);
                p.pc = 0x800EE474;
            }
            0x800EE474 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000000)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE494 } else { 0x800EE484 };
            }
            0x800EE484 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EE54C } else { 0x800EE494 };
                if b_taken { return; }
            }
            0x800EE494 => {
                p.cycles += 2;
                p.r[31] = 0x800EE49C;
                p.r[5] = p.r[20] & 0xFF;
                p.pc = 0x800EF0B0;
                return;
            }
            0x800EE49C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] >> 31;
                p.pc = if b_taken { 0x800EE51C } else { 0x800EE4AC };
                if b_taken { return; }
            }
            0x800EE4AC => {
                p.cycles += 5;
                p.r[2] = p.r[19].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[18] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EE5CC } else { 0x800EE4C0 };
                if b_taken { return; }
            }
            0x800EE4C0 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800EE4F0 } else { 0x800EE4EC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee4ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EE4EC => {
                p.cycles += 1;
                p.on_break(0x800EE4EC);
                return;
            }
            0x800EE4F0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EE508 } else { 0x800EE4FC };
            }
            0x800EE4FC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800EE508 } else { 0x800EE504 };
            }
            0x800EE504 => {
                p.cycles += 1;
                p.on_break(0x800EE504);
                return;
            }
            0x800EE508 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[2] as u16);
                p.pc = 0x800EE5CC;
            }
            0x800EE51C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000002A)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EE5CC } else { 0x800EE538 };
            }
            0x800EE538 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[2] as u16);
                p.pc = 0x800EE5CC;
            }
            0x800EE54C => {
                p.cycles += 2;
                p.r[31] = 0x800EE554;
                p.pc = 0x8015531C;
                return;
            }
            0x800EE554 => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFE0);
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE570 } else { 0x800EE56C };
            }
            0x800EE56C => {
                p.cycles += 1;
                p.on_break(0x800EE56C);
                return;
            }
            0x800EE570 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EE588 } else { 0x800EE57C };
            }
            0x800EE57C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EE588 } else { 0x800EE584 };
            }
            0x800EE584 => {
                p.cycles += 1;
                p.on_break(0x800EE584);
                return;
            }
            0x800EE588 => {
                p.cycles += 11;
                p.r[3] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EE5CC } else { 0x800EE5B4 };
            }
            0x800EE5B4 => {
                p.cycles += 2;
                p.r[31] = 0x800EE5BC;
                p.pc = 0x8015531C;
                return;
            }
            0x800EE5BC => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000028), p.r[3] as u16);
                p.pc = 0x800EE5CC;
            }
            0x800EE5CC => {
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
            0x800EE5F0 => {
                p.cycles += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[19] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r[3].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[3] = 0u32 | 0x2;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[23] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE664 } else { 0x800EE654 };
                if b_taken { return; }
            }
            0x800EE654 => {
                p.cycles += 2;
                p.r[31] = 0x800EE65C;
                p.pc = 0x800EEBC0;
                return;
            }
            0x800EE65C => {
                p.cycles += 2;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800EE918;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee664(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EE664 => {
                p.cycles += 19;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[21] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[21], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[20] = p.r[6].wrapping_sub(p.r[5]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[20], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_sub(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = ((p.r[2] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x800EE6B8 } else { 0x800EE6B0 };
            }
            0x800EE6B0 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.r[5] = ((p.r[2] as i32) >> 12) as u32;
                p.pc = 0x800EE6B8;
            }
            0x800EE6B8 => {
                p.cycles += 15;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[20], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_add(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = ((p.r[2] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x800EE6FC } else { 0x800EE6F4 };
            }
            0x800EE6F4 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.r[4] = ((p.r[2] as i32) >> 12) as u32;
                p.pc = 0x800EE6FC;
            }
            0x800EE6FC => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[4]);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE7C0 } else { 0x800EE708 };
            }
            0x800EE708 => {
                p.cycles += 2;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800EE7C4 } else { 0x800EE710 };
            }
            0x800EE710 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800EE7C4 } else { 0x800EE72C };
            }
            0x800EE72C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800EE7C4 } else { 0x800EE748 };
            }
            0x800EE748 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800EE7BC } else { 0x800EE75C };
            }
            0x800EE75C => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE790 } else { 0x800EE78C };
            }
            0x800EE78C => {
                p.cycles += 1;
                p.on_break(0x800EE78C);
                return;
            }
            0x800EE790 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800EE7A8 } else { 0x800EE79C };
            }
            0x800EE79C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800EE7A8 } else { 0x800EE7A4 };
            }
            0x800EE7A4 => {
                p.cycles += 1;
                p.on_break(0x800EE7A4);
                return;
            }
            0x800EE7A8 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                p.r[3] = p.r[2] ^ 0x1;
                p.pc = 0x800EE7C0;
            }
            0x800EE7BC => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800EE7C0;
            }
            0x800EE7C0 => {
                p.cycles += 1;
                p.r[2] = p.r[3] & 0xFF;
                p.pc = 0x800EE7C4;
            }
            0x800EE7C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE918 } else { 0x800EE7CC };
                if b_taken { return; }
            }
            0x800EE7CC => {
                p.cycles += 2;
                p.r[31] = 0x800EE7D4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x800EE950;
                return;
            }
            0x800EE7D4 => {
                p.cycles += 4;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE800 } else { 0x800EE7E4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee7e4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800EE7E4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.r[3] = p.r[2] ^ 0x1;
                p.pc = 0x800EE804;
            }
            0x800EE800 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800EE804;
            }
            0x800EE804 => {
                p.cycles += 3;
                p.r[2] = p.r[3] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800EE91C } else { 0x800EE810 };
            }
            0x800EE810 => {
                p.cycles += 7;
                p.r[30] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.r[2] = p.r[18].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE900 } else { 0x800EE82C };
            }
            0x800EE82C => {
                p.cycles += 17;
                p.r[3] = p.r32(p.r[22].wrapping_add(0x0000000C));
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000010));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[21] = p.r[21].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[21], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[20] = p.r[20].wrapping_sub(p.r[4]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[20], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_sub(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800EE874 } else { 0x800EE870 };
            }
            0x800EE870 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800EE874;
            }
            0x800EE874 => {
                p.cycles += 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[20], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_add(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE8B8 } else { 0x800EE8B4 };
            }
            0x800EE8B4 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.pc = 0x800EE8B8;
            }
            0x800EE8B8 => {
                p.cycles += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[31] = 0x800EE8C8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800EE950;
                return;
            }
            0x800EE8C8 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000014));
                                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE900 } else { 0x800EE8E8 };
            }
            0x800EE8E8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[19];
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800EE91C } else { 0x800EE900 };
            }
            0x800EE900 => {
                p.cycles += 6;
                p.r[23] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000024), p.r[18] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[19] as u16);
                p.w8(p.r[17].wrapping_add(0x00000000), p.r[2] as u8);
                p.pc = 0x800EE918;
            }
            0x800EE918 => {
                p.cycles += 1;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = 0x800EE91C;
            }
            0x800EE91C => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x800EE950 => {
                p.cycles += 5;
                p.r[8] = p.r[4].wrapping_add(0u32);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[9] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x800EE974 } else { 0x800EE964 };
            }
            0x800EE964 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800EE988 } else { 0x800EE974 };
            }
            0x800EE974 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800EEBB8;
                return;
            }
            0x800EE988 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800EEAC8 } else { 0x800EE998 };
                if b_taken { return; }
            }
            0x800EE998 => {
                p.cycles += 17;
                p.r[6] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[4] = p.r32(p.r[9].wrapping_add(0x00000000));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.lo;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x800EE9E0 } else { 0x800EE9DC };
                if b_taken { return; }
            }
            0x800EE9DC => {
                p.cycles += 1;
                p.on_break(0x800EE9DC);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

