// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80109010 {
        if v_pc >= 0x80108000 && v_pc <= 0x8010816C { f_80108000(p); return; }
        if v_pc >= 0x80108178 && v_pc <= 0x801082B8 { f_80108178(p); return; }
        if v_pc >= 0x801082BC && v_pc <= 0x80108434 { f_801082bc(p); return; }
        if v_pc >= 0x80108464 && v_pc <= 0x8010874C { f_80108464(p); return; }
        if v_pc >= 0x80108770 && v_pc <= 0x80108A14 { f_80108770(p); return; }
        if v_pc >= 0x80108A20 && v_pc <= 0x80108BAC { f_80108a20(p); return; }
        if v_pc >= 0x80108BBC && v_pc <= 0x80108DF8 { f_80108bbc(p); return; }
        if v_pc >= 0x80108E00 && v_pc <= 0x80108FFC { f_80108e00(p); return; }
    } else {
        if v_pc < 0x80109734 {
            if v_pc >= 0x80109010 && v_pc <= 0x80109130 { f_80109010(p); return; }
            if v_pc >= 0x80109138 && v_pc <= 0x801092F8 { f_80109138(p); return; }
            if v_pc >= 0x80109308 && v_pc <= 0x80109594 { f_80109308(p); return; }
            if v_pc >= 0x80109598 && v_pc <= 0x801096F4 { f_80109598(p); return; }
        } else {
            if v_pc >= 0x80109734 && v_pc <= 0x80109960 { f_80109734(p); return; }
            if v_pc >= 0x801099C4 && v_pc <= 0x80109C20 { f_801099c4(p); return; }
            if v_pc >= 0x80109C40 && v_pc <= 0x80109D9C { f_80109c40(p); return; }
            if v_pc >= 0x80109DBC && v_pc <= 0x80109F14 { f_80109dbc(p); return; }
            if v_pc >= 0x80109F20 && v_pc <= 0x80109FF4 { f_80109f20(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_80108000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80108000 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80108004;
            }
            0x80108004 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80108014 } else { 0x80108010 };
            }
            0x80108010 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80108014;
            }
            0x80108014 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80108034 } else { 0x80108020 };
            }
            0x80108020 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FCA];
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80108048;
            }
            0x80108034 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC9];
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x80108048;
            }
            0x80108048 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80108054 } else { 0x80108050 };
            }
            0x80108050 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80108054;
            }
            0x80108054 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010809C } else { 0x80108064 };
            }
            0x80108064 => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8010816C;
            }
            0x8010806C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[3] = p.r32(p.r[20]);
                p.r[2] = p.r32(p.r[2]);
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010808C } else { 0x80108088 };
            }
            0x80108088 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010808C;
            }
            0x8010808C => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80108168 } else { 0x8010809C };
            }
            0x8010809C => {
                cyc += 2;
                p.r[31] = 0x801080A4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80107574; return;
            }
            0x801080A4 => {
                cyc += 3;
                p.r[6] = p.r[2];
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                cur_pc = if b_taken { 0x80108168 } else { 0x801080B0 };
            }
            0x801080B0 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0x00000028;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x801080F0 } else { 0x801080D0 };
            }
            0x801080D0 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                cur_pc = 0x80108110;
            }
            0x801080F0 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                cur_pc = 0x80108110;
            }
            0x80108110 => {
                cyc += 12;
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.r[31] = 0x80108140;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80112600; return;
            }
            0x80108140 => {
                cyc += 2;
                p.r[31] = 0x80108148;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80108148 => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000006;
                p.r[31] = 0x8010815C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8010815C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[31] = 0x80108168;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x80108168 => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8010816C;
            }
            0x8010816C => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80107EF8 } else { 0x80108178 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108178(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80108178 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80108420; return; }
                cur_pc = 0x80108180;
            }
            0x80108180 => {
                cyc += 2;
                p.r[20] = 0x80180000;
                p.r[20] = 0x80183F20;
                cur_pc = 0x80108188;
            }
            0x80108188 => {
                cyc += 2;
                p.r[31] = 0x80108190;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x80108190 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80108410; return; }
                cur_pc = 0x801081A0;
            }
            0x801081A0 => {
                cyc += 2;
                p.r[31] = 0x801081A8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x801081A8 => {
                cyc += 4;
                p.r[18] = p.r[2];
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000118));
                p.r[31] = 0x801081B8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x801081B8 => {
                cyc += 14;
                p.r[7] = p.r[2];
                p.r[4] = p.r32(p.r[20]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000073C));
                p.r[2] = p.r[7].wrapping_add(0x0000073C);
                p.w32(p.r[28].wrapping_add(0x00000164), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC9];
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000740));
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60FCA];
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000744));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x801081F4 } else { 0x801081F0 };
            }
            0x801081F0 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x801081F4;
            }
            0x801081F4 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80108204 } else { 0x80108200 };
            }
            0x80108200 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80108204;
            }
            0x80108204 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80108214 } else { 0x80108210 };
            }
            0x80108210 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80108214;
            }
            0x80108214 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80108254 } else { 0x80108220 };
            }
            0x80108220 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FCA];
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000744));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80108240 } else { 0x8010823C };
            }
            0x8010823C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80108240;
            }
            0x80108240 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80108314; return; }
                cur_pc = 0x8010824C;
            }
            0x8010824C => {
                cyc += 2;
                cur_pc = 0x80108280;
            }
            0x80108254 => {
                cyc += 7;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC9];
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000740));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80108274 } else { 0x80108270 };
            }
            0x80108270 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x80108274;
            }
            0x80108274 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80108314; return; }
                cur_pc = 0x80108280;
            }
            0x80108280 => {
                cyc += 10;
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC9];
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60FCA];
                p.r[5] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801082AC } else { 0x801082A8 };
            }
            0x801082A8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801082AC;
            }
            0x801082AC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801082BC; return; }
                cur_pc = 0x801082B8;
            }
            0x801082B8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x801082BC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801082bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801082BC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801082DC } else { 0x801082C8 };
            }
            0x801082C8 => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FCA];
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x801082F0;
            }
            0x801082DC => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60FC9];
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x801082F0;
            }
            0x801082F0 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801082FC } else { 0x801082F8 };
            }
            0x801082F8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x801082FC;
            }
            0x801082FC => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80108344 } else { 0x8010830C };
            }
            0x8010830C => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x80108414;
            }
            0x80108314 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[3] = p.r32(p.r[20]);
                p.r[2] = p.r32(p.r[2]);
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80108334 } else { 0x80108330 };
            }
            0x80108330 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x80108334;
            }
            0x80108334 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80108410 } else { 0x80108344 };
            }
            0x80108344 => {
                cyc += 2;
                p.r[31] = 0x8010834C;
                p.r[4] = p.r[17].wrapping_add(0x00000064);
                p.cycles = cyc; p.pc = 0x80107574; return;
            }
            0x8010834C => {
                cyc += 3;
                p.r[6] = p.r[2];
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                cur_pc = if b_taken { 0x80108410 } else { 0x80108358 };
            }
            0x80108358 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[3] = p.r[2] << 2;
                p.r[2] = 0x00000028;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = if b_taken { 0x80108398 } else { 0x80108378 };
            }
            0x80108378 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                cur_pc = 0x801083B8;
            }
            0x80108398 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[19] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[18].wrapping_add(0x000000A8);
                cur_pc = 0x801083B8;
            }
            0x801083B8 => {
                cyc += 12;
                p.r[2] = p.r[6] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[20]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                p.r[31] = 0x801083E8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80112600; return;
            }
            0x801083E8 => {
                cyc += 2;
                p.r[31] = 0x801083F0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x801083F0 => {
                cyc += 5;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000006;
                p.r[31] = 0x80108404;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x80108404 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000164));
                p.r[31] = 0x80108410;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x80108410 => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x80108414;
            }
            0x80108414 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80108188; return; }
                cur_pc = 0x80108420;
            }
            0x80108420 => {
                cyc += 2;
                p.r[31] = 0x80108428;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80107574; return;
            }
            0x80108428 => {
                cyc += 3;
                p.r[6] = p.r[2];
                let b_taken = (p.r[6] as i32) < 0;
                p.r[2] = p.r[6] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8010848C; return; }
                cur_pc = 0x80108434;
            }
            0x80108434 => {
                cyc += 12;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x00000028;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[3] as u16);
                p.r[3] = 0xFFFFFFFF;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BC), p.r[3] as u16);
                p.r[3] = 0x80180000;
                p.r[3] = 0x80183F20;
                p.cycles = cyc; p.pc = 0x80108464; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108464(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80108464 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C0), p.r[3]);
                p.r[3] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000047C4), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047BA), p.r[3] as u16);
                cur_pc = 0x8010848C;
            }
            0x8010848C => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x80108490;
            }
            0x80108490 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0x00000005;
                cur_pc = if b_taken { 0x801084A8 } else { 0x80108498 };
            }
            0x80108498 => {
                cyc += 4;
                p.r[5] = 0x000000FA;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x801084A8;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            0x801084A8 => {
                cyc += 12;
                p.r[2] = p.r[16];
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
            0x801084D8 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFDD8);
                p.w32(p.r[29].wrapping_add(0x00000214), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000200), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000224), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000220), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000021C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000218), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000020C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000208), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000204), p.r[17]);
                p.r[8] = p.r32(p.r[21]);
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x000001C8);
                p.r[6] = p.r[29].wrapping_add(0x000001CC);
                p.r[31] = 0x80108524;
                p.w32(p.r[29].wrapping_add(0x000001E0), p.r[8]);
                p.cycles = cyc; p.pc = 0x80156614; return;
            }
            0x80108524 => {
                cyc += 2;
                p.r[31] = 0x8010852C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801555FC; return;
            }
            0x8010852C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80108538;
                p.w32(p.r[29].wrapping_add(0x000001E8), p.r[2]);
                p.cycles = cyc; p.pc = 0x80155634; return;
            }
            0x80108538 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80108544;
                p.w32(p.r[29].wrapping_add(0x000001F0), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156694; return;
            }
            0x80108544 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80108550;
                p.r[23] = p.r[2];
                p.cycles = cyc; p.pc = 0x801566B0; return;
            }
            0x80108550 => {
                cyc += 10;
                p.r[8] = 0x66660000;
                p.r[8] = 0x66666667;
                p.r[30] = 0xA00A0000;
                p.r[30] = 0xA00A00A1;
                p.r[22] = p.r[29].wrapping_add(0x000000F8);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x000001D8), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000001D0), 0u32);
                p.w32(p.r[29].wrapping_add(0x000001F8), p.r[8]);
                p.w32(p.r[28].wrapping_add(0x00000168), 0u32);
                cur_pc = 0x80108578;
            }
            0x80108578 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x80108CA4; return; }
                cur_pc = 0x80108590;
            }
            0x80108590 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x000047BC)) as i16 as i32) as u32;
                p.w32(p.r[28].wrapping_add(0x00000168), p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8010868C } else { 0x801085A8 };
            }
            0x801085A8 => {
                cyc += 12;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w32(p.r[1].wrapping_add(0x000047C4), p.r[2]);
                p.r[4] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[31] = 0x801085D8;
                p.r[4] = p.r[4] << 4;
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801085D8 => {
                cyc += 24;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001F8));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[4] = p.r32(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x80108638;
                p.r[4] = p.r[4] << 4;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80108638 => {
                cyc += 21;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001F8));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[4] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x8010868C;
            }
            0x8010868C => {
                cyc += 48;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = p.r32(p.r[3]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000001B8), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000001BC), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000001C0), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[2] = p.r32(p.r[2]);
                                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[1] = 0x80180000;
                cur_pc = 0x8010874C;
            }
            0x8010874C => {
                cyc += 9;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x80108770;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108770(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80108770 => {
                cyc += 15;
                p.op_mult(p.r[2], p.r[30]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                                p.r[4] = p.r32(p.r[4]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 9) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000000EC), p.r[4]);
                p.r[31] = 0x801087AC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801087AC => {
                cyc += 15;
                p.op_mult(p.r[2], p.r[30]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 9) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000000F0), p.r[4]);
                p.r[31] = 0x801087E8;
                p.r[18] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801087E8 => {
                cyc += 14;
                p.op_mult(p.r[2], p.r[30]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[20] = p.r[17];
                p.r[19] = 0x0000000C;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 9) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x000000F4), p.r[4]);
                cur_pc = 0x80108820;
            }
            0x80108820 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000001B8));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[19].wrapping_add(p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80108850 } else { 0x8010884C };
            }
            0x8010884C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000F);
                cur_pc = 0x80108850;
            }
            0x80108850 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000001BC));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x80108888 } else { 0x80108884 };
            }
            0x80108884 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000000F);
                cur_pc = 0x80108888;
            }
            0x80108888 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000001C0));
                                p.op_mult(p.r[2], p.r[18]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x000047C0));
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x801088C0 } else { 0x801088BC };
            }
            0x801088BC => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000000F);
                cur_pc = 0x801088C0;
            }
            0x801088C0 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[3]);
                p.r[31] = 0x801088DC;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801088DC => {
                cyc += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[16] = p.r[16].wrapping_add(p.r[19]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x801088FC;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801088FC => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x80108914;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80108914 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[16]);
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE0);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[18] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[16], p.r[3]);
                cur_pc = if b_taken { 0x80108820 } else { 0x80108934 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108934 => {
                cyc += 2;
                p.r[18] = 0x00000000;
                p.r[19] = 0x00000000;
                cur_pc = 0x8010893C;
            }
            0x8010893C => {
                cyc += 20;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[5]);
                p.r[3] = p.r32(p.r[23]);
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000001D8));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[16] = p.r[22].wrapping_add(p.r[19]);
                p.r[6] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x8010898C;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8010898C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = (p.r[3] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80108A8C; return; }
                cur_pc = 0x8010899C;
            }
            0x8010899C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001E8));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801089C8 } else { 0x801089C4 };
            }
            0x801089C4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801089C4); return;
            }
            0x801089C8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x801089E0 } else { 0x801089D4 };
            }
            0x801089D4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x801089E0 } else { 0x801089DC };
            }
            0x801089DC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x801089DC); return;
            }
            0x801089E0 => {
                cyc += 12;
                p.r[5] = p.lo;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001F0));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.op_mult(p.r[2], p.r[8]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x80108A14 } else { 0x80108A10 };
            }
            0x80108A10 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80108A10); return;
            }
            0x80108A14 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80108A2C } else { 0x80108A20 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108a20(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80108A20 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80108A2C } else { 0x80108A28 };
            }
            0x80108A28 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80108A28); return;
            }
            0x80108A2C => {
                cyc += 9;
                p.r[4] = p.lo;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000001C8));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x000001CC));
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.w32(p.r[16], p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = (p.r[6] as i32) >= 0;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                cur_pc = if b_taken { 0x80108A54 } else { 0x80108A50 };
            }
            0x80108A50 => {
                cyc += 1;
                p.r[6] = p.r[6].wrapping_add(0x00000003);
                cur_pc = 0x80108A54;
            }
            0x80108A54 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = ((p.r[6] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000FA0);
                p.r[2] = if p.r[2] < 0x00001F41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                cur_pc = if b_taken { 0x80108A70 } else { 0x80108A6C };
            }
            0x80108A6C => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80108A70;
            }
            0x80108A70 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00000FA0);
                p.r[2] = if p.r[2] < 0x00001F41 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80108A8C } else { 0x80108A88 };
            }
            0x80108A88 => {
                cyc += 1;
                p.w32(p.r[16].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80108A8C;
            }
            0x80108A8C => {
                cyc += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 16 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                if b_taken { p.cycles = cyc; p.pc = 0x8010893C; return; }
                cur_pc = 0x80108A9C;
            }
            0x80108A9C => {
                cyc += 2;
                p.r[31] = 0x80108AA4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80108AA4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80108AC4 } else { 0x80108AB0 };
            }
            0x80108AB0 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[31] = 0x80108AC4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801124BC; return;
            }
            0x80108AC4 => {
                cyc += 2;
                p.r[31] = 0x80108ACC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80108ACC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80108AEC } else { 0x80108AD8 };
            }
            0x80108AD8 => {
                cyc += 5;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000047C4));
                p.r[31] = 0x80108AEC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111538; return;
            }
            0x80108AEC => {
                cyc += 12;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000047B8)) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x000047BC)) as i16 as i32) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[2] as u16);
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = 0x00000027;
                cur_pc = if b_taken { 0x80108BA0 } else { 0x80108B1C };
            }
            0x80108B1C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[5] = 0x0000000A;
                cur_pc = if b_taken { 0x80108B50 } else { 0x80108B34 };
            }
            0x80108B34 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B6)) as i16 as i32) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80108B50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x80108B50 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x000047BC)) as i16 as i32) as u32;
                                let b_taken = (p.r[4] as i32) < 0;
                cur_pc = if b_taken { 0x80108BA0 } else { 0x80108B68 };
            }
            0x80108B68 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B8)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[19] = p.r[17];
                cur_pc = if b_taken { 0x80108BA4 } else { 0x80108B80 };
            }
            0x80108B80 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047B6)) as i16 as i32) as u32;
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80108BA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x80108BA0 => {
                cyc += 1;
                p.r[19] = p.r[17];
                cur_pc = 0x80108BA4;
            }
            0x80108BA4 => {
                cyc += 2;
                p.r[18] = 0x0000000C;
                p.r[16] = p.r[22];
                cur_pc = 0x80108BAC;
            }
            0x80108BAC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = (p.r[4] as i32) <= 0;
                p.r[2] = p.r[22].wrapping_add(p.r[18]);
                p.cycles = cyc; p.pc = if b_taken { 0x80108C90 } else { 0x80108BBC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108bbc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80108BBC => {
                cyc += 4;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = if (p.r[4] as i32) < 4091 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80108C90 } else { 0x80108BCC };
            }
            0x80108BCC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 4091 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80108C90 } else { 0x80108BD4 };
            }
            0x80108BD4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80108C90 } else { 0x80108BDC };
            }
            0x80108BDC => {
                cyc += 7;
                p.r[5] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[21].wrapping_add(0x0000000C));
                p.r[2] = p.r[2].wrapping_add(0x00000040);
                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80108C90 } else { 0x80108BF8 };
            }
            0x80108BF8 => {
                cyc += 13;
                p.w8(p.r[5].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[2] = 0x00000040;
                p.w8(p.r[5].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000040);
                p.w32(p.r[21].wrapping_add(0x00000008), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000047BA)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000FF;
                cur_pc = if b_taken { 0x80108C40 } else { 0x80108C2C };
            }
            0x80108C2C => {
                cyc += 5;
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x000000C8;
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x00000032;
                cur_pc = 0x80108C54;
            }
            0x80108C40 => {
                cyc += 5;
                p.r[2] = 0x000000AA;
                p.w8(p.r[5].wrapping_add(0x00000004), p.r[2] as u8);
                p.r[2] = 0x000000B4;
                p.w8(p.r[5].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = 0x000000FF;
                cur_pc = 0x80108C54;
            }
            0x80108C54 => {
                cyc += 15;
                p.w8(p.r[5].wrapping_add(0x00000006), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16]);
                                p.w16(p.r[5].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r[22].wrapping_add(p.r[18]);
                p.w16(p.r[5].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[3]);
                                p.w16(p.r[5].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000001E0));
                p.w16(p.r[5].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[31] = 0x80108C90;
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x80108C90 => {
                cyc += 5;
                p.r[16] = p.r[16].wrapping_add(0x0000000C);
                p.r[2] = p.r[22].wrapping_add(0x000000B4);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x0000000C);
                if b_taken { p.cycles = cyc; p.pc = 0x80108BAC; return; }
                cur_pc = 0x80108CA4;
            }
            0x80108CA4 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000001D0));
                p.r[17] = p.r[17].wrapping_add(0x00000014);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x000001D0), p.r[8]);
                if b_taken { p.cycles = cyc; p.pc = 0x80108578; return; }
                cur_pc = 0x80108CBC;
            }
            0x80108CBC => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000224));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000220));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000021C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000218));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000214));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000020C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000208));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000204));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000200));
                p.r[29] = p.r[29].wrapping_add(0x00000228);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80108CF0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x80108D00;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80108D00 => {
                cyc += 2;
                p.r[31] = 0x80108D08;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x80108D08 => {
                cyc += 8;
                p.r[16] = p.r[16] << 2;
                p.r[3] = 0x00000050;
                p.r[3] = p.r[3].wrapping_sub(p.r[16]);
                p.r[3] = p.r[3] >> (p.r[2] & 31);
                p.r[6] = 0x80180000;
                p.r[6] = 0x801842D8;
                p.w32(p.r[28].wrapping_add(0x00000570), p.r[3]);
                p.r[3] = 0x00000000;
                cur_pc = 0x80108D28;
            }
            0x80108D28 => {
                cyc += 17;
                p.r[5] = 0x00000000;
                p.r[4] = p.r[6];
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x000042C4), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x000042C8), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000042CC), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000042D0), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x000042D4), 0u32);
                cur_pc = 0x80108D6C;
            }
            0x80108D6C => {
                cyc += 5;
                p.w32(p.r[4], 0u32);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80108D6C } else { 0x80108D80 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108D80 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000028);
                p.r[2] = if (p.r[3] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000028);
                cur_pc = if b_taken { 0x80108D28 } else { 0x80108D90 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108D90 => {
                cyc += 2;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = 0x00000050;
                cur_pc = 0x80108D98;
            }
            0x80108D98 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000047B8), p.r[3] as u16);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFEC);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80108D98 } else { 0x80108DB0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108DB0 => {
                cyc += 1;
                p.r[2] = 0x00000020;
                cur_pc = 0x80108DB4;
            }
            0x80108DB4 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00004774), 0u32 as u16);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE0);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80108DB4 } else { 0x80108DCC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108DCC => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x801848B4;
                p.r[4] = 0x00000000;
                cur_pc = 0x80108DDC;
            }
            0x80108DDC => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x0000488C), 0u32 as u16);
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80108E00; return; }
                cur_pc = 0x80108DF8;
            }
            0x80108DF8 => {
                cyc += 2;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[3], 0u32);
                p.cycles = cyc; p.pc = 0x80108E00; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80108e00(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80108E00 => {
                cyc += 5;
                p.r[3] = p.r[3].wrapping_add(0x00000030);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000030);
                if b_taken { p.cycles = cyc; p.pc = 0x80108DDC; return; }
                cur_pc = 0x80108E14;
            }
            0x80108E14 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184A80;
                p.r[3] = 0x00000000;
                cur_pc = 0x80108E24;
            }
            0x80108E24 => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00004A78), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00004A7A), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00004A7C), 0u32);
                p.r[2] = p.r32(p.r[4]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80108E60 } else { 0x80108E58 };
            }
            0x80108E58 => {
                cyc += 2;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[4], 0u32);
                cur_pc = 0x80108E60;
            }
            0x80108E60 => {
                cyc += 5;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x80108E24 } else { 0x80108E74 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108E74 => {
                cyc += 9;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184DC0;
                p.r[2] = (p.ram[0x61370] as i16 as i32) as u32;
                p.r[1] = 0x80180000;
                p.w8_ram(0x61375, 0, 0u32 as u8);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61378, 16, 0u32 as u16);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x80108EC0 } else { 0x80108E98 };
            }
            0x80108E98 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000564));
                                let b_taken = p.r[2] == 0u32;
                p.w16(p.r[3], 0u32 as u16);
                cur_pc = if b_taken { 0x80108EAC } else { 0x80108EA8 };
            }
            0x80108EA8 => {
                cyc += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80108EAC;
            }
            0x80108EAC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000568));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80108EC0 } else { 0x80108EBC };
            }
            0x80108EBC => {
                cyc += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80108EC0;
            }
            0x80108EC0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000011C));
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 0, 0u32 as u16);
                p.r[1] = 0x80180000;
                p.w16_ram(0x61385, 16, 0u32 as u16);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x80108F4C } else { 0x80108EDC };
            }
            0x80108EDC => {
                cyc += 2;
                p.r[4] = 0x00000001;
                p.r[3] = 0x00000000;
                cur_pc = 0x80108EE4;
            }
            0x80108EE4 => {
                cyc += 26;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004818), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004819), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x0000481A), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x0000481F), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x0000481B), p.r[4] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004823), 0u32 as u8);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000011C));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00004828), 0u32 as u16);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000012);
                cur_pc = if b_taken { 0x80108EE4 } else { 0x80108F4C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108F4C => {
                cyc += 2;
                p.r[31] = 0x80108F54;
                p.r[4] = 0x000002E3;
                p.cycles = cyc; p.pc = 0x8011526C; return;
            }
            0x80108F54 => {
                cyc += 2;
                p.r[31] = 0x80108F5C;
                p.r[4] = 0xFFFFFF8F;
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x80108F5C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80108F70 => {
                cyc += 1;
                p.r[2] = 0x000001B0;
                cur_pc = 0x80108F74;
            }
            0x80108F74 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000048B4), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFD0);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x80108F74 } else { 0x80108F8C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108F8C => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x80108F90;
            }
            0x80108F90 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00004A7C), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00004A80), 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x80108F90 } else { 0x80108FB8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108FB8 => {
                cyc += 8;
                p.r[2] = 0x000002A0;
                p.w32(p.r[28].wrapping_add(0x00000564), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000568), 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61374, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6139C, 0u32);
                p.w32(p.r[28].wrapping_add(0x0000056C), 0u32);
                cur_pc = 0x80108FD8;
            }
            0x80108FD8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00004B1C), 0u32);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE4);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x80108FD8 } else { 0x80108FF0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80108FF0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184AA8;
                cur_pc = 0x80108FFC;
            }
            0x80108FFC => {
                cyc += 5;
                p.w32(p.r[3], 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 23 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                if !b_taken { p.cycles = cyc; p.pc = 0x80109010; return; }
                cur_pc = 0x80108FFC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109010(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80109010 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180F30;
                cur_pc = 0x8010901C;
            }
            0x8010901C => {
                cyc += 5;
                p.w32(p.r[3], 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8010901C } else { 0x80109030 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109030 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109038 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.r[2] = 0x000008A4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[5] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x801090E4 } else { 0x8010905C };
            }
            0x8010905C => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 2213 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000F9;
                cur_pc = if b_taken { 0x801090A4 } else { 0x80109068 };
            }
            0x80109068 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 250 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801093F8; return; }
                cur_pc = 0x80109070;
            }
            0x80109070 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                cur_pc = if b_taken { 0x80109088 } else { 0x80109078 };
            }
            0x80109078 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801092C0; return; }
                cur_pc = 0x80109080;
            }
            0x80109080 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80109420; return;
            }
            0x80109088 => {
                cyc += 3;
                p.r[2] = 0x000008A1;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x000008A2;
                if b_taken { p.cycles = cyc; p.pc = 0x80109138; return; }
                cur_pc = 0x80109094;
            }
            0x80109094 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010918C; return; }
                cur_pc = 0x8010909C;
            }
            0x8010909C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80109420; return;
            }
            0x801090A4 => {
                cyc += 3;
                p.r[2] = 0x000008A9;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = if (p.r[5] as i32) < 2218 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8010923C; return; }
                cur_pc = 0x801090B0;
            }
            0x801090B0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000008A6;
                cur_pc = if b_taken { 0x801090C8 } else { 0x801090B8 };
            }
            0x801090B8 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80109230; return; }
                cur_pc = 0x801090C0;
            }
            0x801090C0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80109420; return;
            }
            0x801090C8 => {
                cyc += 3;
                p.r[2] = 0x00000913;
                let b_taken = p.r[5] == p.r[2];
                p.r[2] = 0x00000915;
                if b_taken { p.cycles = cyc; p.pc = 0x80109290; return; }
                cur_pc = 0x801090D4;
            }
            0x801090D4 => {
                cyc += 2;
                let b_taken = p.r[5] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x801092F0; return; }
                cur_pc = 0x801090DC;
            }
            0x801090DC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80109420; return;
            }
            0x801090E4 => {
                cyc += 3;
                p.r[17] = 0x00000000;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184AA8;
                cur_pc = 0x801090F0;
            }
            0x801090F0 => {
                cyc += 2;
                p.r[31] = 0x801090F8;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x801090F8 => {
                cyc += 4;
                p.w32(p.r[16], p.r[2]);
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x80109108;
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x80109108 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = if (p.r[17] as i32) < 23 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80109420; return; }
                cur_pc = 0x80109130;
            }
            0x80109130 => {
                cyc += 2;
                cur_pc = 0x801090F0;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109138(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80109138 => {
                cyc += 3;
                p.r[17] = 0x00000000;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80180F30;
                cur_pc = 0x80109144;
            }
            0x80109144 => {
                cyc += 2;
                p.r[31] = 0x8010914C;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x8010914C => {
                cyc += 4;
                p.w32(p.r[16], p.r[2]);
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x8010915C;
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x8010915C => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = if (p.r[17] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80109420; return; }
                cur_pc = 0x80109184;
            }
            0x80109184 => {
                cyc += 2;
                cur_pc = 0x80109144;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010918C => {
                cyc += 3;
                p.r[19] = 0x00000001;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184860;
                cur_pc = 0x80109198;
            }
            0x80109198 => {
                cyc += 2;
                p.r[31] = 0x801091A0;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x801091A0 => {
                cyc += 4;
                p.w32(p.r[16], p.r[2]);
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x801091B0;
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x801091B0 => {
                cyc += 30;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = 0x000008A2;
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[19]);
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x000000B4), p.r[19]);
                p.r[2] = p.r32(p.r[16]);
                                p.w16(p.r[2].wrapping_add(0x000000B8), 0u32 as u16);
                p.r[2] = p.r32(p.r[16]);
                                p.w16(p.r[2].wrapping_add(0x000000BA), 0u32 as u16);
                p.r[3] = p.r32(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000558), p.r[18]);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[2] = 0x00000028;
                p.w16(p.r[3].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80109420; return; }
                cur_pc = 0x80109228;
            }
            0x80109228 => {
                cyc += 2;
                cur_pc = 0x80109198;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109230 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000554), p.r[18]);
                p.cycles = cyc; p.pc = 0x80109420; return;
            }
            0x8010923C => {
                cyc += 3;
                p.r[17] = 0x00000000;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184A68;
                cur_pc = 0x80109248;
            }
            0x80109248 => {
                cyc += 2;
                p.r[31] = 0x80109250;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80109250 => {
                cyc += 4;
                p.w32(p.r[16], p.r[2]);
                p.r[4] = p.r32(p.r[16]);
                p.r[31] = 0x80109260;
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x80109260 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[16]);
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80109420; return; }
                cur_pc = 0x80109288;
            }
            0x80109288 => {
                cyc += 2;
                cur_pc = 0x80109248;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109290 => {
                cyc += 2;
                p.r[31] = 0x80109298;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80109298 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000564), p.r[4]);
                p.r[31] = 0x801092A8;
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x801092A8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000564));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.cycles = cyc; p.pc = 0x80109420; return;
            }
            0x801092C0 => {
                cyc += 2;
                p.r[31] = 0x801092C8;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x801092C8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000568), p.r[2]);
                p.r[31] = 0x801092D4;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x801092D4 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.cycles = cyc; p.pc = 0x80109420; return;
            }
            0x801092F0 => {
                cyc += 2;
                p.r[31] = 0x801092F8;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x801092F8 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x6139C, p.r[2]);
                p.r[31] = 0x80109308;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109308(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80109308 => {
                cyc += 48;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = 0x000008A2;
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                p.r[3] = 0x00000001;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                                p.w32(p.r[2].wrapping_add(0x000000B4), p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                                p.w16(p.r[2].wrapping_add(0x000000B8), 0u32 as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6139C];
                                p.w16(p.r[2].wrapping_add(0x000000BA), 0u32 as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x6139C];
                p.r[2] = 0x00000050;
                p.w16(p.r[3].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[3] = 0x00000028;
                p.r[2] = 0xFFFFFFD8;
                p.r[1] = 0x80180000;
                p.w32_ram(0x6138F, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61390, p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61391, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61392, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61393, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61394, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61395, p.r[2]);
                cur_pc = 0x801093C8;
            }
            0x801093C8 => {
                cyc += 12;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61396, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61397, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61398, p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61399, 0u32);
                p.r[1] = 0x80180000;
                p.w32_ram(0x6139A, 0u32);
                cur_pc = 0x80109420;
            }
            0x801093F8 => {
                cyc += 2;
                p.r[31] = 0x80109400;
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x80109400 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.w32(p.r[28].wrapping_add(0x0000056C), p.r[4]);
                p.r[31] = 0x80109410;
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x80109410 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x0000011C), p.r[18]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                cur_pc = 0x80109420;
            }
            0x80109420 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109440 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80184B1C;
                p.r[3] = 0x00000000;
                cur_pc = 0x80109450;
            }
            0x80109450 => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004B04), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004B05), 0u32 as u8);
                p.r[2] = p.r32(p.r[5]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010948C } else { 0x80109484 };
            }
            0x80109484 => {
                cyc += 2;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[5], 0u32);
                cur_pc = 0x8010948C;
            }
            0x8010948C => {
                cyc += 5;
                p.r[5] = p.r[5].wrapping_add(0x0000001C);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000001C);
                cur_pc = if b_taken { 0x80109450 } else { 0x801094A0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801094A0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184AA8;
                cur_pc = 0x801094AC;
            }
            0x801094AC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801094C8 } else { 0x801094BC };
            }
            0x801094BC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[3]);
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x801094C8;
            }
            0x801094C8 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 23 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801094AC } else { 0x801094D8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801094D8 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180F30;
                cur_pc = 0x801094E4;
            }
            0x801094E4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80109500 } else { 0x801094F4 };
            }
            0x801094F4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[3]);
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80109500;
            }
            0x80109500 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801094E4 } else { 0x80109510 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109510 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109518 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[5];
                p.r[6] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                let b_taken = p.r[6] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                cur_pc = if b_taken { 0x80109574 } else { 0x80109548 };
            }
            0x80109548 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16]) as u32;
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[17] = p.r[16].wrapping_add(0x000006DC);
                p.r[20] = p.r[16].wrapping_add(0x0000009C);
                p.r[19] = p.r[2].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80109568;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80109568 => {
                cyc += 3;
                p.r[18] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.cycles = cyc; p.pc = 0x80109598; return;
            }
            0x80109574 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[17] = p.r[16].wrapping_add(0x0000071C);
                p.r[20] = p.r[16].wrapping_add(0x0000006C);
                p.r[19] = p.r[2].wrapping_add(0x00000032);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80109594;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x80109594 => {
                cyc += 1;
                p.r[18] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.cycles = cyc; p.pc = 0x80109598; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109598(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80109598 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2].wrapping_add(0x00000018);
                p.r[31] = 0x801095C4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EF340; return;
            }
            0x801095C4 => {
                cyc += 2;
                p.r[31] = 0x801095CC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x801095CC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x801095E4 } else { 0x801095D4 };
            }
            0x801095D4 => {
                cyc += 2;
                p.r[31] = 0x801095DC;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x801095DC => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = 0x801095F0;
            }
            0x801095E4 => {
                cyc += 2;
                p.r[31] = 0x801095EC;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x801095EC => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = 0x801095F0;
            }
            0x801095F0 => {
                cyc += 8;
                p.r[4] = p.r[21] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[5] = p.r[19] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[18] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x80109610;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x801096F4; return;
            }
            0x80109610 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80109620 } else { 0x8010961C };
            }
            0x8010961C => {
                cyc += 1;
                p.w8(p.r[20].wrapping_add(0x00000009), p.r[2] as u8);
                cur_pc = 0x80109620;
            }
            0x80109620 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109648 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = 0x00000000;
                cur_pc = 0x80109650;
            }
            0x80109650 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004B0C)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x8010967C } else { 0x80109668 };
            }
            0x80109668 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x0000001C);
                cur_pc = if b_taken { 0x80109650 } else { 0x80109678 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109678 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8010967C;
            }
            0x8010967C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109684 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000013;
                p.r[3] = 0x00000000;
                cur_pc = 0x80109690;
            }
            0x80109690 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00004B04)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[6];
                cur_pc = if b_taken { 0x801096D8 } else { 0x801096A8 };
            }
            0x801096A8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00004B05)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801096D8 } else { 0x801096C0 };
            }
            0x801096C0 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004B08)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == p.r[4];
                p.r[2] = p.r[5];
                cur_pc = if b_taken { 0x801096EC } else { 0x801096D8 };
            }
            0x801096D8 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000001C);
                cur_pc = if b_taken { 0x80109690 } else { 0x801096E8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801096E8 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x801096EC;
            }
            0x801096EC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801096F4 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[6];
                p.r[4] = p.r[4] << 24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = 0x00000003;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                let b_taken = p.r[16] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.cycles = cyc; p.pc = if b_taken { 0x8010983C } else { 0x80109734 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109734(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80109734 => {
                cyc += 3;
                p.r[2] = 0x00000065;
                let b_taken = p.r[16] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80109A5C; return; }
                cur_pc = 0x80109740;
            }
            0x80109740 => {
                cyc += 2;
                p.r[31] = 0x80109748;
                p.cycles = cyc; p.pc = 0x80109648; return;
            }
            0x80109748 => {
                cyc += 3;
                p.r[19] = p.r[2];
                let b_taken = (p.r[19] as i32) < 0;
                p.r[2] = p.r[19] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x80109A64; return; }
                cur_pc = 0x80109754;
            }
            0x80109754 => {
                cyc += 25;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B08), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B0A), p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B0E), p.r[21] as u16);
                p.r[3] = p.r32(p.r[18]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80184B10;
                p.r[17] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[17], p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x801097B8;
                p.cycles = cyc; p.pc = 0x80109E84; return;
            }
            0x801097B8 => {
                cyc += 3;
                p.r[4] = p.r[2];
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x80109804 } else { 0x801097C4 };
            }
            0x801097C4 => {
                cyc += 16;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184AA8;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00004B1C), p.r[3]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004B1C));
                p.r[5] = p.r[17];
                p.r[6] = 0x0000000C;
                p.r[31] = 0x80109804;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80109804 => {
                cyc += 14;
                p.r[2] = 0x0000000F;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B06), p.r[2] as u8);
                p.r[2] = 0x0000012C;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B04), p.r[2] as u8);
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80109A70; return;
            }
            0x8010983C => {
                cyc += 2;
                p.r[31] = 0x80109844;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80109684; return;
            }
            0x80109844 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[19] = p.r[2];
                cur_pc = if b_taken { 0x8010994C } else { 0x8010984C };
            }
            0x8010984C => {
                cyc += 14;
                p.r[2] = p.r[19] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[17] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w8(p.r[1].wrapping_add(0x00004B05), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), 0u32 as u16);
                p.r[31] = 0x80109884;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80109884 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801098A0 } else { 0x80109890 };
            }
            0x80109890 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184B10;
                p.r[31] = 0x801098A0;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x800D4504; return;
            }
            0x801098A0 => {
                cyc += 2;
                p.r[31] = 0x801098A8;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x801098A8 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x801098C4 } else { 0x801098B4 };
            }
            0x801098B4 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184B10;
                p.r[31] = 0x801098C4;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x800D5584; return;
            }
            0x801098C4 => {
                cyc += 2;
                p.r[31] = 0x801098CC;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x801098CC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[16];
                cur_pc = if b_taken { 0x801098E4 } else { 0x801098D4 };
            }
            0x801098D4 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184B10;
                p.r[31] = 0x801098E4;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = 0x800D6698; return;
            }
            0x801098E4 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00004B0A)) as i16 as i32) as u32;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184B10;
                p.r[16] = p.r[17].wrapping_add(p.r[16]);
                p.r[4] = p.r[16];
                p.r[31] = 0x80109908;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8010B5C4; return;
            }
            0x80109908 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004B18));
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_add(0x000000F0);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w32(p.r[1].wrapping_add(0x00004B18), p.r[2]);
                p.r[31] = 0x80109930;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111888; return;
            }
            0x80109930 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004B1C));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80109A70; return;
            }
            0x8010994C => {
                cyc += 2;
                p.r[31] = 0x80109954;
                p.cycles = cyc; p.pc = 0x80109648; return;
            }
            0x80109954 => {
                cyc += 3;
                p.r[19] = p.r[2];
                let b_taken = (p.r[19] as i32) < 0;
                p.r[2] = p.r[19] << 3;
                if b_taken { p.cycles = cyc; p.pc = 0x80109A64; return; }
                cur_pc = 0x80109960;
            }
            0x80109960 => {
                cyc += 25;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[16] = p.r[2] << 2;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B08), p.r[17] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B0A), p.r[20] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B0E), p.r[21] as u16);
                p.r[3] = p.r32(p.r[18]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80184B10;
                p.r[17] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[17], p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x801099C4;
                p.cycles = cyc; p.pc = 0x80109EC4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801099c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801099C4 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[2] = if p.r[4] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x80109A6C } else { 0x801099D4 };
            }
            0x801099D4 => {
                cyc += 16;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180F30;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00004B1C), p.r[3]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004B1C));
                p.r[5] = p.r[17];
                p.r[6] = 0x0000000C;
                p.r[31] = 0x80109A14;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x80109A14 => {
                cyc += 18;
                p.r[2] = 0x00007FFF;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B06), p.r[2] as u8);
                p.r[2] = 0x00000013;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B04), p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B05), p.r[2] as u8);
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                cur_pc = 0x80109A70;
            }
            0x80109A5C => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w16_ram(0x612BC, 0, 0u32 as u16);
                cur_pc = 0x80109A64;
            }
            0x80109A64 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x80109A74;
            }
            0x80109A6C => {
                cyc += 1;
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                cur_pc = 0x80109A70;
            }
            0x80109A70 => {
                cyc += 1;
                p.r[2] = p.r[2] & 0xFF;
                cur_pc = 0x80109A74;
            }
            0x80109A74 => {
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
            0x80109A9C => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80184B04;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r8(p.r[16]) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = 0x00000014;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x80109B0C } else { 0x80109AEC };
            }
            0x80109AEC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 260 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80109B0C } else { 0x80109B08 };
            }
            0x80109B08 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x80109B0C;
            }
            0x80109B0C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[3] = 0x00000013;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80109B44 } else { 0x80109B24 };
            }
            0x80109B24 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 32727 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80109B44 } else { 0x80109B40 };
            }
            0x80109B40 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x80109B44;
            }
            0x80109B44 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[7] = p.r8(p.r[16]) as u32;
                p.r[18] = p.r[16].wrapping_add(0x0000000C);
                p.r[4] = p.r[18];
                p.r[6] = 0x0000000C;
                p.r[7] = p.r[7] << 24;
                p.r[31] = 0x80109B70;
                p.r[7] = ((p.r[7] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x800D6FD8; return;
            }
            0x80109B70 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[17] = p.r[2];
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE2);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[3]);
                let b_taken = p.r[17] == 0u32;
                p.r[2] = 0x00000008;
                if b_taken { p.cycles = cyc; p.pc = 0x80109D3C; return; }
                cur_pc = 0x80109B88;
            }
            0x80109B88 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80109D3C; return; }
                cur_pc = 0x80109B90;
            }
            0x80109B90 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[3] = 0x00000014;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80109C08 } else { 0x80109BA8 };
            }
            0x80109BA8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80109BC4;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x80109BC4 => {
                cyc += 12;
                p.r[4] = p.r[17];
                p.r[2] = 0x80160000;
                p.r[2] = 0x8016292C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x0000000F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80109BF4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            0x80109BF4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80109C08 } else { 0x80109C04 };
            }
            0x80109C04 => {
                cyc += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80109C08;
            }
            0x80109C08 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[3] = 0x00000013;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x80109D38; return; }
                cur_pc = 0x80109C20;
            }
            0x80109C20 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[17] = p.r[16].wrapping_add(0x0000000C);
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80109C40;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109c40(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80109C40 => {
                cyc += 2;
                p.r[31] = 0x80109C48;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80109C48 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80109C5C } else { 0x80109C54 };
            }
            0x80109C54 => {
                cyc += 2;
                p.r[31] = 0x80109C5C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D4504; return;
            }
            0x80109C5C => {
                cyc += 2;
                p.r[31] = 0x80109C64;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80109C64 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80109C78 } else { 0x80109C70 };
            }
            0x80109C70 => {
                cyc += 2;
                p.r[31] = 0x80109C78;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D5584; return;
            }
            0x80109C78 => {
                cyc += 2;
                p.r[31] = 0x80109C80;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x80109C80 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80109C94 } else { 0x80109C8C };
            }
            0x80109C8C => {
                cyc += 2;
                p.r[31] = 0x80109C94;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D6698; return;
            }
            0x80109C94 => {
                cyc += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r[17];
                p.r[6] = 0x00000001;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80109CAC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8010B5C4; return;
            }
            0x80109CAC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[17] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80109CC8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80109CC8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80109D20 } else { 0x80109CD8 };
            }
            0x80109CD8 => {
                cyc += 2;
                p.r[31] = 0x80109CE0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80109CE0 => {
                cyc += 4;
                p.r[4] = p.r[17];
                p.w8(p.r[2].wrapping_add(0x000007CE), 0u32 as u8);
                p.r[31] = 0x80109CF0;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80109CF0 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[2].wrapping_add(0x000007EA)) as u32;
                p.r[4] = p.r[17];
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[2].wrapping_add(0x000007EA), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007EA)) as u32;
                p.r[31] = 0x80109D0C;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x80109D0C => {
                cyc += 5;
                p.r[3] = p.r16(p.r[2].wrapping_add(0x000007DC)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[2].wrapping_add(0x000007DC), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007DC)) as u32;
                cur_pc = 0x80109D20;
            }
            0x80109D20 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80109D34 } else { 0x80109D30 };
            }
            0x80109D30 => {
                cyc += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                cur_pc = 0x80109D34;
            }
            0x80109D34 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000001), 0u32 as u8);
                cur_pc = 0x80109D38;
            }
            0x80109D38 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000008), 0u32 as u16);
                cur_pc = 0x80109D3C;
            }
            0x80109D3C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109D58 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = 0x80184B1C;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = 0x80184B0C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x80184B18;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                cur_pc = 0x80109D8C;
            }
            0x80109D8C => {
                cyc += 4;
                p.r[2] = (p.r16(p.r[19]) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80109DFC; return; }
                cur_pc = 0x80109D9C;
            }
            0x80109D9C => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00004B0E)) as i16 as i32) as u32;
                p.r[4] = p.r32(p.r[18]);
                                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x80109DD4 } else { 0x80109DBC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109dbc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80109DBC => {
                cyc += 2;
                p.r[31] = 0x80109DC4;
                p.r[6] = 0x0000005A;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x80109DC4 => {
                cyc += 4;
                p.w32(p.r[18], p.r[2]);
                p.r[3] = p.r32(p.r[16]);
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                cur_pc = 0x80109DD4;
            }
            0x80109DD4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[19]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), p.r[2] as u16);
                p.r[31] = 0x80109DF4;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x80109A9C; return;
            }
            0x80109DF4 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x0000001C);
                cur_pc = 0x80109E48;
            }
            0x80109DFC => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16]);
                                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x80109E44 } else { 0x80109E0C };
            }
            0x80109E0C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80109E44 } else { 0x80109E14 };
            }
            0x80109E14 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000013;
                cur_pc = if b_taken { 0x80109E44 } else { 0x80109E24 };
            }
            0x80109E24 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00004B04)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80109E44 } else { 0x80109E3C };
            }
            0x80109E3C => {
                cyc += 2;
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[16], 0u32);
                cur_pc = 0x80109E44;
            }
            0x80109E44 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x0000001C);
                cur_pc = 0x80109E48;
            }
            0x80109E48 => {
                cyc += 6;
                p.r[19] = p.r[19].wrapping_add(0x0000001C);
                p.r[18] = p.r[18].wrapping_add(0x0000001C);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000001C);
                if b_taken { p.cycles = cyc; p.pc = 0x80109D8C; return; }
                cur_pc = 0x80109E60;
            }
            0x80109E60 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109E84 => {
                cyc += 3;
                p.r[3] = 0x00000000;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184AA8;
                cur_pc = 0x80109E90;
            }
            0x80109E90 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80109EBC } else { 0x80109EA8 };
            }
            0x80109EA8 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 23 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80109E90 } else { 0x80109EB8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109EB8 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80109EBC;
            }
            0x80109EBC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109EC4 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180F30;
                cur_pc = 0x80109ED0;
            }
            0x80109ED0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80109EF8 } else { 0x80109EE0 };
            }
            0x80109EE0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[3]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x80109F0C } else { 0x80109EF8 };
            }
            0x80109EF8 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80109ED0 } else { 0x80109F08 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109F08 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80109F0C;
            }
            0x80109F0C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109F14 => {
                cyc += 3;
                p.r[3] = 0x00000000;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184860;
                p.cycles = cyc; p.pc = 0x80109F20; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109f20(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80109F20 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80109F4C } else { 0x80109F38 };
            }
            0x80109F38 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80109F20 } else { 0x80109F48 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109F48 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80109F4C;
            }
            0x80109F4C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109F54 => {
                cyc += 3;
                p.r[3] = 0x00000000;
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184A68;
                cur_pc = 0x80109F60;
            }
            0x80109F60 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4]);
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3];
                cur_pc = if b_taken { 0x80109F8C } else { 0x80109F78 };
            }
            0x80109F78 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80109F60 } else { 0x80109F88 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80109F88 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x80109F8C;
            }
            0x80109F8C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80109F94 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.r[23] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.r[30] = p.r[6];
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8010A004; return; }
                cur_pc = 0x80109FD8;
            }
            0x80109FD8 => {
                cyc += 2;
                p.r[31] = 0x80109FE0;
                p.cycles = cyc; p.pc = 0x8011EDC4; return;
            }
            0x80109FE0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A014; return; }
                cur_pc = 0x80109FEC;
            }
            0x80109FEC => {
                cyc += 2;
                p.r[31] = 0x80109FF4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x80109FF4 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.w32(p.r[23], p.r[2]);
                p.cycles = cyc; p.pc = 0x8010A278; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

