// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8010B1BC {
        if v_pc < 0x8010A8E4 {
            if v_pc >= 0x8010A004 && v_pc <= 0x8010A12C { f_8010a004(p); return; }
            if v_pc >= 0x8010A134 && v_pc <= 0x8010A248 { f_8010a134(p); return; }
            if v_pc >= 0x8010A250 && v_pc <= 0x8010A3DC { f_8010a250(p); return; }
            if v_pc >= 0x8010A3E0 && v_pc <= 0x8010A4F4 { f_8010a3e0(p); return; }
            if v_pc >= 0x8010A4FC && v_pc <= 0x8010A638 { f_8010a4fc(p); return; }
            if v_pc >= 0x8010A64C && v_pc <= 0x8010A8D8 { f_8010a64c(p); return; }
        } else {
            if v_pc >= 0x8010A8E4 && v_pc <= 0x8010AA98 { f_8010a8e4(p); return; }
            if v_pc >= 0x8010AAA8 && v_pc <= 0x8010ABE8 { f_8010aaa8(p); return; }
            if v_pc >= 0x8010ABF0 && v_pc <= 0x8010ACFC { f_8010abf0(p); return; }
            if v_pc >= 0x8010AD0C && v_pc <= 0x8010AE44 { f_8010ad0c(p); return; }
            if v_pc >= 0x8010AE58 && v_pc <= 0x8010B034 { f_8010ae58(p); return; }
            if v_pc >= 0x8010B058 && v_pc <= 0x8010B1B4 { f_8010b058(p); return; }
        }
    } else {
        if v_pc < 0x8010B9EC {
            if v_pc >= 0x8010B1BC && v_pc <= 0x8010B32C { f_8010b1bc(p); return; }
            if v_pc >= 0x8010B380 && v_pc <= 0x8010B4A8 { f_8010b380(p); return; }
            if v_pc >= 0x8010B4B0 && v_pc <= 0x8010B61C { f_8010b4b0(p); return; }
            if v_pc >= 0x8010B620 && v_pc <= 0x8010B748 { f_8010b620(p); return; }
            if v_pc >= 0x8010B750 && v_pc <= 0x8010B8A0 { f_8010b750(p); return; }
            if v_pc >= 0x8010B8B8 && v_pc <= 0x8010B9DC { f_8010b8b8(p); return; }
        } else {
            if v_pc >= 0x8010B9EC && v_pc <= 0x8010BB40 { f_8010b9ec(p); return; }
            if v_pc >= 0x8010BB44 && v_pc <= 0x8010BC94 { f_8010bb44(p); return; }
            if v_pc >= 0x8010BCAC && v_pc <= 0x8010BDB8 { f_8010bcac(p); return; }
            if v_pc >= 0x8010BDE8 && v_pc <= 0x8010BEE0 { f_8010bde8(p); return; }
            if v_pc >= 0x8010BEE4 && v_pc <= 0x8010BFB8 { f_8010bee4(p); return; }
            if v_pc >= 0x8010BFC4 && v_pc <= 0x8010BFF8 { f_8010bfc4(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8010a004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010A004 => {
                cyc += 2;
                p.r[31] = 0x8010A00C;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A00C => {
                cyc += 2;
                cur_pc = 0x8010A01C;
            }
            0x8010A014 => {
                cyc += 2;
                p.r[31] = 0x8010A01C;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010A01C => {
                cyc += 2;
                p.r[31] = 0x8010A024;
                p.r[19] = p.r[2].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x8010A024 => {
                cyc += 4;
                p.r[22] = p.r[2];
                p.w32(p.r[23], 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A154; return; }
                cur_pc = 0x8010A034;
            }
            0x8010A034 => {
                cyc += 2;
                p.r[31] = 0x8010A03C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010A03C => {
                cyc += 4;
                p.r[16] = p.r[2];
                p.r[18] = p.r[16].wrapping_add(0x000000A8);
                let b_taken = p.r[18] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A144; return; }
                cur_pc = 0x8010A04C;
            }
            0x8010A04C => {
                cyc += 2;
                p.r[31] = 0x8010A054;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010A054 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A144; return; }
                cur_pc = 0x8010A064;
            }
            0x8010A064 => {
                cyc += 18;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[19]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A0BC } else { 0x8010A0AC };
            }
            0x8010A0AC => {
                cyc += 2;
                p.r[31] = 0x8010A0B4;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A0B4 => {
                cyc += 2;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                cur_pc = 0x8010A0C8;
            }
            0x8010A0BC => {
                cyc += 2;
                p.r[31] = 0x8010A0C4;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010A0C4 => {
                cyc += 1;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                cur_pc = 0x8010A0C8;
            }
            0x8010A0C8 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8010A0D4;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8010A0D4 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[4] as i32) < 12 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A144; return; }
                cur_pc = 0x8010A0E8;
            }
            0x8010A0E8 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x8010A0F8 } else { 0x8010A0F4 };
            }
            0x8010A0F4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010A0F8;
            }
            0x8010A0F8 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010A104 } else { 0x8010A100 };
            }
            0x8010A100 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010A104;
            }
            0x8010A104 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 8001 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8010A144; return; }
                cur_pc = 0x8010A110;
            }
            0x8010A110 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A144; return; }
                cur_pc = 0x8010A118;
            }
            0x8010A118 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A144; return; }
                cur_pc = 0x8010A12C;
            }
            0x8010A12C => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[4] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x8010A13C } else { 0x8010A134 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a134(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010A134 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A144 } else { 0x8010A13C };
            }
            0x8010A13C => {
                cyc += 2;
                p.r[20] = p.r[4];
                p.w32(p.r[23], p.r[18]);
                cur_pc = 0x8010A144;
            }
            0x8010A144 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A034; return; }
                cur_pc = 0x8010A154;
            }
            0x8010A154 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A278; return; }
                cur_pc = 0x8010A15C;
            }
            0x8010A15C => {
                cyc += 2;
                p.r[31] = 0x8010A164;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x8010A164 => {
                cyc += 4;
                p.r[22] = p.r[2];
                p.w32(p.r[23], 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A278; return; }
                cur_pc = 0x8010A174;
            }
            0x8010A174 => {
                cyc += 1;
                p.r[16] = p.r[30] & 0xFF;
                cur_pc = 0x8010A178;
            }
            0x8010A178 => {
                cyc += 2;
                p.r[31] = 0x8010A180;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A180 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[18] = p.r[4].wrapping_add(0x000000A8);
                let b_taken = p.r[18] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A268; return; }
                cur_pc = 0x8010A190;
            }
            0x8010A190 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8010A1A0 } else { 0x8010A198 };
            }
            0x8010A198 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x8010A268; return; }
                cur_pc = 0x8010A1A0;
            }
            0x8010A1A0 => {
                cyc += 17;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[19]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8010A1F4 } else { 0x8010A1E4 };
            }
            0x8010A1E4 => {
                cyc += 2;
                p.r[31] = 0x8010A1EC;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A1EC => {
                cyc += 2;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                cur_pc = 0x8010A200;
            }
            0x8010A1F4 => {
                cyc += 2;
                p.r[31] = 0x8010A1FC;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010A1FC => {
                cyc += 1;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                cur_pc = 0x8010A200;
            }
            0x8010A200 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8010A20C;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8010A20C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[4] as i32) < 12 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A268; return; }
                cur_pc = 0x8010A220;
            }
            0x8010A220 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x8010A230 } else { 0x8010A22C };
            }
            0x8010A22C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010A230;
            }
            0x8010A230 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010A23C } else { 0x8010A238 };
            }
            0x8010A238 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010A23C;
            }
            0x8010A23C => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 8001 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x8010A268; return; }
                cur_pc = 0x8010A248;
            }
            0x8010A248 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010A268 } else { 0x8010A250 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a250(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010A250 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[4] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8010A260 } else { 0x8010A258 };
            }
            0x8010A258 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A268 } else { 0x8010A260 };
            }
            0x8010A260 => {
                cyc += 2;
                p.r[20] = p.r[4];
                p.w32(p.r[23], p.r[18]);
                cur_pc = 0x8010A268;
            }
            0x8010A268 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A178; return; }
                cur_pc = 0x8010A278;
            }
            0x8010A278 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010A2AC => {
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
                cur_pc = if b_taken { 0x8010A31C } else { 0x8010A2F0 };
            }
            0x8010A2F0 => {
                cyc += 2;
                p.r[31] = 0x8010A2F8;
                p.cycles = cyc; p.pc = 0x8011EDC4; return;
            }
            0x8010A2F8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010A32C } else { 0x8010A304 };
            }
            0x8010A304 => {
                cyc += 2;
                p.r[31] = 0x8010A30C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A30C => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.w32(p.r[23], p.r[2]);
                p.cycles = cyc; p.pc = 0x8010A578; return;
            }
            0x8010A31C => {
                cyc += 2;
                p.r[31] = 0x8010A324;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A324 => {
                cyc += 2;
                cur_pc = 0x8010A334;
            }
            0x8010A32C => {
                cyc += 2;
                p.r[31] = 0x8010A334;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010A334 => {
                cyc += 2;
                p.r[31] = 0x8010A33C;
                p.r[19] = p.r[2].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x8010A33C => {
                cyc += 4;
                p.r[22] = p.r[2];
                p.w32(p.r[23], 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A458; return; }
                cur_pc = 0x8010A34C;
            }
            0x8010A34C => {
                cyc += 2;
                p.r[31] = 0x8010A354;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010A354 => {
                cyc += 4;
                p.r[16] = p.r[2];
                p.r[18] = p.r[16].wrapping_add(0x000000A8);
                let b_taken = p.r[18] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A448; return; }
                cur_pc = 0x8010A364;
            }
            0x8010A364 => {
                cyc += 2;
                p.r[31] = 0x8010A36C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010A36C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A448; return; }
                cur_pc = 0x8010A37C;
            }
            0x8010A37C => {
                cyc += 18;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[19]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A3D4 } else { 0x8010A3C4 };
            }
            0x8010A3C4 => {
                cyc += 2;
                p.r[31] = 0x8010A3CC;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A3CC => {
                cyc += 2;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x8010A3E0; return;
            }
            0x8010A3D4 => {
                cyc += 2;
                p.r[31] = 0x8010A3DC;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            0x8010A3DC => {
                cyc += 1;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x8010A3E0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a3e0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010A3E0 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8010A3EC;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8010A3EC => {
                cyc += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[3] as i32) < -11 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A448 } else { 0x8010A400 };
            }
            0x8010A400 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010A410 } else { 0x8010A40C };
            }
            0x8010A40C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010A410;
            }
            0x8010A410 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010A41C } else { 0x8010A418 };
            }
            0x8010A418 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010A41C;
            }
            0x8010A41C => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 8001 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8010A448 } else { 0x8010A428 };
            }
            0x8010A428 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A448 } else { 0x8010A430 };
            }
            0x8010A430 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[3] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8010A440 } else { 0x8010A438 };
            }
            0x8010A438 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A448 } else { 0x8010A440 };
            }
            0x8010A440 => {
                cyc += 2;
                p.r[20] = p.r[3];
                p.w32(p.r[23], p.r[18]);
                cur_pc = 0x8010A448;
            }
            0x8010A448 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A34C; return; }
                cur_pc = 0x8010A458;
            }
            0x8010A458 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A578; return; }
                cur_pc = 0x8010A460;
            }
            0x8010A460 => {
                cyc += 2;
                p.r[31] = 0x8010A468;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x8010A468 => {
                cyc += 4;
                p.r[22] = p.r[2];
                p.w32(p.r[23], 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A578; return; }
                cur_pc = 0x8010A478;
            }
            0x8010A478 => {
                cyc += 1;
                p.r[16] = p.r[30] & 0xFF;
                cur_pc = 0x8010A47C;
            }
            0x8010A47C => {
                cyc += 2;
                p.r[31] = 0x8010A484;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A484 => {
                cyc += 3;
                p.r[4] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                p.r[18] = p.r[4].wrapping_add(0x000000A8);
                cur_pc = if b_taken { 0x8010A498 } else { 0x8010A490 };
            }
            0x8010A490 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x8010A568; return; }
                cur_pc = 0x8010A498;
            }
            0x8010A498 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A568; return; }
                cur_pc = 0x8010A4A0;
            }
            0x8010A4A0 => {
                cyc += 17;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[19]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8010A4F4 } else { 0x8010A4E4 };
            }
            0x8010A4E4 => {
                cyc += 2;
                p.r[31] = 0x8010A4EC;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A4EC => {
                cyc += 2;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x8010A500; return;
            }
            0x8010A4F4 => {
                cyc += 2;
                p.r[31] = 0x8010A4FC;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a4fc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010A4FC => {
                cyc += 1;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                cur_pc = 0x8010A500;
            }
            0x8010A500 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8010A50C;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80153FE4; return;
            }
            0x8010A50C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[3] as i32) < -11 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A568 } else { 0x8010A520 };
            }
            0x8010A520 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010A530 } else { 0x8010A52C };
            }
            0x8010A52C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010A530;
            }
            0x8010A530 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010A53C } else { 0x8010A538 };
            }
            0x8010A538 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010A53C;
            }
            0x8010A53C => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 8001 { 1 } else { 0 };
                cur_pc = if b_taken { 0x8010A568 } else { 0x8010A548 };
            }
            0x8010A548 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A568 } else { 0x8010A550 };
            }
            0x8010A550 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[3] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x8010A560 } else { 0x8010A558 };
            }
            0x8010A558 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010A568 } else { 0x8010A560 };
            }
            0x8010A560 => {
                cyc += 2;
                p.r[20] = p.r[3];
                p.w32(p.r[23], p.r[18]);
                cur_pc = 0x8010A568;
            }
            0x8010A568 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A47C; return; }
                cur_pc = 0x8010A578;
            }
            0x8010A578 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010A5AC => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = 0x00000000;
                cur_pc = 0x8010A5B4;
            }
            0x8010A5B4 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004774)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = p.r[3] << 16;
                cur_pc = if b_taken { 0x8010A5D4 } else { 0x8010A5CC };
            }
            0x8010A5CC => {
                cyc += 2;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x8010A5E8;
            }
            0x8010A5D4 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x8010A5B4 } else { 0x8010A5E4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010A5E4 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8010A5E8;
            }
            0x8010A5E8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010A5F0 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8010A638 } else { 0x8010A61C };
            }
            0x8010A61C => {
                cyc += 5;
                p.r[4] = p.r16(p.r[4]) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010A630;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB50; return;
            }
            0x8010A630 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010A64C; return;
            }
            0x8010A638 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010A64C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CB70; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a64c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010A64C => {
                cyc += 2;
                p.r[31] = 0x8010A654;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x8010A5AC; return;
            }
            0x8010A654 => {
                cyc += 5;
                p.r[19] = p.r[2];
                p.r[2] = p.r[19] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2] << 5;
                cur_pc = if b_taken { 0x8010A670 } else { 0x8010A668 };
            }
            0x8010A668 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x8010A77C;
            }
            0x8010A670 => {
                cyc += 37;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w32(p.r[1].wrapping_add(0x00004790), p.r[17]);
                p.r[2] = p.r32(p.r[18]);
                p.r[4] = 0x80180000;
                p.r[4] = 0x80184778;
                p.r[3] = p.r[5].wrapping_add(p.r[4]);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x00000032;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00004774), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[18]);
                p.r[4] = 0x80184784;
                p.r[16] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000002F;
                cur_pc = if b_taken { 0x8010A710 } else { 0x8010A704 };
            }
            0x8010A704 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x8010A754;
            }
            0x8010A710 => {
                cyc += 2;
                p.r[31] = 0x8010A718;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8010A718 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8010A730 } else { 0x8010A720 };
            }
            0x8010A720 => {
                cyc += 2;
                p.r[31] = 0x8010A728;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x8010A728 => {
                cyc += 2;
                cur_pc = 0x8010A738;
            }
            0x8010A730 => {
                cyc += 2;
                p.r[31] = 0x8010A738;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8010A738 => {
                cyc += 2;
                p.r[31] = 0x8010A740;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8010A740 => {
                cyc += 2;
                p.r[31] = 0x8010A748;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x8010A748 => {
                cyc += 3;
                p.r[4] = 0x0000002F;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x8010A754;
            }
            0x8010A754 => {
                cyc += 2;
                p.r[31] = 0x8010A75C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8010A75C => {
                cyc += 8;
                p.r[2] = p.r[19] << 16;
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00004776), 0u32 as u16);
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x8010A77C;
            }
            0x8010A77C => {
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
            0x8010A7A0 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF80);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[22]);
                p.r[22] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.r[19] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                cur_pc = 0x8010A7D8;
            }
            0x8010A7D8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004774)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000020;
                if b_taken { p.cycles = cyc; p.pc = 0x8010AD94; return; }
                cur_pc = 0x8010A7F0;
            }
            0x8010A7F0 => {
                cyc += 17;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00004774)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00004774), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004774)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8010A838 } else { 0x8010A834 };
            }
            0x8010A834 => {
                cyc += 1;
                p.r[22] = p.r[22].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x8010A838;
            }
            0x8010A838 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004790));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010A854;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x8010A854 => {
                cyc += 32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004790));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[2] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000AC));
                p.r[2] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000B0));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00004776)) as u32;
                p.r[30] = 0x00000000;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[21] = p.r[2];
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00004776), p.r[2] as u16);
                p.r[2] = p.r[21] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[4]);
                cur_pc = if b_taken { 0x8010A8D8 } else { 0x8010A8D4 };
            }
            0x8010A8D4 => {
                cyc += 1;
                p.r[21] = 0x0000000F;
                cur_pc = 0x8010A8D8;
            }
            0x8010A8D8 => {
                cyc += 3;
                p.r[2] = p.r[21] & 0xFF;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x8010AD94 } else { 0x8010A8E4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a8e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010A8E4 => {
                cyc += 1;
                p.r[23] = p.r[19];
                cur_pc = 0x8010A8E8;
            }
            0x8010A8E8 => {
                cyc += 15;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[4] = p.r[4].wrapping_add(p.r[6]);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[4]);
                cur_pc = if b_taken { 0x8010A940 } else { 0x8010A924 };
            }
            0x8010A924 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000008));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x8010A940 } else { 0x8010A93C };
            }
            0x8010A93C => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                cur_pc = 0x8010A940;
            }
            0x8010A940 => {
                cyc += 2;
                p.r[31] = 0x8010A948;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80111FB0; return;
            }
            0x8010A948 => {
                cyc += 2;
                p.r[31] = 0x8010A950;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010A950 => {
                cyc += 14;
                p.r[3] = 0x51EB0000;
                p.r[3] = 0x51EB851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 4) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 1;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[20] & 0x2;
                cur_pc = if b_taken { 0x8010A998 } else { 0x8010A988 };
            }
            0x8010A988 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x8010A994;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112094; return;
            }
            0x8010A994 => {
                cyc += 1;
                p.r[2] = p.r[20] & 0x2;
                cur_pc = 0x8010A998;
            }
            0x8010A998 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[30] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8010AB34; return; }
                cur_pc = 0x8010A9A0;
            }
            0x8010A9A0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[17] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8010AB38; return; }
                cur_pc = 0x8010A9A8;
            }
            0x8010A9A8 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[23]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004790));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = 0x00000014;
                p.r[31] = 0x8010A9CC;
                p.r[7] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D6FD8; return;
            }
            0x8010A9CC => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[2] = p.r[29].wrapping_add(0x00000028);
                if b_taken { p.cycles = cyc; p.pc = 0x8010AB34; return; }
                cur_pc = 0x8010A9D8;
            }
            0x8010A9D8 => {
                cyc += 12;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[23]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004790));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000118));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[30] = 0x00000001;
                p.r[31] = 0x8010AA08;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x800DC65C; return;
            }
            0x8010AA08 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[31] = 0x8010AA18;
                p.r[6] = p.r[29].wrapping_add(0x0000003C);
                p.cycles = cyc; p.pc = 0x8011D2C8; return;
            }
            0x8010AA18 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x8010AB38; return; }
                cur_pc = 0x8010AA24;
            }
            0x8010AA24 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010AA58 } else { 0x8010AA34 };
            }
            0x8010AA34 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[31] = 0x8010AA40;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010AA40 => {
                cyc += 6;
                p.r[16] = p.r[2].wrapping_add(0x000006DC);
                p.r[6] = p.r[2].wrapping_add(0x0000014C);
                p.r[3] = p.r[2].wrapping_add(0x0000009C);
                p.r[17] = p.r[2].wrapping_add(0x000007C8);
                p.r[4] = p.r[2].wrapping_add(0x000000D0);
                cur_pc = 0x8010AA78;
            }
            0x8010AA58 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[31] = 0x8010AA64;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010AA64 => {
                cyc += 5;
                p.r[16] = p.r[2].wrapping_add(0x0000071C);
                p.r[6] = p.r[2].wrapping_add(0x000004FC);
                p.r[3] = p.r[2].wrapping_add(0x0000006C);
                p.r[17] = p.r[2].wrapping_add(0x00000808);
                p.r[4] = p.r[2].wrapping_add(0x00000044);
                cur_pc = 0x8010AA78;
            }
            0x8010AA78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010AB34; return; }
                cur_pc = 0x8010AA88;
            }
            0x8010AA88 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010AB34; return; }
                cur_pc = 0x8010AA98;
            }
            0x8010AA98 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010AB34 } else { 0x8010AAA8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010aaa8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010AAA8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x00000023)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010AB34 } else { 0x8010AAB8 };
            }
            0x8010AAB8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010AAF4 } else { 0x8010AAC8 };
            }
            0x8010AAC8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010AB34 } else { 0x8010AAD8 };
            }
            0x8010AAD8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010AB34 } else { 0x8010AAF4 };
            }
            0x8010AAF4 => {
                cyc += 8;
                p.r[16] = p.r[16].wrapping_add(0x00000020);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[3].wrapping_add(0x0000001A), p.r[2] as u8);
                p.w16(p.r[6].wrapping_add(0x00000022), 0u32 as u16);
                p.r[31] = 0x8010AB14;
                p.cycles = cyc; p.pc = 0x80111D84; return;
            }
            0x8010AB14 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.w32(p.r[17].wrapping_add(0x00000044), p.r[2]);
                p.r[31] = 0x8010AB28;
                p.cycles = cyc; p.pc = 0x80112100; return;
            }
            0x8010AB28 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8010AB34;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x8010AB34 => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x8010AB38;
            }
            0x8010AB38 => {
                cyc += 2;
                p.r[31] = 0x8010AB40;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AB40 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[18] = p.r[3];
                cur_pc = if b_taken { 0x8010AB5C } else { 0x8010AB58 };
            }
            0x8010AB58 => {
                cyc += 1;
                p.r[18] = 0u32.wrapping_sub(p.r[18]);
                cur_pc = 0x8010AB5C;
            }
            0x8010AB5C => {
                cyc += 2;
                p.r[31] = 0x8010AB64;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AB64 => {
                cyc += 6;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x8010AB80 } else { 0x8010AB7C };
            }
            0x8010AB7C => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x8010AB80;
            }
            0x8010AB80 => {
                cyc += 2;
                p.r[31] = 0x8010AB88;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AB88 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010ABA4 } else { 0x8010ABA0 };
            }
            0x8010ABA0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010ABA4;
            }
            0x8010ABA4 => {
                cyc += 3;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8010ABE8 } else { 0x8010ABB0 };
            }
            0x8010ABB0 => {
                cyc += 2;
                p.r[31] = 0x8010ABB8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010ABB8 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010ABD4 } else { 0x8010ABD0 };
            }
            0x8010ABD0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010ABD4;
            }
            0x8010ABD4 => {
                cyc += 3;
                p.r[3] = if (p.r[18] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010ACC0; return; }
                cur_pc = 0x8010ABE0;
            }
            0x8010ABE0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010AC18; return;
            }
            0x8010ABE8 => {
                cyc += 2;
                p.r[31] = 0x8010ABF0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010abf0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010ABF0 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010AC0C } else { 0x8010AC08 };
            }
            0x8010AC08 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010AC0C;
            }
            0x8010AC0C => {
                cyc += 3;
                p.r[3] = if (p.r[18] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x8010ACC0 } else { 0x8010AC18 };
            }
            0x8010AC18 => {
                cyc += 2;
                p.r[31] = 0x8010AC20;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AC20 => {
                cyc += 6;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x8010AC3C } else { 0x8010AC38 };
            }
            0x8010AC38 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x8010AC3C;
            }
            0x8010AC3C => {
                cyc += 2;
                p.r[31] = 0x8010AC44;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AC44 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010AC60 } else { 0x8010AC5C };
            }
            0x8010AC5C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010AC60;
            }
            0x8010AC60 => {
                cyc += 3;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8010AC84 } else { 0x8010AC6C };
            }
            0x8010AC6C => {
                cyc += 2;
                p.r[31] = 0x8010AC74;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AC74 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8010AC9C;
            }
            0x8010AC84 => {
                cyc += 2;
                p.r[31] = 0x8010AC8C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AC8C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8010AC9C;
            }
            0x8010AC9C => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010ACA8 } else { 0x8010ACA4 };
            }
            0x8010ACA4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010ACA8;
            }
            0x8010ACA8 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8010ACF4 } else { 0x8010ACB8 };
            }
            0x8010ACB8 => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8010AD78; return;
            }
            0x8010ACC0 => {
                cyc += 2;
                p.r[31] = 0x8010ACC8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010ACC8 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010ACE4 } else { 0x8010ACE0 };
            }
            0x8010ACE0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010ACE4;
            }
            0x8010ACE4 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010AD74; return; }
                cur_pc = 0x8010ACF4;
            }
            0x8010ACF4 => {
                cyc += 2;
                p.r[31] = 0x8010ACFC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010ACFC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[2]);
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010AD74 } else { 0x8010AD0C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ad0c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010AD0C => {
                cyc += 2;
                p.r[31] = 0x8010AD14;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AD14 => {
                cyc += 4;
                p.r[3] = 0x00000001;
                p.w32(p.r[2], p.r[3]);
                p.r[31] = 0x8010AD24;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AD24 => {
                cyc += 3;
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010AD30;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80111E54; return;
            }
            0x8010AD30 => {
                cyc += 2;
                p.r[31] = 0x8010AD38;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D667C; return;
            }
            0x8010AD38 => {
                cyc += 3;
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010AD44;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x8010AD44 => {
                cyc += 2;
                p.r[31] = 0x8010AD4C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8010AD4C => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0x000013EC;
                cur_pc = if b_taken { 0x8010AD64 } else { 0x8010AD58 };
            }
            0x8010AD58 => {
                cyc += 3;
                p.r[5] = p.r[17];
                p.r[6] = 0x00000000;
                cur_pc = 0x8010AD6C;
            }
            0x8010AD64 => {
                cyc += 2;
                p.r[5] = p.r[17];
                p.r[6] = 0x00000002;
                cur_pc = 0x8010AD6C;
            }
            0x8010AD6C => {
                cyc += 2;
                p.r[31] = 0x8010AD74;
                p.cycles = cyc; p.pc = 0x8014868C; return;
            }
            0x8010AD74 => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8010AD78;
            }
            0x8010AD78 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8010AB38; return; }
                cur_pc = 0x8010AD84;
            }
            0x8010AD84 => {
                cyc += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010A8E8; return; }
                cur_pc = 0x8010AD94;
            }
            0x8010AD94 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r[19].wrapping_add(0x00000020);
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[8]);
                if b_taken { p.cycles = cyc; p.pc = 0x8010A7D8; return; }
                cur_pc = 0x8010ADAC;
            }
            0x8010ADAC => {
                cyc += 2;
                let b_taken = p.r[22] != 0u32;
                cur_pc = if b_taken { 0x8010ADD0 } else { 0x8010ADB4 };
            }
            0x8010ADB4 => {
                cyc += 2;
                p.r[31] = 0x8010ADBC;
                p.r[4] = 0x0000002F;
                p.cycles = cyc; p.pc = 0x800D3638; return;
            }
            0x8010ADBC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010ADD0 } else { 0x8010ADC8 };
            }
            0x8010ADC8 => {
                cyc += 2;
                p.r[31] = 0x8010ADD0;
                p.r[4] = 0x0000002F;
                p.cycles = cyc; p.pc = 0x800D3464; return;
            }
            0x8010ADD0 => {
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
            0x8010AE04 => {
                cyc += 1;
                p.r[2] = 0x00000310;
                cur_pc = 0x8010AE08;
            }
            0x8010AE08 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00003F7E), 0u32 as u16);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF0);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x8010AE08 } else { 0x8010AE20 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010AE20 => {
                cyc += 4;
                p.w32(p.r[28].wrapping_add(0x00000118), 0u32);
                p.r[5] = 0x00000002;
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018429C;
                cur_pc = 0x8010AE30;
            }
            0x8010AE30 => {
                cyc += 5;
                p.w32(p.r[3], p.r[5]);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8010AE30 } else { 0x8010AE44 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010AE44 => {
                cyc += 5;
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.w32_ram(0x610AA, p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ae58(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010AE58 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 51 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[6] << 4;
                cur_pc = if b_taken { 0x8010AEC8 } else { 0x8010AE64 };
            }
            0x8010AE64 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00003F7E)) as i16 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8010AEC8 } else { 0x8010AE7C };
            }
            0x8010AE7C => {
                cyc += 19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00003F7E), p.r[2] as u16);
                p.r[2] = p.r32(p.r[4]);
                p.r[3] = 0x80180000;
                p.r[3] = 0x80183F80;
                p.r[3] = p.r[6].wrapping_add(p.r[3]);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000118));
                p.r[4] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000118), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.w16(p.r[1].wrapping_add(0x00003F7C), p.r[5] as u16);
                cur_pc = 0x8010AEC8;
            }
            0x8010AEC8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010AED0 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000016C));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000114));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x8010AF00 } else { 0x8010AEF0 };
            }
            0x8010AEF0 => {
                cyc += 4;
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x0000016C), p.r[2]);
                cur_pc = 0x8010AFB0;
            }
            0x8010AF00 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000118));
                p.w32(p.r[28].wrapping_add(0x0000016C), 0u32);
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x8010AFB0 } else { 0x8010AF10 };
            }
            0x8010AF10 => {
                cyc += 2;
                p.r[31] = 0x8010AF18;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010AF18 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000118));
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x8010AF30 } else { 0x8010AF2C };
            }
            0x8010AF2C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010AF2C); return;
            }
            0x8010AF30 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8010AF48 } else { 0x8010AF3C };
            }
            0x8010AF3C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8010AF48 } else { 0x8010AF44 };
            }
            0x8010AF44 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010AF44); return;
            }
            0x8010AF48 => {
                cyc += 11;
                p.r[17] = p.hi;
                                p.r[16] = p.r[17] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00003F7C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFE5F);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010AF88 } else { 0x8010AF74 };
            }
            0x8010AF74 => {
                cyc += 2;
                p.r[31] = 0x8010AF7C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010AF7C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010AFB0 } else { 0x8010AF88 };
            }
            0x8010AF88 => {
                cyc += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = (p.r16(p.r[1].wrapping_add(0x00003F7C)) as i16 as i32) as u32;
                p.r[5] = p.r[17];
                p.r[2] = 0x00000001;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00003F7E), p.r[2] as u16);
                p.r[31] = 0x8010AFB0;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012493C; return;
            }
            0x8010AFB0 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010AFC8 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.r[22] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.r[2] = if (p.r[19] as i32) < 441 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                cur_pc = if b_taken { 0x8010B010 } else { 0x8010B008 };
            }
            0x8010B008 => {
                cyc += 2;
                p.r[21] = 0x00000001;
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFD8);
                cur_pc = 0x8010B010;
            }
            0x8010B010 => {
                cyc += 3;
                p.r[2] = p.r[18] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[16].wrapping_add(0x000007C8);
                cur_pc = if b_taken { 0x8010B028 } else { 0x8010B01C };
            }
            0x8010B01C => {
                cyc += 3;
                p.r[20] = p.r[16].wrapping_add(0x000006DC);
                p.r[5] = p.r[16].wrapping_add(0x0000014C);
                cur_pc = 0x8010B034;
            }
            0x8010B028 => {
                cyc += 3;
                p.r[17] = p.r[16].wrapping_add(0x00000808);
                p.r[20] = p.r[16].wrapping_add(0x0000071C);
                p.r[5] = p.r[16].wrapping_add(0x000004FC);
                cur_pc = 0x8010B034;
            }
            0x8010B034 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) > 0;
                p.r[4] = p.r[19].wrapping_add(0xFFFFFE6F);
                p.cycles = cyc; p.pc = if b_taken { 0x8010B080 } else { 0x8010B058 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b058(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010B058 => {
                cyc += 3;
                p.r[2] = 0x000001AE;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = p.r[19].wrapping_add(0xFFFFFE5F);
                cur_pc = if b_taken { 0x8010B080 } else { 0x8010B064 };
            }
            0x8010B064 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if p.r[4] < 0x0000001E { 1 } else { 0 };
                cur_pc = if b_taken { 0x8010B084 } else { 0x8010B070 };
            }
            0x8010B070 => {
                cyc += 3;
                p.r[2] = p.r[18] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000024;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B558; return; }
                cur_pc = 0x8010B07C;
            }
            0x8010B07C => {
                cyc += 1;
                p.r[4] = p.r[19].wrapping_add(0xFFFFFE6F);
                cur_pc = 0x8010B080;
            }
            0x8010B080 => {
                cyc += 1;
                p.r[2] = if p.r[4] < 0x0000001E { 1 } else { 0 };
                cur_pc = 0x8010B084;
            }
            0x8010B084 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B45C; return; }
                cur_pc = 0x8010B08C;
            }
            0x8010B08C => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF154));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010B0A4 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x610A8];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B0C0 } else { 0x8010B0BC };
            }
            0x8010B0BC => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8010B0C0;
            }
            0x8010B0C0 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0x00000008;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B0F4 } else { 0x8010B0E8 };
            }
            0x8010B0E8 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B0F4;
            }
            0x8010B0F4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000D;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B468; return; }
                cur_pc = 0x8010B0FC;
            }
            0x8010B0FC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010B454; return;
            }
            0x8010B104 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x610A9];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B120 } else { 0x8010B11C };
            }
            0x8010B11C => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8010B120;
            }
            0x8010B120 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0x00000008;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B154 } else { 0x8010B148 };
            }
            0x8010B148 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B154;
            }
            0x8010B154 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000E;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B468; return; }
                cur_pc = 0x8010B15C;
            }
            0x8010B15C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010B454; return;
            }
            0x8010B164 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x610AB];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B180 } else { 0x8010B17C };
            }
            0x8010B17C => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8010B180;
            }
            0x8010B180 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0x00000008;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B1B4 } else { 0x8010B1A8 };
            }
            0x8010B1A8 => {
                cyc += 3;
                p.r[2] = 0x00000004;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B1B4;
            }
            0x8010B1B4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x0000000F;
                p.cycles = cyc; p.pc = if b_taken { 0x8010B468 } else { 0x8010B1BC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b1bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010B1BC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010B454; return;
            }
            0x8010B1C4 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x610AA];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B1E0 } else { 0x8010B1DC };
            }
            0x8010B1DC => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8010B1E0;
            }
            0x8010B1E0 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0x00000008;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B214 } else { 0x8010B208 };
            }
            0x8010B208 => {
                cyc += 3;
                p.r[2] = 0x00000003;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B214;
            }
            0x8010B214 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000010;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B468; return; }
                cur_pc = 0x8010B21C;
            }
            0x8010B21C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010B454; return;
            }
            0x8010B224 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x610AC];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B240 } else { 0x8010B23C };
            }
            0x8010B23C => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8010B240;
            }
            0x8010B240 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000018)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0x00000008;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B274 } else { 0x8010B268 };
            }
            0x8010B268 => {
                cyc += 3;
                p.r[2] = 0x00000005;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B274;
            }
            0x8010B274 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000011;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B468; return; }
                cur_pc = 0x8010B27C;
            }
            0x8010B27C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010B454; return;
            }
            0x8010B284 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x610AD];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B2A0 } else { 0x8010B29C };
            }
            0x8010B29C => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8010B2A0;
            }
            0x8010B2A0 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0x00000008;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B2D4 } else { 0x8010B2C8 };
            }
            0x8010B2C8 => {
                cyc += 3;
                p.r[2] = 0x00000006;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B2D4;
            }
            0x8010B2D4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000012;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B468; return; }
                cur_pc = 0x8010B2DC;
            }
            0x8010B2DC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010B454; return;
            }
            0x8010B2E4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[18] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B460; return; }
                cur_pc = 0x8010B2F4;
            }
            0x8010B2F4 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000003A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[5].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000013;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B468; return; }
                cur_pc = 0x8010B314;
            }
            0x8010B314 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010B454; return;
            }
            0x8010B31C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A4));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[18] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B460; return; }
                cur_pc = 0x8010B32C;
            }
            0x8010B32C => {
                cyc += 21;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000003A)) as u32;
                p.r[4] = 0x55550000;
                p.r[4] = 0x55555556;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000A4));
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[5].wrapping_add(0x000000A4), p.r[3]);
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000003A)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010B38C } else { 0x8010B380 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b380(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010B380 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x000000A4));
                cur_pc = 0x8010B39C;
            }
            0x8010B38C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[5].wrapping_add(0x0000003A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x8010B39C;
            }
            0x8010B39C => {
                cyc += 4;
                p.w32(p.r[5].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000013;
                cur_pc = if b_taken { 0x8010B468 } else { 0x8010B3AC };
            }
            0x8010B3AC => {
                cyc += 2;
                cur_pc = 0x8010B454;
            }
            0x8010B3B4 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x610AE];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B3D0 } else { 0x8010B3CC };
            }
            0x8010B3CC => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8010B3D0;
            }
            0x8010B3D0 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000001C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[17].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000D)) as u32;
                p.r[3] = 0x00000008;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B404 } else { 0x8010B3F8 };
            }
            0x8010B3F8 => {
                cyc += 3;
                p.r[2] = 0x00000007;
                p.w8(p.r[17].wrapping_add(0x0000000D), p.r[2] as u8);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B404;
            }
            0x8010B404 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000014;
                cur_pc = if b_taken { 0x8010B468 } else { 0x8010B40C };
            }
            0x8010B40C => {
                cyc += 2;
                cur_pc = 0x8010B454;
            }
            0x8010B414 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000064);
                p.w16(p.r[17].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B44C } else { 0x8010B440 };
            }
            0x8010B440 => {
                cyc += 3;
                p.r[2] = 0x000003E7;
                p.w16(p.r[17].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B44C;
            }
            0x8010B44C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000015;
                cur_pc = if b_taken { 0x8010B468 } else { 0x8010B454 };
            }
            0x8010B454 => {
                cyc += 2;
                p.r[31] = 0x8010B45C;
                p.r[5] = 0x0000000A;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x8010B45C => {
                cyc += 1;
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x8010B460;
            }
            0x8010B460 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010B478 } else { 0x8010B468 };
            }
            0x8010B468 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B4C4; return; }
                cur_pc = 0x8010B478;
            }
            0x8010B478 => {
                cyc += 2;
                p.r[31] = 0x8010B480;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8010B480 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[20].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x8010B498 } else { 0x8010B488 };
            }
            0x8010B488 => {
                cyc += 2;
                p.r[31] = 0x8010B490;
                p.r[4] = p.r[20].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x8010B490 => {
                cyc += 2;
                cur_pc = 0x8010B4A0;
            }
            0x8010B498 => {
                cyc += 2;
                p.r[31] = 0x8010B4A0;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x8010B4A0 => {
                cyc += 2;
                p.r[31] = 0x8010B4A8;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x8010B4A8 => {
                cyc += 2;
                p.r[31] = 0x8010B4B0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b4b0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010B4B0 => {
                cyc += 5;
                p.r[4] = 0x00000018;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x8010B4C4;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x8010B4C4 => {
                cyc += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8010B4E8 } else { 0x8010B4CC };
            }
            0x8010B4CC => {
                cyc += 3;
                p.r[5] = p.r[22];
                p.r[31] = 0x8010B4D8;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8012493C; return;
            }
            0x8010B4D8 => {
                cyc += 4;
                p.r[2] = p.r[22] << 4;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00003F7E), 0u32 as u16);
                cur_pc = 0x8010B4E8;
            }
            0x8010B4E8 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x00000022), 0u32 as u16);
                p.r[5] = 0x00000001;
                p.r[4] = p.r[17].wrapping_add(0x00000002);
                cur_pc = 0x8010B4F4;
            }
            0x8010B4F4 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[17].wrapping_add(0x00000022), p.r[2] as u16);
                p.r[2] = if (p.r[5] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010B4F4 } else { 0x8010B518 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010B518 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x000001AE;
                cur_pc = if b_taken { 0x8010B568 } else { 0x8010B53C };
            }
            0x8010B53C => {
                cyc += 2;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = p.r[19].wrapping_add(0xFFFFFE5F);
                cur_pc = if b_taken { 0x8010B568 } else { 0x8010B544 };
            }
            0x8010B544 => {
                cyc += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x8010B568 } else { 0x8010B550 };
            }
            0x8010B550 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000024;
                cur_pc = if b_taken { 0x8010B568 } else { 0x8010B558 };
            }
            0x8010B558 => {
                cyc += 2;
                p.r[31] = 0x8010B560;
                p.r[5] = 0x00000003;
                p.cycles = cyc; p.pc = 0x800FBBC4; return;
            }
            0x8010B560 => {
                cyc += 2;
                p.r[31] = 0x8010B568;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800D392C; return;
            }
            0x8010B568 => {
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
            0x8010B594 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0x0000000F;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010B59C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = 0x0000000F;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010B5A4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010B5AC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010B5B4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010B5BC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010B5C4 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.r[22] = 0x0000004B;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = p.r[16];
                p.r[6] = p.r[6] << 16;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                let b_taken = p.r[6] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                cur_pc = if b_taken { 0x8010B608 } else { 0x8010B604 };
            }
            0x8010B604 => {
                cyc += 1;
                p.r[22] = 0x00000064;
                cur_pc = 0x8010B608;
            }
            0x8010B608 => {
                cyc += 2;
                p.r[31] = 0x8010B610;
                p.r[19] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x8010B610 => {
                cyc += 3;
                p.r[20] = p.r[2];
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = p.r[16] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B824; return; }
                cur_pc = 0x8010B61C;
            }
            0x8010B61C => {
                cyc += 1;
                p.r[21] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8010B620; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b620(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010B620 => {
                cyc += 2;
                p.r[31] = 0x8010B628;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x8010B628 => {
                cyc += 11;
                p.r[16] = p.r[2];
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000006FC));
                p.r[2] = p.r32(p.r[18]);
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B658 } else { 0x8010B654 };
            }
            0x8010B654 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010B658;
            }
            0x8010B658 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B668 } else { 0x8010B664 };
            }
            0x8010B664 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B668;
            }
            0x8010B668 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B678 } else { 0x8010B674 };
            }
            0x8010B674 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010B678;
            }
            0x8010B678 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B6B4 } else { 0x8010B684 };
            }
            0x8010B684 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B6A0 } else { 0x8010B69C };
            }
            0x8010B69C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B6A0;
            }
            0x8010B6A0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B738 } else { 0x8010B6AC };
            }
            0x8010B6AC => {
                cyc += 2;
                cur_pc = 0x8010B6DC;
            }
            0x8010B6B4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B6D0 } else { 0x8010B6CC };
            }
            0x8010B6CC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B6D0;
            }
            0x8010B6D0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B738 } else { 0x8010B6DC };
            }
            0x8010B6DC => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B6FC } else { 0x8010B6F8 };
            }
            0x8010B6F8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B6FC;
            }
            0x8010B6FC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B70C } else { 0x8010B708 };
            }
            0x8010B708 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010B70C;
            }
            0x8010B70C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B728 } else { 0x8010B718 };
            }
            0x8010B718 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010B748;
            }
            0x8010B728 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010B748;
            }
            0x8010B738 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                p.r[3] = p.r32(p.r[18]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010B748;
            }
            0x8010B748 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x8010B754 } else { 0x8010B750 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b750(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010B750 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B754;
            }
            0x8010B754 => {
                cyc += 4;
                p.r[17] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B814 } else { 0x8010B764 };
            }
            0x8010B764 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000151)) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8010B814 } else { 0x8010B77C };
            }
            0x8010B77C => {
                cyc += 4;
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000005;
                p.r[31] = 0x8010B78C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8010B78C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000A6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8010B7B8 } else { 0x8010B79C };
            }
            0x8010B79C => {
                cyc += 2;
                p.r[31] = 0x8010B7A4;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8011D280; return;
            }
            0x8010B7A4 => {
                cyc += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[2];
                p.r[2] = ((p.r[17] as i32) >> 2) as u32;
                p.r[5] = 0x00000032;
                cur_pc = 0x8010B7D0;
            }
            0x8010B7B8 => {
                cyc += 2;
                p.r[31] = 0x8010B7C0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8011D280; return;
            }
            0x8010B7C0 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[2];
                p.r[2] = ((p.r[17] as i32) >> 2) as u32;
                p.r[5] = 0x00000019;
                cur_pc = 0x8010B7D0;
            }
            0x8010B7D0 => {
                cyc += 5;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[6] = 0x80160000;
                p.r[6] = 0x8016292C;
                p.r[31] = 0x8010B7E4;
                p.r[7] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x8010B7E4 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.r[31] = 0x8010B814;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x8010B814 => {
                cyc += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B620; return; }
                cur_pc = 0x8010B824;
            }
            0x8010B824 => {
                cyc += 2;
                p.r[31] = 0x8010B82C;
                p.r[19] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x8010B82C => {
                cyc += 3;
                p.r[20] = p.r[2];
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = p.r[23] << 16;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BA40; return; }
                cur_pc = 0x8010B838;
            }
            0x8010B838 => {
                cyc += 1;
                p.r[21] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x8010B83C;
            }
            0x8010B83C => {
                cyc += 2;
                p.r[31] = 0x8010B844;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x8010B844 => {
                cyc += 11;
                p.r[16] = p.r[2];
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000073C));
                p.r[2] = p.r32(p.r[18]);
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000008));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B874 } else { 0x8010B870 };
            }
            0x8010B870 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010B874;
            }
            0x8010B874 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B884 } else { 0x8010B880 };
            }
            0x8010B880 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B884;
            }
            0x8010B884 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B894 } else { 0x8010B890 };
            }
            0x8010B890 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010B894;
            }
            0x8010B894 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B8D0; return; }
                cur_pc = 0x8010B8A0;
            }
            0x8010B8A0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x8010B8BC } else { 0x8010B8B8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b8b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010B8B8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B8BC;
            }
            0x8010B8BC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B954 } else { 0x8010B8C8 };
            }
            0x8010B8C8 => {
                cyc += 2;
                cur_pc = 0x8010B8F8;
            }
            0x8010B8D0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B8EC } else { 0x8010B8E8 };
            }
            0x8010B8E8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B8EC;
            }
            0x8010B8EC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B954 } else { 0x8010B8F8 };
            }
            0x8010B8F8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B918 } else { 0x8010B914 };
            }
            0x8010B914 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B918;
            }
            0x8010B918 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B928 } else { 0x8010B924 };
            }
            0x8010B924 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010B928;
            }
            0x8010B928 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010B944 } else { 0x8010B934 };
            }
            0x8010B934 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010B964;
            }
            0x8010B944 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010B964;
            }
            0x8010B954 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[18]);
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010B964;
            }
            0x8010B964 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010B970 } else { 0x8010B96C };
            }
            0x8010B96C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010B970;
            }
            0x8010B970 => {
                cyc += 4;
                p.r[17] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BA30; return; }
                cur_pc = 0x8010B980;
            }
            0x8010B980 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000501)) as u32;
                p.r[3] = 0x00000004;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x8010BA30; return; }
                cur_pc = 0x8010B998;
            }
            0x8010B998 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000005;
                p.r[31] = 0x8010B9A8;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x8010B9A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000076)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8010B9D4 } else { 0x8010B9B8 };
            }
            0x8010B9B8 => {
                cyc += 2;
                p.r[31] = 0x8010B9C0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011D280; return;
            }
            0x8010B9C0 => {
                cyc += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[2];
                p.r[2] = ((p.r[17] as i32) >> 2) as u32;
                p.r[5] = 0x00000032;
                p.cycles = cyc; p.pc = 0x8010B9EC; return;
            }
            0x8010B9D4 => {
                cyc += 2;
                p.r[31] = 0x8010B9DC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011D280; return;
            }
            0x8010B9DC => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.r[4] = p.r[2];
                p.r[2] = ((p.r[17] as i32) >> 2) as u32;
                p.r[5] = 0x00000019;
                p.cycles = cyc; p.pc = 0x8010B9EC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010b9ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010B9EC => {
                cyc += 5;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[6] = 0x80160000;
                p.r[6] = 0x8016292C;
                p.r[31] = 0x8010BA00;
                p.r[7] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x8010BA00 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000073C));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000740));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.r[31] = 0x8010BA30;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x8010BA30 => {
                cyc += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010B83C; return; }
                cur_pc = 0x8010BA40;
            }
            0x8010BA40 => {
                cyc += 2;
                p.r[31] = 0x8010BA48;
                p.cycles = cyc; p.pc = 0x801250CC; return;
            }
            0x8010BA48 => {
                cyc += 2;
                p.r[17] = p.r[2];
                p.r[16] = p.r[17];
                cur_pc = 0x8010BA50;
            }
            0x8010BA50 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BBE0; return; }
                cur_pc = 0x8010BA64;
            }
            0x8010BA64 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BA90 } else { 0x8010BA8C };
            }
            0x8010BA8C => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010BA90;
            }
            0x8010BA90 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BAA0 } else { 0x8010BA9C };
            }
            0x8010BA9C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BAA0;
            }
            0x8010BAA0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BAB0 } else { 0x8010BAAC };
            }
            0x8010BAAC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010BAB0;
            }
            0x8010BAB0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010BAEC } else { 0x8010BABC };
            }
            0x8010BABC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BAD8 } else { 0x8010BAD4 };
            }
            0x8010BAD4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BAD8;
            }
            0x8010BAD8 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BB94; return; }
                cur_pc = 0x8010BAE4;
            }
            0x8010BAE4 => {
                cyc += 2;
                cur_pc = 0x8010BB14;
            }
            0x8010BAEC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BB08 } else { 0x8010BB04 };
            }
            0x8010BB04 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BB08;
            }
            0x8010BB08 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BB94; return; }
                cur_pc = 0x8010BB14;
            }
            0x8010BB14 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BB34 } else { 0x8010BB30 };
            }
            0x8010BB30 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BB34;
            }
            0x8010BB34 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BB44; return; }
                cur_pc = 0x8010BB40;
            }
            0x8010BB40 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x8010BB44; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bb44(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010BB44 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010BB60 } else { 0x8010BB50 };
            }
            0x8010BB50 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010BB70;
            }
            0x8010BB60 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010BB70;
            }
            0x8010BB70 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BB7C } else { 0x8010BB78 };
            }
            0x8010BB78 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BB7C;
            }
            0x8010BB7C => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8010BBC0 } else { 0x8010BB8C };
            }
            0x8010BB8C => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = 0x8010BBE4;
            }
            0x8010BB94 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BBB0 } else { 0x8010BBAC };
            }
            0x8010BBAC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BBB0;
            }
            0x8010BBB0 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010BBE0 } else { 0x8010BBC0 };
            }
            0x8010BBC0 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000019;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8010BBE0;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            0x8010BBE0 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = 0x8010BBE4;
            }
            0x8010BBE4 => {
                cyc += 4;
                p.r[2] = p.r[17].wrapping_add(0x000003E8);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BA50; return; }
                cur_pc = 0x8010BBF4;
            }
            0x8010BBF4 => {
                cyc += 2;
                p.r[31] = 0x8010BBFC;
                p.r[19] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80126454; return;
            }
            0x8010BBFC => {
                cyc += 1;
                p.r[16] = p.r[2];
                cur_pc = 0x8010BC00;
            }
            0x8010BC00 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8010BDA8; return; }
                cur_pc = 0x8010BC18;
            }
            0x8010BC18 => {
                cyc += 19;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF0FC;
                p.r[2] = p.ram[0x33C3F];
                p.r[3] = p.ram[0x33C40];
                p.r[4] = p.ram[0x33C41];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[4]);
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[18]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BC68 } else { 0x8010BC64 };
            }
            0x8010BC64 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x8010BC68;
            }
            0x8010BC68 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BC78 } else { 0x8010BC74 };
            }
            0x8010BC74 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BC78;
            }
            0x8010BC78 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BC88 } else { 0x8010BC84 };
            }
            0x8010BC84 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010BC88;
            }
            0x8010BC88 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BCC4; return; }
                cur_pc = 0x8010BC94;
            }
            0x8010BC94 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x8010BCB0 } else { 0x8010BCAC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bcac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010BCAC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BCB0;
            }
            0x8010BCB0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010BD70 } else { 0x8010BCBC };
            }
            0x8010BCBC => {
                cyc += 2;
                cur_pc = 0x8010BCEC;
            }
            0x8010BCC4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BCE0 } else { 0x8010BCDC };
            }
            0x8010BCDC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BCE0;
            }
            0x8010BCE0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010BD70 } else { 0x8010BCEC };
            }
            0x8010BCEC => {
                cyc += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BD10 } else { 0x8010BD0C };
            }
            0x8010BD0C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BD10;
            }
            0x8010BD10 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BD20 } else { 0x8010BD1C };
            }
            0x8010BD1C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010BD20;
            }
            0x8010BD20 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010BD3C } else { 0x8010BD2C };
            }
            0x8010BD2C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010BD4C;
            }
            0x8010BD3C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x8010BD4C;
            }
            0x8010BD4C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BD58 } else { 0x8010BD54 };
            }
            0x8010BD54 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8010BD58;
            }
            0x8010BD58 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8010BDA0 } else { 0x8010BD68 };
            }
            0x8010BD68 => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                cur_pc = 0x8010BDAC;
            }
            0x8010BD70 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[18]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x8010BD90 } else { 0x8010BD8C };
            }
            0x8010BD8C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x8010BD90;
            }
            0x8010BD90 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8010BDA8 } else { 0x8010BDA0 };
            }
            0x8010BDA0 => {
                cyc += 2;
                p.r[31] = 0x8010BDA8;
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.cycles = cyc; p.pc = 0x80127228; return;
            }
            0x8010BDA8 => {
                cyc += 1;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                cur_pc = 0x8010BDAC;
            }
            0x8010BDAC => {
                cyc += 3;
                p.r[2] = if (p.r[19] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x8010BC00; return; }
                cur_pc = 0x8010BDB8;
            }
            0x8010BDB8 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bde8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010BDE8 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[7];
                let b_taken = p.r[16] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                cur_pc = if b_taken { 0x8010BEB0 } else { 0x8010BE14 };
            }
            0x8010BE14 => {
                cyc += 2;
                p.r[31] = 0x8010BE1C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BE1C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010BE68 } else { 0x8010BE28 };
            }
            0x8010BE28 => {
                cyc += 2;
                p.r[31] = 0x8010BE30;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BE30 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x8010BE40 } else { 0x8010BE3C };
            }
            0x8010BE3C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BE3C); return;
            }
            0x8010BE40 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8010BE58 } else { 0x8010BE4C };
            }
            0x8010BE4C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8010BE58 } else { 0x8010BE54 };
            }
            0x8010BE54 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BE54); return;
            }
            0x8010BE58 => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x8010BEA8;
            }
            0x8010BE68 => {
                cyc += 2;
                p.r[31] = 0x8010BE70;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BE70 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x8010BE80 } else { 0x8010BE7C };
            }
            0x8010BE7C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BE7C); return;
            }
            0x8010BE80 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8010BE98 } else { 0x8010BE8C };
            }
            0x8010BE8C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8010BE98 } else { 0x8010BE94 };
            }
            0x8010BE94 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BE94); return;
            }
            0x8010BE98 => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18]);
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8010BEA8;
            }
            0x8010BEA8 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FCB, p.r[3]);
                cur_pc = 0x8010BEB0;
            }
            0x8010BEB0 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BF54; return; }
                cur_pc = 0x8010BEB8;
            }
            0x8010BEB8 => {
                cyc += 2;
                p.r[31] = 0x8010BEC0;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BEC0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BF0C; return; }
                cur_pc = 0x8010BECC;
            }
            0x8010BECC => {
                cyc += 2;
                p.r[31] = 0x8010BED4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BED4 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BEE4; return; }
                cur_pc = 0x8010BEE0;
            }
            0x8010BEE0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BEE0); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bee4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010BEE4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8010BEFC } else { 0x8010BEF0 };
            }
            0x8010BEF0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8010BEFC } else { 0x8010BEF8 };
            }
            0x8010BEF8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BEF8); return;
            }
            0x8010BEFC => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x8010BF4C;
            }
            0x8010BF0C => {
                cyc += 2;
                p.r[31] = 0x8010BF14;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BF14 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x8010BF24 } else { 0x8010BF20 };
            }
            0x8010BF20 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BF20); return;
            }
            0x8010BF24 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8010BF3C } else { 0x8010BF30 };
            }
            0x8010BF30 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8010BF3C } else { 0x8010BF38 };
            }
            0x8010BF38 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BF38); return;
            }
            0x8010BF3C => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8010BF4C;
            }
            0x8010BF4C => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FCC, p.r[3]);
                cur_pc = 0x8010BF54;
            }
            0x8010BF54 => {
                cyc += 2;
                let b_taken = p.r[19] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8010BFF8; return; }
                cur_pc = 0x8010BF5C;
            }
            0x8010BF5C => {
                cyc += 2;
                p.r[31] = 0x8010BF64;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BF64 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8010BFB0 } else { 0x8010BF70 };
            }
            0x8010BF70 => {
                cyc += 2;
                p.r[31] = 0x8010BF78;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BF78 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[19]);
                let b_taken = p.r[19] != 0u32;
                cur_pc = if b_taken { 0x8010BF88 } else { 0x8010BF84 };
            }
            0x8010BF84 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BF84); return;
            }
            0x8010BF88 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[19] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8010BFA0 } else { 0x8010BF94 };
            }
            0x8010BF94 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8010BFA0 } else { 0x8010BF9C };
            }
            0x8010BF9C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BF9C); return;
            }
            0x8010BFA0 => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x8010BFF0; return;
            }
            0x8010BFB0 => {
                cyc += 2;
                p.r[31] = 0x8010BFB8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8010BFB8 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[19]);
                let b_taken = p.r[19] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8010BFC8 } else { 0x8010BFC4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bfc4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010BFC4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BFC4); return;
            }
            0x8010BFC8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[19] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x8010BFE0 } else { 0x8010BFD4 };
            }
            0x8010BFD4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x8010BFE0 } else { 0x8010BFDC };
            }
            0x8010BFDC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x8010BFDC); return;
            }
            0x8010BFE0 => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8010BFF0;
            }
            0x8010BFF0 => {
                cyc += 2;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60FCD, p.r[3]);
                cur_pc = 0x8010BFF8;
            }
            0x8010BFF8 => {
                cyc += 10;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80183F2C;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

