// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D18F0 {
        if v_pc >= 0x800D1318 && v_pc <= 0x800D1424 { f_800d1318(p); return; }
        if v_pc >= 0x800D142C && v_pc <= 0x800D1504 { f_800d142c(p); return; }
        if v_pc >= 0x800D150C && v_pc <= 0x800D1630 { f_800d150c(p); return; }
        if v_pc >= 0x800D1638 && v_pc <= 0x800D174C { f_800d1638(p); return; }
        if v_pc >= 0x800D1760 && v_pc <= 0x800D18D8 { f_800d1760(p); return; }
    } else {
        if v_pc >= 0x800D18F0 && v_pc <= 0x800D1B44 { f_800d18f0(p); return; }
        if v_pc >= 0x800D1B74 && v_pc <= 0x800D1CCC { f_800d1b74(p); return; }
        if v_pc >= 0x800D1CF8 && v_pc <= 0x800D1E40 { f_800d1cf8(p); return; }
        if v_pc >= 0x800D1E48 && v_pc <= 0x800D1F10 { f_800d1e48(p); return; }
        if v_pc >= 0x800D1F1C && v_pc <= 0x800D1FE8 { f_800d1f1c(p); return; }
        if v_pc >= 0x800D1FF0 && v_pc <= 0x800D1FF8 { f_800d1ff0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800d1318(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D1318 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800D1330;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80150C50; return;
            }
            0x800D1330 => {
                cyc += 2;
                p.r[31] = 0x800D1338;
                p.cycles = cyc; p.pc = 0x800D1C30; return;
            }
            0x800D1338 => {
                cyc += 2;
                p.r[31] = 0x800D1340;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x800D1340 => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000010));
                p.r[16] = p.r[2];
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018118C;
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[2]);
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800D1368 } else { 0x800D135C };
            }
            0x800D135C => {
                cyc += 3;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018128C;
                p.w32(p.r[28].wrapping_add(0x00000514), p.r[2]);
                cur_pc = 0x800D1368;
            }
            0x800D1368 => {
                cyc += 2;
                p.r[31] = 0x800D1370;
                p.cycles = cyc; p.pc = 0x8011A700; return;
            }
            0x800D1370 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D138C } else { 0x800D1380 };
            }
            0x800D1380 => {
                cyc += 3;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018138C;
                p.w32(p.r[28].wrapping_add(0x00000518), p.r[2]);
                cur_pc = 0x800D138C;
            }
            0x800D138C => {
                cyc += 2;
                p.r[31] = 0x800D1394;
                p.cycles = cyc; p.pc = 0x801518D8; return;
            }
            0x800D1394 => {
                cyc += 2;
                p.r[31] = 0x800D139C;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800D139C => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000014;
                cur_pc = if b_taken { 0x800D13AC } else { 0x800D13A8 };
            }
            0x800D13A8 => {
                cyc += 1;
                p.r[2] = 0x0000000F;
                cur_pc = 0x800D13AC;
            }
            0x800D13AC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000014), p.r[2]);
                p.r[17] = 0x80180000;
                p.r[17] = 0x8018118C;
                cur_pc = 0x800D13B8;
            }
            0x800D13B8 => {
                cyc += 2;
                p.r[31] = 0x800D13C0;
                p.cycles = cyc; p.pc = 0x800D18A0; return;
            }
            0x800D13C0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D17F0; return; }
                cur_pc = 0x800D13C8;
            }
            0x800D13C8 => {
                cyc += 2;
                p.r[31] = 0x800D13D0;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x800D13D0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018118C;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D13E8 } else { 0x800D13E4 };
            }
            0x800D13E4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000080);
                cur_pc = 0x800D13E8;
            }
            0x800D13E8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[4] = p.r32(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[3]);
                p.r[31] = 0x800D1404;
                p.r[5] = 0x00001000;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            0x800D1404 => {
                cyc += 2;
                p.r[31] = 0x800D140C;
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x800D140C => {
                cyc += 2;
                p.r[31] = 0x800D1414;
                p.cycles = cyc; p.pc = 0x80126464; return;
            }
            0x800D1414 => {
                cyc += 2;
                p.r[31] = 0x800D141C;
                p.cycles = cyc; p.pc = 0x800DC348; return;
            }
            0x800D141C => {
                cyc += 2;
                p.r[31] = 0x800D1424;
                p.cycles = cyc; p.pc = 0x8014B45C; return;
            }
            0x800D1424 => {
                cyc += 2;
                p.r[31] = 0x800D142C;
                p.cycles = cyc; p.pc = 0x80114B48; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d142c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D142C => {
                cyc += 2;
                p.r[31] = 0x800D1434;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80155E80; return;
            }
            0x800D1434 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D1440;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800D8230; return;
            }
            0x800D1440 => {
                cyc += 2;
                p.r[31] = 0x800D1448;
                p.cycles = cyc; p.pc = 0x800D87B4; return;
            }
            0x800D1448 => {
                cyc += 2;
                p.r[31] = 0x800D1450;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800D1450 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D146C } else { 0x800D145C };
            }
            0x800D145C => {
                cyc += 2;
                p.r[31] = 0x800D1464;
                p.cycles = cyc; p.pc = 0x800D4D58; return;
            }
            0x800D1464 => {
                cyc += 2;
                p.r[31] = 0x800D146C;
                p.cycles = cyc; p.pc = 0x800D6188; return;
            }
            0x800D146C => {
                cyc += 2;
                p.r[31] = 0x800D1474;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800D1474 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D1490 } else { 0x800D1480 };
            }
            0x800D1480 => {
                cyc += 2;
                p.r[31] = 0x800D1488;
                p.cycles = cyc; p.pc = 0x800D5AF0; return;
            }
            0x800D1488 => {
                cyc += 2;
                p.r[31] = 0x800D1490;
                p.cycles = cyc; p.pc = 0x801274C0; return;
            }
            0x800D1490 => {
                cyc += 2;
                p.r[31] = 0x800D1498;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800D1498 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D14AC } else { 0x800D14A4 };
            }
            0x800D14A4 => {
                cyc += 2;
                p.r[31] = 0x800D14AC;
                p.cycles = cyc; p.pc = 0x800D6800; return;
            }
            0x800D14AC => {
                cyc += 2;
                p.r[31] = 0x800D14B4;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800D14B4 => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D14C8 } else { 0x800D14C0 };
            }
            0x800D14C0 => {
                cyc += 2;
                p.r[31] = 0x800D14C8;
                p.cycles = cyc; p.pc = 0x801277A8; return;
            }
            0x800D14C8 => {
                cyc += 2;
                p.r[31] = 0x800D14D0;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800D14D0 => {
                cyc += 3;
                p.r[3] = 0x00000007;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D14E4 } else { 0x800D14DC };
            }
            0x800D14DC => {
                cyc += 2;
                p.r[31] = 0x800D14E4;
                p.cycles = cyc; p.pc = 0x80127CE0; return;
            }
            0x800D14E4 => {
                cyc += 2;
                p.r[31] = 0x800D14EC;
                p.cycles = cyc; p.pc = 0x80110A40; return;
            }
            0x800D14EC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D14F8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80110BE4; return;
            }
            0x800D14F8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D1504;
                p.cycles = cyc; p.pc = 0x8014B484; return;
            }
            0x800D1504 => {
                cyc += 2;
                p.r[31] = 0x800D150C;
                p.cycles = cyc; p.pc = 0x80152194; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d150c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D150C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D1518;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80152284; return;
            }
            0x800D1518 => {
                cyc += 2;
                p.r[31] = 0x800D1520;
                p.cycles = cyc; p.pc = 0x8011A700; return;
            }
            0x800D1520 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000010));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D15A0 } else { 0x800D1530 };
            }
            0x800D1530 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018128C;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D1548 } else { 0x800D1544 };
            }
            0x800D1544 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000080);
                cur_pc = 0x800D1548;
            }
            0x800D1548 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000514), p.r[3]);
                p.r[31] = 0x800D1558;
                p.r[5] = 0x00001000;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            0x800D1558 => {
                cyc += 2;
                p.r[31] = 0x800D1560;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80155E80; return;
            }
            0x800D1560 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[5] = 0x00000001;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D157C;
                p.cycles = cyc; p.pc = 0x800D8230; return;
            }
            0x800D157C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[31] = 0x800D1588;
                p.cycles = cyc; p.pc = 0x8014B484; return;
            }
            0x800D1588 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[31] = 0x800D1594;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80110BE4; return;
            }
            0x800D1594 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                cur_pc = 0x800D1618;
            }
            0x800D15A0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D1620 } else { 0x800D15B0 };
            }
            0x800D15B0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018138C;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D15C8 } else { 0x800D15C4 };
            }
            0x800D15C4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000080);
                cur_pc = 0x800D15C8;
            }
            0x800D15C8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000518), p.r[3]);
                p.r[31] = 0x800D15D8;
                p.r[5] = 0x00001000;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            0x800D15D8 => {
                cyc += 2;
                p.r[31] = 0x800D15E0;
                p.r[4] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80155E80; return;
            }
            0x800D15E0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[5] = 0x00000001;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D15FC;
                p.cycles = cyc; p.pc = 0x800D8230; return;
            }
            0x800D15FC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[31] = 0x800D1608;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80110BE4; return;
            }
            0x800D1608 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[31] = 0x800D1614;
                p.cycles = cyc; p.pc = 0x8014B484; return;
            }
            0x800D1614 => {
                cyc += 1;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                cur_pc = 0x800D1618;
            }
            0x800D1618 => {
                cyc += 2;
                p.r[31] = 0x800D1620;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80152284; return;
            }
            0x800D1620 => {
                cyc += 2;
                p.r[31] = 0x800D1628;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x800D1628 => {
                cyc += 2;
                p.r[31] = 0x800D1630;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x800D1630 => {
                cyc += 2;
                p.r[31] = 0x800D1638;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1638(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D1638 => {
                cyc += 2;
                p.r[31] = 0x800D1640;
                p.r[4] = p.r[2].wrapping_sub(p.r[16]);
                p.cycles = cyc; p.pc = 0x801553C8; return;
            }
            0x800D1640 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000014));
                                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D1628; return; }
                cur_pc = 0x800D1654;
            }
            0x800D1654 => {
                cyc += 2;
                p.r[31] = 0x800D165C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800D165C => {
                cyc += 3;
                p.r[2] = p.r[2] << 16;
                p.r[31] = 0x800D1668;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800D19B0; return;
            }
            0x800D1668 => {
                cyc += 2;
                p.r[31] = 0x800D1670;
                p.cycles = cyc; p.pc = 0x80155214; return;
            }
            0x800D1670 => {
                cyc += 2;
                p.r[31] = 0x800D1678;
                p.cycles = cyc; p.pc = 0x801551E8; return;
            }
            0x800D1678 => {
                cyc += 2;
                p.r[31] = 0x800D1680;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80148B1C; return;
            }
            0x800D1680 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D168C;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x800D168C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[31] = 0x800D1698;
                p.r[4] = p.r[4].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x80141BA0; return;
            }
            0x800D1698 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x800D16AC;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x800D16AC => {
                cyc += 2;
                p.r[31] = 0x800D16B4;
                p.cycles = cyc; p.pc = 0x8011EDC4; return;
            }
            0x800D16B4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800D17B0; return; }
                cur_pc = 0x800D16C0;
            }
            0x800D16C0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000010));
                                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D1718 } else { 0x800D16D0 };
            }
            0x800D16D0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D16E8 } else { 0x800D16D8 };
            }
            0x800D16D8 => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x800D16FC } else { 0x800D16E0 };
            }
            0x800D16E0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D17B0; return;
            }
            0x800D16E8 => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800D1768; return; }
                cur_pc = 0x800D16F4;
            }
            0x800D16F4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D17B0; return;
            }
            0x800D16FC => {
                cyc += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D1710;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800F8370; return;
            }
            0x800D1710 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D17B0; return;
            }
            0x800D1718 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D172C;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800F9084; return;
            }
            0x800D172C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[31] = 0x800D1738;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x800D1738 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000514));
                                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x800D174C;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x800D174C => {
                cyc += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = 0x00000001;
                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D1760;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800F9084; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1760(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D1760 => {
                cyc += 2;
                cur_pc = 0x800D17B0;
            }
            0x800D1768 => {
                cyc += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D177C;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800F9D48; return;
            }
            0x800D177C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000514));
                p.r[31] = 0x800D1788;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x800D1788 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000514));
                                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x800D179C;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x800D179C => {
                cyc += 5;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = 0x00000001;
                p.r[5] = p.r[5] ^ p.r[17];
                p.r[31] = 0x800D17B0;
                p.r[5] = if p.r[5] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = 0x800F9D48; return;
            }
            0x800D17B0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D17E0 } else { 0x800D17C0 };
            }
            0x800D17C0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000518));
                p.r[31] = 0x800D17CC;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x800D17CC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000518));
                                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x800D17E0;
                p.r[4] = p.r[4].wrapping_add(0x00003FFC);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x800D17E0 => {
                cyc += 2;
                p.r[31] = 0x800D17E8;
                p.cycles = cyc; p.pc = 0x80129528; return;
            }
            0x800D17E8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D13B8; return;
            }
            0x800D17F0 => {
                cyc += 2;
                p.r[31] = 0x800D17F8;
                p.cycles = cyc; p.pc = 0x801518CC; return;
            }
            0x800D17F8 => {
                cyc += 2;
                p.r[31] = 0x800D1800;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150C50; return;
            }
            0x800D1800 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000004));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D181C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28]);
                                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 3;
                cur_pc = if b_taken { 0x800D1850 } else { 0x800D1830 };
            }
            0x800D1830 => {
                cyc += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00001170), p.r[4]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x0000116C), p.r[5]);
                p.r[2] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[28], p.r[2]);
                cur_pc = 0x800D1850;
            }
            0x800D1850 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1858 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28]);
                p.r[3] = 0x00000000;
                p.r[5] = 0xFFFFFFFF;
                p.r[4] = p.r[2] << 3;
                p.r[3] = 0x00000001;
                cur_pc = 0x800D186C;
            }
            0x800D186C => {
                cyc += 9;
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00001170), 0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x0000116C), p.r[5]);
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x800D186C } else { 0x800D1890 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D1890 => {
                cyc += 4;
                p.w32(p.r[28], 0u32);
                p.w32(p.r[28].wrapping_add(0x00000004), 0u32);
                let j_tgt = p.r[31];
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D18A0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28]);
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x800D1914; return; }
                cur_pc = 0x800D18BC;
            }
            0x800D18BC => {
                cyc += 3;
                p.r[18] = 0xFFFFFFFF;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800D1908; return; }
                cur_pc = 0x800D18C8;
            }
            0x800D18C8 => {
                cyc += 2;
                p.r[17] = 0x80180000;
                p.r[17] = 0x8018116C;
                cur_pc = 0x800D18D0;
            }
            0x800D18D0 => {
                cyc += 2;
                p.r[31] = 0x800D18D8;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800D18D8 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.w32(p.r[17], p.r[3]);
                p.cycles = cyc; p.pc = if b_taken { 0x800D18F4 } else { 0x800D18F0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d18f0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D18F0 => {
                cyc += 1;
                p.r[18] = p.r[16];
                cur_pc = 0x800D18F4;
            }
            0x800D18F4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28]);
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000008);
                if b_taken { p.cycles = cyc; p.pc = 0x800D18D0; return; }
                cur_pc = 0x800D1908;
            }
            0x800D1908 => {
                cyc += 3;
                p.r[2] = 0xFFFFFFFF;
                let b_taken = p.r[18] != p.r[2];
                p.r[2] = p.r[18] << 3;
                cur_pc = if b_taken { 0x800D191C } else { 0x800D1914 };
            }
            0x800D1914 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x800D1994;
            }
            0x800D191C => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001170));
                p.r[5] = p.r32(p.r[28]);
                p.r[16] = p.r[18].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D1984 } else { 0x800D1940 };
            }
            0x800D1940 => {
                cyc += 1;
                p.r[4] = p.r[16] << 3;
                cur_pc = 0x800D1944;
            }
            0x800D1944 => {
                cyc += 16;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001170));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x0000116C));
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00001168), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00001164), p.r[3]);
                p.r[2] = if (p.r[16] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000008);
                cur_pc = if b_taken { 0x800D1944 } else { 0x800D1984 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D1984 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28]);
                p.r[2] = 0x00000001;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[28], p.r[3]);
                cur_pc = 0x800D1994;
            }
            0x800D1994 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D19B0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000018), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D19C8 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000018), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D19D4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D19E0 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018118C;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D19F0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018118C;
                p.r[2] = p.r[2] ^ p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1A08 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018118C;
                p.r[2] = p.r[2] ^ p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1A20 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1A2C => {
                cyc += 5;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018118C;
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[2]);
                let b_taken = p.r[4] == 0u32;
                p.r[2] = 0x8018120C;
                cur_pc = if b_taken { 0x800D1A44 } else { 0x800D1A40 };
            }
            0x800D1A40 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[2]);
                cur_pc = 0x800D1A44;
            }
            0x800D1A44 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1A4C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[3] = 0x80180000;
                p.r[3] = 0x8018118C;
                p.r[2] = p.r[2] ^ p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1A64 => {
                cyc += 4;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801B600C;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1A74 => {
                cyc += 4;
                p.r[2] = 0x801E0000;
                p.r[2] = 0x801E5A8C;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1A84 => {
                cyc += 48;
                p.r[4] = 0x00010000;
                p.r[4] = 0x00017CF0;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80181190;
                p.r[6] = 0x801B0000;
                p.r[6] = 0x801B600C;
                p.r[5] = 0x801D0000;
                p.r[5] = 0x801CDD4C;
                p.r[2] = 0x801E0000;
                p.r[2] = 0x801E5A8C;
                p.w32_ram(0x60464, p.r[6]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60484, p.r[5]);
                p.w32_ram(0x60463, p.r[2]);
                p.r[2] = 0x801F0000;
                p.r[2] = 0x801E9A8C;
                p.r[7] = 0x801CDCFC;
                p.r[4] = 0x801E5A3C;
                p.r[3] = 0x8018118C;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60483, p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018128C;
                p.r[8] = 0x801F0000;
                p.r[8] = 0x801EDA8C;
                p.w32(p.r[28].wrapping_add(0x00000510), p.r[3]);
                p.r[3] = 0x801F0000;
                p.r[3] = 0x801F1A8C;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60466, p.r[7]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60486, p.r[4]);
                p.w32_ram(0x604A3, p.r[8]);
                p.w32(p.r[28].wrapping_add(0x00000514), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x80181390;
                p.r[1] = 0x80180000;
                p.w32_ram(0x604C3, p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x604A4, p.r[6]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x604C4, p.r[5]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x604A6, p.r[7]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x604C6, p.r[4]);
                p.w32_ram(0x604E4, p.r[6]);
                p.r[1] = 0x80180000;
                cur_pc = 0x800D1B44;
            }
            0x800D1B44 => {
                cyc += 12;
                p.w32(p.r[1].wrapping_add(0x00001410), p.r[5]);
                p.w32(p.r[2].wrapping_add(0xFFFFFFFC), p.r[8]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60503, p.r[3]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x604E6, p.r[7]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x60506, p.r[4]);
                p.w32(p.r[28].wrapping_add(0x00000518), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1b74(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D1B74 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018128C;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1B84 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018138C;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1B94 => {
                cyc += 3;
                p.r[2] = 0x00000001;
                let b_taken = p.r[4] != p.r[2];
                cur_pc = if b_taken { 0x800D1BAC } else { 0x800D1BA0 };
            }
            0x800D1BA0 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x0000000C), p.r[4]);
                cur_pc = 0x800D1BB0;
            }
            0x800D1BAC => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x0000000C), 0u32);
                cur_pc = 0x800D1BB0;
            }
            0x800D1BB0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1BB8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D1BF8 } else { 0x800D1BC8 };
            }
            0x800D1BC8 => {
                cyc += 10;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[4] = 0x80180000;
                p.r[4] = 0x8018138C;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018118C;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800D1BF4 } else { 0x800D1BF0 };
            }
            0x800D1BF0 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                cur_pc = 0x800D1BF4;
            }
            0x800D1BF4 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x00000518), p.r[4]);
                cur_pc = 0x800D1BF8;
            }
            0x800D1BF8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1C00 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000008));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1C0C => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000008), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1C18 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000010));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1C24 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000010), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1C30 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1C38 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000510));
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018118C;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800D1C5C } else { 0x800D1C4C };
            }
            0x800D1C4C => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018130C;
                cur_pc = 0x800D1C64;
            }
            0x800D1C5C => {
                cyc += 2;
                p.r[2] = 0x80180000;
                p.r[2] = 0x8018128C;
                cur_pc = 0x800D1C64;
            }
            0x800D1C64 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000514), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1C70 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x80010000;
                p.r[16] = 0x80019C40;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.ram[0x6710];
                p.r[16] = 0x80010000;
                p.r[16] = 0x80019C44;
                p.r[2] = p.ram[0x6711];
                p.r[16] = 0x80010000;
                let b_taken = p.r[4] == 0u32;
                p.r[16] = 0x80019C48;
                cur_pc = if b_taken { 0x800D1CAC } else { 0x800D1CA8 };
            }
            0x800D1CA8 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[16]);
                cur_pc = 0x800D1CAC;
            }
            0x800D1CAC => {
                cyc += 8;
                p.r[16] = 0x80010000;
                p.r[16] = 0x80019C4C;
                p.r[2] = p.ram[0x6713];
                p.r[16] = 0x80010000;
                p.r[16] = 0x80019C50;
                p.r[4] = p.ram[0x6714];
                p.r[31] = 0x800D1CCC;
                p.cycles = cyc; p.pc = 0x8015166C; return;
            }
            0x800D1CCC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16]);
                p.r[16] = 0x80010000;
                p.r[16] = 0x80019C58;
                p.w32(p.r[28].wrapping_add(0x0000051C), p.r[2]);
                p.r[18] = p.ram[0x6716];
                p.r[17] = 0x00000000;
                p.r[16] = 0x80010000;
                p.w32(p.r[28].wrapping_add(0x00000524), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000528), 0u32);
                let b_taken = p.r[18] == 0u32;
                p.r[16] = 0x80019C5C;
                p.cycles = cyc; p.pc = if b_taken { 0x800D1D48 } else { 0x800D1CF8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1cf8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D1CF8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D1D20 } else { 0x800D1D08 };
            }
            0x800D1D08 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800CE910;
                p.r[31] = 0x800D1D18;
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x800D1D18 => {
                cyc += 2;
                cur_pc = 0x800D1D48;
            }
            0x800D1D20 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r32(p.r[28].wrapping_add(0x0000051C));
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800D1DB0;
                p.r[31] = 0x800D1D3C;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8014ABF8; return;
            }
            0x800D1D3C => {
                cyc += 3;
                p.r[2] = if p.r[17] < p.r[18] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D1CF8 } else { 0x800D1D48 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D1D48 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1D64 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D1D7C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014952C; return;
            }
            0x800D1D7C => {
                cyc += 3;
                p.r[16] = p.r[2];
                p.r[31] = 0x800D1D88;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80149444; return;
            }
            0x800D1D88 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800D1D94;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801495A8; return;
            }
            0x800D1D94 => {
                cyc += 7;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D1DB0 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.r[2] = if (p.r[16] as i32) < 9000 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                cur_pc = if b_taken { 0x800D1DEC } else { 0x800D1DDC };
            }
            0x800D1DDC => {
                cyc += 2;
                p.r[31] = 0x800D1DE4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80121E18; return;
            }
            0x800D1DE4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1DEC => {
                cyc += 3;
                p.r[2] = 0x000000D4;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 213 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D1DF8;
            }
            0x800D1DF8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000070;
                if b_taken { p.cycles = cyc; p.pc = 0x800D239C; return; }
                cur_pc = 0x800D1E00;
            }
            0x800D1E00 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 113 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2A28; return; }
                cur_pc = 0x800D1E08;
            }
            0x800D1E08 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000037;
                if b_taken { p.cycles = cyc; p.pc = 0x800D20D0; return; }
                cur_pc = 0x800D1E10;
            }
            0x800D1E10 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 56 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D1E18;
            }
            0x800D1E18 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000022;
                if b_taken { p.cycles = cyc; p.pc = 0x800D1F6C; return; }
                cur_pc = 0x800D1E20;
            }
            0x800D1E20 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 35 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B20; return; }
                cur_pc = 0x800D1E28;
            }
            0x800D1E28 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000013;
                if b_taken { p.cycles = cyc; p.pc = 0x800D1ED4; return; }
                cur_pc = 0x800D1E30;
            }
            0x800D1E30 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 20 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D1E38;
            }
            0x800D1E38 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x800D1E84; return; }
                cur_pc = 0x800D1E40;
            }
            0x800D1E40 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 4 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800D2924 } else { 0x800D1E48 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1e48(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D1E48 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800D1E68 } else { 0x800D1E50 };
            }
            0x800D1E50 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2944; return; }
                cur_pc = 0x800D1E58;
            }
            0x800D1E58 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2978; return; }
                cur_pc = 0x800D1E60;
            }
            0x800D1E60 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1E68 => {
                cyc += 3;
                p.r[2] = 0x00000010;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000012;
                if b_taken { p.cycles = cyc; p.pc = 0x800D29B0; return; }
                cur_pc = 0x800D1E74;
            }
            0x800D1E74 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D1E7C;
            }
            0x800D1E7C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1E84 => {
                cyc += 3;
                p.r[2] = 0x00000016;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 23 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D1E90;
            }
            0x800D1E90 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000014;
                cur_pc = if b_taken { 0x800D1EB0 } else { 0x800D1E98 };
            }
            0x800D1E98 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000015;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D1EA0;
            }
            0x800D1EA0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B78; return; }
                cur_pc = 0x800D1EA8;
            }
            0x800D1EA8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1EB0 => {
                cyc += 3;
                p.r[2] = 0x00000018;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 24 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D1EBC;
            }
            0x800D1EBC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000020;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D1EC4;
            }
            0x800D1EC4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D29C4; return; }
                cur_pc = 0x800D1ECC;
            }
            0x800D1ECC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1ED4 => {
                cyc += 3;
                p.r[2] = 0x00000028;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 41 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D1EE0;
            }
            0x800D1EE0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000025;
                if b_taken { p.cycles = cyc; p.pc = 0x800D1F2C; return; }
                cur_pc = 0x800D1EE8;
            }
            0x800D1EE8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 38 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D1EF0;
            }
            0x800D1EF0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000023;
                cur_pc = if b_taken { 0x800D1F10 } else { 0x800D1EF8 };
            }
            0x800D1EF8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000024;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D1F00;
            }
            0x800D1F00 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D1F08;
            }
            0x800D1F08 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1F10 => {
                cyc += 3;
                p.r[2] = 0x00000026;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000027;
                p.cycles = cyc; p.pc = if b_taken { 0x800D2FE0 } else { 0x800D1F1C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1f1c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D1F1C => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D1F24;
            }
            0x800D1F24 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1F2C => {
                cyc += 3;
                p.r[2] = 0x00000033;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 52 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D1F38;
            }
            0x800D1F38 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000030;
                cur_pc = if b_taken { 0x800D1F58 } else { 0x800D1F40 };
            }
            0x800D1F40 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000032;
                if b_taken { p.cycles = cyc; p.pc = 0x800D29D8; return; }
                cur_pc = 0x800D1F48;
            }
            0x800D1F48 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D1F50;
            }
            0x800D1F50 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1F58 => {
                cyc += 3;
                p.r[2] = 0x00000035;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B78; return; }
                cur_pc = 0x800D1F64;
            }
            0x800D1F64 => {
                cyc += 2;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D2FE4; return;
            }
            0x800D1F6C => {
                cyc += 3;
                p.r[2] = 0x00000054;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 85 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE0; return; }
                cur_pc = 0x800D1F78;
            }
            0x800D1F78 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000045;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2024; return; }
                cur_pc = 0x800D1F80;
            }
            0x800D1F80 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 70 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B74; return; }
                cur_pc = 0x800D1F88;
            }
            0x800D1F88 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000042;
                cur_pc = if b_taken { 0x800D1FD4 } else { 0x800D1F90 };
            }
            0x800D1F90 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 67 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B00; return; }
                cur_pc = 0x800D1F98;
            }
            0x800D1F98 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000038;
                cur_pc = if b_taken { 0x800D1FB8 } else { 0x800D1FA0 };
            }
            0x800D1FA0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000040;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D1FA8;
            }
            0x800D1FA8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D29EC; return; }
                cur_pc = 0x800D1FB0;
            }
            0x800D1FB0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1FB8 => {
                cyc += 3;
                p.r[2] = 0x00000043;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000044;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B60; return; }
                cur_pc = 0x800D1FC4;
            }
            0x800D1FC4 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2FE4; return; }
                cur_pc = 0x800D1FCC;
            }
            0x800D1FCC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            0x800D1FD4 => {
                cyc += 3;
                p.r[2] = 0x00000048;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 73 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B9C; return; }
                cur_pc = 0x800D1FE0;
            }
            0x800D1FE0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000046;
                if b_taken { p.cycles = cyc; p.pc = 0x800D2000; return; }
                cur_pc = 0x800D1FE8;
            }
            0x800D1FE8 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = 0x00000047;
                p.cycles = cyc; p.pc = if b_taken { 0x800D2FE0 } else { 0x800D1FF0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d1ff0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D1FF0 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D2B88; return; }
                cur_pc = 0x800D1FF8;
            }
            0x800D1FF8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D3178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

