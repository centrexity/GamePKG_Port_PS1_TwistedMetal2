// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80133278 {
        if v_pc >= 0x8013200C && v_pc <= 0x801321B0 { f_8013200c(p); return; }
        if v_pc >= 0x801321C4 && v_pc <= 0x801323E8 { f_801321c4(p); return; }
        if v_pc >= 0x80132408 && v_pc <= 0x80132710 { f_80132408(p); return; }
        if v_pc >= 0x80132728 && v_pc <= 0x80132920 { f_80132728(p); return; }
        if v_pc >= 0x80132938 && v_pc <= 0x80132BB4 { f_80132938(p); return; }
        if v_pc >= 0x80132BD0 && v_pc <= 0x80132E50 { f_80132bd0(p); return; }
        if v_pc >= 0x80132E6C && v_pc <= 0x801330F0 { f_80132e6c(p); return; }
        if v_pc >= 0x8013310C && v_pc <= 0x80133270 { f_8013310c(p); return; }
    } else {
        if v_pc >= 0x80133278 && v_pc <= 0x801333B8 { f_80133278(p); return; }
        if v_pc >= 0x801333BC && v_pc <= 0x80133550 { f_801333bc(p); return; }
        if v_pc >= 0x80133558 && v_pc <= 0x80133778 { f_80133558(p); return; }
        if v_pc >= 0x80133788 && v_pc <= 0x80133920 { f_80133788(p); return; }
        if v_pc >= 0x8013392C && v_pc <= 0x80133A84 { f_8013392c(p); return; }
        if v_pc >= 0x80133A8C && v_pc <= 0x80133CA4 { f_80133a8c(p); return; }
        if v_pc >= 0x80133CAC && v_pc <= 0x80133E68 { f_80133cac(p); return; }
        if v_pc >= 0x80133E7C && v_pc <= 0x80133FE8 { f_80133e7c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8013200c(p: &mut Psx) {
    match p.pc {
            0x8013200C => {
                p.cycles += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[6] = 0x000000D2;
                p.r[31] = 0x80132020;
                p.r[7] = 0x0000003C;
                p.pc = 0x801536F4; return;
            }
            0x80132020 => {
                p.cycles += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000002;
                p.r[6] = 0x000000D2;
                p.r[31] = 0x80132034;
                p.r[7] = 0x0000003C;
                p.pc = 0x801536F4; return;
            }
            0x80132034 => {
                p.cycles += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000064;
                p.r[6] = 0x00000064;
                p.r[31] = 0x80132048;
                p.r[7] = 0x00000064;
                p.pc = 0x80153964; return;
            }
            0x80132048 => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFF44;
                p.r[6] = 0x80040000;
                p.r[31] = 0x80132060;
                p.r[6] = 0x80048270;
                p.pc = 0x80121FA8; return;
            }
            0x80132060 => {
                p.cycles += 8;
                p.r[23] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[23];
                p.r[5] = 0x00002329;
                p.r[6] = 0x00000001;
                p.r[16] = 0x80130000;
                p.r[16] = 0x801334E8;
                p.r[31] = 0x80132080;
                p.r[7] = 0x801334E8;
                p.pc = 0x80137F60; return;
            }
            0x80132080 => {
                p.cycles += 5;
                p.r[4] = p.r[23];
                p.r[5] = 0xFFFFFDA8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80132094;
                p.r[7] = 0x000002D0;
                p.pc = 0x80123E1C; return;
            }
            0x80132094 => {
                p.cycles += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x801320A0;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x801320A0 => {
                p.cycles += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x801320AC;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x801320AC => {
                p.cycles += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x801320B8;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x801320B8 => {
                p.cycles += 6;
                p.r[22] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[22];
                p.r[5] = 0x0000232A;
                p.r[6] = 0x00000001;
                p.r[31] = 0x801320D0;
                p.r[7] = 0x00000000;
                p.pc = 0x80137F60; return;
            }
            0x801320D0 => {
                p.cycles += 5;
                p.r[4] = p.r[22];
                p.r[5] = 0x00000258;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801320E4;
                p.r[7] = 0x00000218;
                p.pc = 0x80123E1C; return;
            }
            0x801320E4 => {
                p.cycles += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x801320F0;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x801320F0 => {
                p.cycles += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x801320FC;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x801320FC => {
                p.cycles += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x80132108;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80132108 => {
                p.cycles += 6;
                p.r[20] = p.r[29].wrapping_add(0x000000C0);
                p.r[4] = p.r[20];
                p.r[5] = 0x0000232B;
                p.r[6] = 0x00000001;
                p.r[31] = 0x80132120;
                p.r[7] = p.r[16];
                p.pc = 0x80137F60; return;
            }
            0x80132120 => {
                p.cycles += 5;
                p.r[4] = p.r[20];
                p.r[5] = 0xFFFFFDA8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80132134;
                p.r[7] = 0x00000160;
                p.pc = 0x80123E1C; return;
            }
            0x80132134 => {
                p.cycles += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80132140;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80132140 => {
                p.cycles += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x8013214C;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x8013214C => {
                p.cycles += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80132158;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80132158 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000000F8);
                p.w32(p.r[29].wrapping_add(0x000006D0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x0000232C;
                p.r[31] = 0x80132170;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80132170 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0xFFFFFF00;
                p.r[6] = 0xFFFFFD80;
                p.r[31] = 0x80132184;
                p.r[7] = 0xFFFFFF10;
                p.pc = 0x80123E1C; return;
            }
            0x80132184 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000AA;
                p.r[31] = 0x80132198;
                p.r[7] = 0x00000000;
                p.pc = 0x80123E08; return;
            }
            0x80132198 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000130);
                p.w32(p.r[29].wrapping_add(0x000006D8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = 0x0000232C;
                p.r[31] = 0x801321B0;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x801321B0 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = 0x00000100;
                p.r[6] = 0xFFFFFD80;
                p.r[31] = 0x801321C4;
                p.r[7] = 0xFFFFFF10;
                p.pc = 0x80123E1C; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801321c4(p: &mut Psx) {
    match p.pc {
            0x801321C4 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000AA;
                p.r[31] = 0x801321D8;
                p.r[7] = 0x00000800;
                p.pc = 0x80123E08; return;
            }
            0x801321D8 => {
                p.cycles += 5;
                p.r[18] = p.r[29].wrapping_add(0x00000168);
                p.r[4] = p.r[18];
                p.r[5] = 0x0000232D;
                p.r[31] = 0x801321EC;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x801321EC => {
                p.cycles += 5;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFC40;
                p.r[31] = 0x80132200;
                p.r[7] = 0xFFFFFFD8;
                p.pc = 0x80123E1C; return;
            }
            0x80132200 => {
                p.cycles += 5;
                p.r[21] = p.r[29].wrapping_add(0x000001A0);
                p.r[4] = p.r[21];
                p.r[5] = 0x0000232E;
                p.r[31] = 0x80132214;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80132214 => {
                p.cycles += 5;
                p.r[4] = p.r[21];
                p.r[5] = 0xFFFFFCE0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80132228;
                p.r[7] = 0x00000198;
                p.pc = 0x80123E1C; return;
            }
            0x80132228 => {
                p.cycles += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80132234;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80132234 => {
                p.cycles += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80132240;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x80132240 => {
                p.cycles += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x8013224C;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x8013224C => {
                p.cycles += 5;
                p.r[19] = p.r[29].wrapping_add(0x000001D8);
                p.r[4] = p.r[19];
                p.r[5] = 0x0000232F;
                p.r[31] = 0x80132260;
                p.r[6] = 0x00000000;
                p.pc = 0x80123E98; return;
            }
            0x80132260 => {
                p.cycles += 5;
                p.r[4] = p.r[19];
                p.r[5] = 0xFFFFFCE0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80132274;
                p.r[7] = 0x00000198;
                p.pc = 0x80123E1C; return;
            }
            0x80132274 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80132280;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80132280 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x8013228C;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x8013228C => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80132298;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80132298 => {
                p.cycles += 14;
                p.r[8] = p.r[29].wrapping_add(0x00000210);
                p.w32(p.r[29].wrapping_add(0x000006E0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006E0));
                p.r[5] = 0x00000002;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180D10;
                p.r[7] = 0x00000001;
                p.r[2] = 0x000000A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x000000CD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[31] = 0x801322D0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801373EC; return;
            }
            0x801322D0 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000258);
                p.w32(p.r[29].wrapping_add(0x000006E8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[5] = 0x80160000;
                p.r[5] = 0x8016303C;
                p.r[31] = 0x801322EC;
                p.r[16] = 0x0000000F;
                p.pc = 0x80137B8C; return;
            }
            0x801322EC => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000268);
                p.w32(p.r[29].wrapping_add(0x000006F0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006F0));
                p.r[5] = 0x80160000;
                p.r[5] = 0x8016303C;
                p.r[31] = 0x80132308;
                p.r[17] = 0xFFFFFFD8;
                p.pc = 0x80137B34; return;
            }
            0x80132308 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000278);
                p.w32(p.r[29].wrapping_add(0x000006F8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x80160000;
                p.r[5] = 0x8016303C;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80132328;
                p.r[7] = 0x000007D0;
                p.pc = 0x80123828; return;
            }
            0x80132328 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000290);
                p.w32(p.r[29].wrapping_add(0x00000700), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000700));
                p.r[5] = 0x80160000;
                p.r[5] = 0x8016303C;
                p.r[31] = 0x80132344;
                p.r[6] = 0x00000000;
                p.pc = 0x80123870; return;
            }
            0x80132344 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x000002A8);
                p.w32(p.r[29].wrapping_add(0x00000708), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000708));
                p.r[5] = 0x80160000;
                p.r[5] = 0x8016303C;
                p.r[31] = 0x80132360;
                p.r[6] = 0x00000001;
                p.pc = 0x80123870; return;
            }
            0x80132360 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x000002C0);
                p.w32(p.r[29].wrapping_add(0x00000710), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000710));
                p.r[5] = 0x80160000;
                p.r[5] = 0x8016303C;
                p.r[31] = 0x8013237C;
                p.r[6] = 0x00000002;
                p.pc = 0x80123870; return;
            }
            0x8013237C => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000002D8);
                p.w32(p.r[29].wrapping_add(0x00000718), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[5] = p.r[23];
                p.r[6] = 0x00000028;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801323A0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x801323A0 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000002F8);
                p.w32(p.r[29].wrapping_add(0x00000720), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000720));
                p.r[5] = p.r[22];
                p.r[6] = 0xFFFFFFD8;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801323C4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x801323C4 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000318);
                p.w32(p.r[29].wrapping_add(0x00000728), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000728));
                p.r[5] = p.r[20];
                p.r[6] = 0x00000028;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801323E8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x801323E8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000338);
                p.w32(p.r[29].wrapping_add(0x00000730), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = p.r[23];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132408;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80132408(p: &mut Psx) {
    match p.pc {
            0x80132408 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000358);
                p.w32(p.r[29].wrapping_add(0x00000738), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = p.r[23];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80132428;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80132428 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000378);
                p.w32(p.r[29].wrapping_add(0x00000740), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = p.r[22];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132448;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80132448 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000398);
                p.w32(p.r[29].wrapping_add(0x00000748), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = p.r[22];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80132468;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80132468 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003B8);
                p.w32(p.r[29].wrapping_add(0x00000750), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = p.r[20];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132488;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80132488 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003D8);
                p.w32(p.r[29].wrapping_add(0x00000758), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = p.r[20];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x801324A8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801324A8 => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x000003F8);
                p.w32(p.r[29].wrapping_add(0x00000760), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000100;
                p.r[16] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801324D0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x801324D0 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x00000768), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000100;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801324F4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x801324F4 => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x00000438);
                p.w32(p.r[29].wrapping_add(0x00000770), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000014;
                p.r[7] = 0x00000000;
                p.r[16] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013251C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x8013251C => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000458);
                p.w32(p.r[29].wrapping_add(0x00000778), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = p.r[18];
                p.r[6] = 0xFFFFFEC0;
                p.r[7] = 0xFFFFFC40;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x80132540;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8; return;
            }
            0x80132540 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000478);
                p.w32(p.r[29].wrapping_add(0x00000780), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000140;
                p.r[7] = 0xFFFFFC40;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x80132564;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8; return;
            }
            0x80132564 => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x00000498);
                p.w32(p.r[29].wrapping_add(0x00000788), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFD80;
                p.r[2] = 0xFFFFFF88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x8013258C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8; return;
            }
            0x8013258C => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000004B8);
                p.w32(p.r[29].wrapping_add(0x00000790), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000800;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801325B0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A74; return;
            }
            0x801325B0 => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x000004D8);
                p.w32(p.r[29].wrapping_add(0x00000798), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = p.r[18];
                p.r[6] = 0xFFFFFFE0;
                p.r[7] = 0x00000000;
                p.r[16] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801325D8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x801325D8 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000004F8);
                p.w32(p.r[29].wrapping_add(0x000007A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = p.r[18];
                p.r[6] = 0xFFFFFFE0;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801325FC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x801325FC => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000518);
                p.w32(p.r[29].wrapping_add(0x000007A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000020;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80132620;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80132620 => {
                p.cycles += 8;
                p.r[17] = p.r[29].wrapping_add(0x00000538);
                p.r[4] = p.r[17];
                p.r[5] = p.r[18];
                p.r[6] = 0x00000020;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80132640;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80132640 => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x00000558);
                p.w32(p.r[29].wrapping_add(0x000007B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFE0;
                p.r[2] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80132668;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80132668 => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x00000578);
                p.w32(p.r[29].wrapping_add(0x000007B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0xFFFFFEC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80132690;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80132690 => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x00000598);
                p.w32(p.r[29].wrapping_add(0x000007C0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[16] = 0x80130000;
                p.r[16] = 0x8012CC10;
                p.r[31] = 0x801326B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64; return;
            }
            0x801326B8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000005B8);
                p.w32(p.r[29].wrapping_add(0x000007C8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x801326D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64; return;
            }
            0x801326D8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000005D8);
                p.w32(p.r[29].wrapping_add(0x000007D0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801326F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64; return;
            }
            0x801326F8 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000005F8);
                p.w32(p.r[29].wrapping_add(0x000007D8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = p.r[21];
                p.r[31] = 0x80132710;
                p.r[6] = p.r[18];
                p.pc = 0x80137288; return;
            }
            0x80132710 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000610);
                p.w32(p.r[29].wrapping_add(0x000007E0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[5] = p.r[19];
                p.r[31] = 0x80132728;
                p.r[6] = p.r[18];
                p.pc = 0x80137288; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80132728(p: &mut Psx) {
    match p.pc {
            0x80132728 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000628);
                p.w32(p.r[29].wrapping_add(0x000007E8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006E0));
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DD0C;
                p.r[31] = 0x80132748;
                p.r[6] = p.r[18];
                p.pc = 0x80136FB8; return;
            }
            0x80132748 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000648);
                p.w32(p.r[29].wrapping_add(0x000007F0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007F0));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006E0));
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DD38;
                p.r[31] = 0x80132768;
                p.r[6] = p.r[18];
                p.pc = 0x80136FB8; return;
            }
            0x80132768 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000668);
                p.w32(p.r[29].wrapping_add(0x000007F8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007F8));
                p.r[31] = 0x8013277C;
                p.r[5] = p.r[21];
                p.pc = 0x80137C84; return;
            }
            0x8013277C => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000678);
                p.w32(p.r[29].wrapping_add(0x00000800), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[31] = 0x80132790;
                p.r[5] = p.r[19];
                p.pc = 0x80137CF0; return;
            }
            0x80132790 => {
                p.cycles += 12;
                p.r[8] = p.r[29].wrapping_add(0x00000688);
                p.w32(p.r[29].wrapping_add(0x00000808), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[6] = 0x0000001C;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000810), p.r[18]);
                p.r[18] = 0x80160000;
                p.r[18] = 0x8016303C;
                p.r[31] = 0x801327C0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x801327C0 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x000006A8);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[16];
                p.r[6] = 0x0000001D;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801327E0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x801327E0 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x801327EC;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50; return;
            }
            0x801327EC => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x801327F8;
                p.r[5] = p.r[23];
                p.pc = 0x80122534; return;
            }
            0x801327F8 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80132804;
                p.r[5] = p.r[22];
                p.pc = 0x80122534; return;
            }
            0x80132804 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80132810;
                p.r[5] = p.r[20];
                p.pc = 0x80122534; return;
            }
            0x80132810 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[31] = 0x8013281C;
                p.r[4] = p.r[18];
                p.pc = 0x801224F4; return;
            }
            0x8013281C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[31] = 0x80132828;
                p.r[4] = p.r[18];
                p.pc = 0x801224F4; return;
            }
            0x80132828 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[31] = 0x80132834;
                p.r[4] = p.r[18];
                p.pc = 0x801224F4; return;
            }
            0x80132834 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80132840;
                p.r[5] = p.r[21];
                p.pc = 0x801224F4; return;
            }
            0x80132840 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8013284C;
                p.r[5] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x8013284C => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006E0));
                p.r[30] = 0x80160000;
                p.r[30] = 0x8016475C;
                p.r[31] = 0x80132860;
                p.r[4] = p.r[18];
                p.pc = 0x801224F4; return;
            }
            0x80132860 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013287C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x8013287C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F0));
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132898;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132898 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801328B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801328B4 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801328D0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801328D0 => {
                p.cycles += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801328E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x801328E8 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132904;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132904 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000700));
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132920;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132920 => {
                p.cycles += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132938;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80132938(p: &mut Psx) {
    match p.pc {
            0x80132938 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132954;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132954 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000700));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132970;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132970 => {
                p.cycles += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132988;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x80132988 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801329A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801329A4 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000708));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801329C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801329C0 => {
                p.cycles += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801329D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x801329D8 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801329F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801329F4 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000710));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132A10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132A10 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132A2C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132A2C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000720));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132A48;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132A48 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000728));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132A64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132A64 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132A80;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132A80 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132A9C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132A9C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132AB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132AB8 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132AD4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132AD4 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132AF0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132AF0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132B0C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132B0C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132B28;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132B28 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132B44;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132B44 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132B60;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132B60 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132B7C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132B7C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132B98;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132B98 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132BB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132BB4 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007F8));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132BD0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80132bd0(p: &mut Psx) {
    match p.pc {
            0x80132BD0 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132BEC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132BEC => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007F8));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132C08;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132C08 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132C24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132C24 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132C40;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132C40 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132C5C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132C5C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132C78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132C78 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132C94;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132C94 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132CB0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132CB0 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132CCC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132CCC => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132CE8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132CE8 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132D04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132D04 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132D20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132D20 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132D3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132D3C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132D58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132D58 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132D74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132D74 => {
                p.cycles += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132D8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80132D8C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132DA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132DA8 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132DC4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132DC4 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132DE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132DE0 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132DFC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132DFC => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132E18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132E18 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132E34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132E34 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132E50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132E50 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132E6C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80132e6c(p: &mut Psx) {
    match p.pc {
            0x80132E6C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132E88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132E88 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132EA4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132EA4 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80132EC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132EC0 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132EDC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132EDC => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132EF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132EF8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132F14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132F14 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132F30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132F30 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132F4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132F4C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132F68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132F68 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132F84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132F84 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132FA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132FA0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132FBC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132FBC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80132FD8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132FD8 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007F0));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80132FF4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80132FF4 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80133010;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80133010 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x8013302C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x8013302C => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80133048;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80133048 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80133064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80133064 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80133080;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80133080 => {
                p.cycles += 7;
                p.r[4] = p.r[18];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013309C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x8013309C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801330B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801330B8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801330D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801330D4 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801330F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801330F0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013310C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8013310c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013310C => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80133128;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80133128 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80133144;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80133144 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80133160;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80133160 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013317C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x8013317C => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80133198;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80133198 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000708));
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801331B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801331B4 => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFF68;
                p.r[31] = 0x801331C4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80122750; return;
            }
            0x801331C4 => {
                cyc += 2;
                p.r[31] = 0x801331CC;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            0x801331CC => {
                cyc += 2;
                p.r[31] = 0x801331D4;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378DC; return;
            }
            0x801331D4 => {
                cyc += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x801331E0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013790C; return;
            }
            0x801331E0 => {
                cyc += 4;
                p.r[16] = p.r[16] & 0xFF;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013346C; return; }
                cur_pc = 0x801331F0;
            }
            0x801331F0 => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000344));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[31] = 0x80133200;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80133200 => {
                cyc += 2;
                p.r[31] = 0x80133208;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80122B34; return;
            }
            0x80133208 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133214;
                p.w32(p.r[29].wrapping_add(0x000006C8), p.r[2]);
                p.cycles = cyc; p.pc = 0x80137F1C; return;
            }
            0x80133214 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013346C; return; }
                cur_pc = 0x8013321C;
            }
            0x8013321C => {
                cyc += 2;
                p.r[31] = 0x80133224;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x80133224 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[23];
                cur_pc = if b_taken { 0x80133270 } else { 0x8013322C };
            }
            0x8013322C => {
                cyc += 2;
                p.r[31] = 0x80133234;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378DC; return;
            }
            0x80133234 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[31] = 0x80133240;
                p.r[16] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80133240 => {
                cyc += 4;
                p.r[4] = p.r[30];
                p.r[5] = p.r[16];
                p.r[31] = 0x80133250;
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137854; return;
            }
            0x80133250 => {
                cyc += 2;
                p.r[31] = 0x80133258;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378DC; return;
            }
            0x80133258 => {
                cyc += 4;
                p.r[4] = p.r[30];
                p.r[2] = p.r[2] & 0xFF;
                p.r[31] = 0x80133268;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x801378E8; return;
            }
            0x80133268 => {
                cyc += 2;
                p.r[4] = p.r[23];
                p.cycles = cyc; p.pc = 0x801333BC; return;
            }
            0x80133270 => {
                cyc += 2;
                p.r[31] = 0x80133278;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133278(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80133278 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[22];
                cur_pc = if b_taken { 0x80133340 } else { 0x80133280 };
            }
            0x80133280 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[31] = 0x8013328C;
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x8013328C => {
                cyc += 15;
                p.r[3] = 0x2AAA0000;
                p.r[3] = 0x2AAAAAAB;
                p.r[2] = p.r[2].wrapping_add(0x0000000B);
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000344), p.r[2]);
                p.r[31] = 0x801332C8;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x801332C8 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x801332D4;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x801332D4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[31] = 0x801332E0;
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x801332E0 => {
                cyc += 7;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80164868;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x801332FC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C64; return;
            }
            0x801332FC => {
                cyc += 6;
                p.r[4] = 0x00000001;
                p.r[5] = 0x80040000;
                p.r[5] = 0x80048270;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133314;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x80133314 => {
                cyc += 2;
                p.r[31] = 0x8013331C;
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x8013331C => {
                cyc += 2;
                p.r[31] = 0x80133324;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CD8; return;
            }
            0x80133324 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80133314 } else { 0x80133330 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80133330 => {
                cyc += 2;
                p.r[31] = 0x80133338;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            0x80133338 => {
                cyc += 2;
                p.r[4] = p.r[23];
                p.cycles = cyc; p.pc = 0x801333BC; return;
            }
            0x80133340 => {
                cyc += 2;
                p.r[31] = 0x80133348;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x80133348 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[20];
                p.r[4] = p.r[23];
                if b_taken { p.cycles = cyc; p.pc = 0x801333BC; return; }
                cur_pc = 0x80133350;
            }
            0x80133350 => {
                cyc += 2;
                p.r[31] = 0x80133358;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378DC; return;
            }
            0x80133358 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801333A4 } else { 0x80133364 };
            }
            0x80133364 => {
                cyc += 2;
                p.r[31] = 0x8013336C;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x8013336C => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x80133378;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x80133378 => {
                cyc += 6;
                p.r[4] = 0x00000002;
                p.r[5] = 0x0000009F;
                p.r[7] = 0x800D0000;
                p.r[7] = 0x800CFF7C;
                p.r[31] = 0x80133390;
                p.r[6] = 0x00000095;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x80133390 => {
                cyc += 3;
                p.r[4] = 0x0000001E;
                p.r[31] = 0x8013339C;
                p.r[5] = 0x00000078;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8013339C => {
                cyc += 2;
                p.r[4] = p.r[23];
                p.cycles = cyc; p.pc = 0x801333BC; return;
            }
            0x801333A4 => {
                cyc += 2;
                p.r[31] = 0x801333AC;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378DC; return;
            }
            0x801333AC => {
                cyc += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x801333B8;
                p.r[5] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x80137918; return;
            }
            0x801333B8 => {
                cyc += 1;
                p.r[4] = p.r[23];
                p.cycles = cyc; p.pc = 0x801333BC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801333bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801333BC => {
                cyc += 4;
                p.r[5] = 0xFFFFFDA8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801333CC;
                p.r[7] = 0x000002D0;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x801333CC => {
                cyc += 5;
                p.r[4] = p.r[22];
                p.r[5] = 0x00000258;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801333E0;
                p.r[7] = 0x00000218;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x801333E0 => {
                cyc += 5;
                p.r[4] = p.r[20];
                p.r[5] = 0xFFFFFDA8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801333F4;
                p.r[7] = 0x00000160;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x801333F4 => {
                cyc += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x80133400;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80133400 => {
                cyc += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x8013340C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x8013340C => {
                cyc += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80133418;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80133418 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x000001A0);
                p.r[31] = 0x80133424;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80133424 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x000001D8);
                p.r[31] = 0x80133430;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80133430 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8013343C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80137F28; return;
            }
            0x8013343C => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133448;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80137F10; return;
            }
            0x80133448 => {
                cyc += 2;
                p.r[31] = 0x80133450;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80137E38; return;
            }
            0x80133450 => {
                cyc += 2;
                p.r[31] = 0x80133458;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80137E2C; return;
            }
            0x80133458 => {
                cyc += 3;
                p.r[4] = 0x0000001E;
                p.r[31] = 0x80133464;
                p.r[5] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x80133464 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801331CC; return;
            }
            0x8013346C => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x8013347C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801378E8; return;
            }
            0x8013347C => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000210);
                p.r[31] = 0x80133488;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80137394; return;
            }
            0x80133488 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000083C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000838));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000834));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000830));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000082C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000828));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000824));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000081C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[29] = p.r[29].wrapping_add(0x00000840);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801334C0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801334D0;
                p.cycles = cyc; p.pc = 0x8012CD08; return;
            }
            0x801334D0 => {
                cyc += 6;
                p.r[2] = 0x80130000;
                p.r[2] = 0x801334E8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801334E8 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFDB8);
                p.w32(p.r[29].wrapping_add(0x00000220), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000244), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000240), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000023C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000238), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000234), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000230), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000022C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000228), p.r[18]);
                p.r[31] = 0x80133524;
                p.w32(p.r[29].wrapping_add(0x00000224), p.r[17]);
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x80133524 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80133534;
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[2]);
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x80133534 => {
                cyc += 4;
                p.r[17] = 0x00000000;
                p.r[4] = p.r[16];
                p.r[31] = 0x80133544;
                p.w32(p.r[29].wrapping_add(0x00000218), p.r[2]);
                p.cycles = cyc; p.pc = 0x801377C0; return;
            }
            0x80133544 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80133564; return; }
                cur_pc = 0x80133550;
            }
            0x80133550 => {
                cyc += 2;
                p.r[31] = 0x80133558;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133558(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80133558 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80133568 } else { 0x80133564 };
            }
            0x80133564 => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x80133568;
            }
            0x80133568 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                cur_pc = if b_taken { 0x80133580 } else { 0x80133570 };
            }
            0x80133570 => {
                cyc += 4;
                p.r[2] = 0x80130000;
                p.r[2] = 0x80136BB0;
                p.cycles = cyc; p.pc = 0x80133BD4; return;
            }
            0x80133580 => {
                cyc += 9;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016303C;
                p.r[5] = 0x80130000;
                p.r[5] = 0x8012DF84;
                p.r[6] = 0x8012DF84;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DE3C;
                p.r[31] = 0x801335A4;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x801222F0; return;
            }
            0x801335A4 => {
                cyc += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000040);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFF90;
                p.r[6] = 0x80040000;
                p.r[31] = 0x801335BC;
                p.r[6] = 0x80048270;
                p.cycles = cyc; p.pc = 0x80121FA8; return;
            }
            0x801335BC => {
                cyc += 7;
                p.r[16] = p.r[29].wrapping_add(0x00000070);
                p.r[4] = p.r[16];
                p.r[5] = 0x00002328;
                p.r[7] = 0x80130000;
                p.r[7] = 0x80136BB0;
                p.r[31] = 0x801335D8;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x801335D8 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00007D00;
                p.r[31] = 0x801335EC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x801335EC => {
                cyc += 19;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000210));
                                p.r[2] = p.r[10] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000048A0)) as i16 as i32) as u32;
                p.r[3] = 0xB60B0000;
                p.r[3] = 0xB60B60B7;
                p.r[2] = p.r[2] << 12;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[10] = p.hi;
                p.r[5] = p.r[10].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 8) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[31] = 0x80133638;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80123E08; return;
            }
            0x80133638 => {
                cyc += 5;
                p.r[16] = p.r[29].wrapping_add(0x000000A8);
                p.r[4] = p.r[16];
                p.r[5] = 0x00002329;
                p.r[31] = 0x8013364C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x8013364C => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00007D00;
                p.r[31] = 0x80133660;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80133660 => {
                cyc += 5;
                p.r[16] = p.r[29].wrapping_add(0x000000E0);
                p.r[4] = p.r[16];
                p.r[5] = 0x0000232A;
                p.r[31] = 0x80133674;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x80133674 => {
                cyc += 22;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000218));
                                p.r[2] = p.r[10] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000048A2)) as u32;
                p.r[3] = 0x92490000;
                p.r[3] = 0x92492493;
                p.r[2] = p.r[2] << 16;
                p.r[7] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[7], p.r[3]);
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[10] = p.hi;
                p.r[7] = p.r[10].wrapping_add(p.r[7]);
                p.r[7] = ((p.r[7] as i32) >> 2) as u32;
                p.r[7] = p.r[7].wrapping_sub(p.r[2]);
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x801336CC;
                p.r[7] = ((p.r[7] as i32) >> 13) as u32;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x801336CC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801336D8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x801336D8 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801336E4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x801336E4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801336F0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x801336F0 => {
                cyc += 4;
                p.r[30] = 0x80160000;
                p.r[30] = 0x8016475C;
                p.r[31] = 0x80133700;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x80133700 => {
                cyc += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x8013370C;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8012ACB8; return;
            }
            0x8013370C => {
                cyc += 11;
                p.r[4] = p.r[29].wrapping_add(0x00000118);
                p.r[5] = 0x00000002;
                p.r[6] = p.r[2];
                p.r[7] = 0x00000001;
                p.r[2] = 0x000000A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x000000E1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[31] = 0x80133738;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x801373EC; return;
            }
            0x80133738 => {
                cyc += 4;
                p.r[23] = p.r[29].wrapping_add(0x00000160);
                p.r[4] = p.r[23];
                p.r[31] = 0x80133748;
                p.r[5] = 0x0000232B;
                p.cycles = cyc; p.pc = 0x80137FB0; return;
            }
            0x80133748 => {
                cyc += 4;
                p.r[22] = p.r[29].wrapping_add(0x00000168);
                p.r[4] = p.r[22];
                p.r[31] = 0x80133758;
                p.r[5] = 0x0000232E;
                p.cycles = cyc; p.pc = 0x80137FB0; return;
            }
            0x80133758 => {
                cyc += 4;
                p.r[21] = p.r[29].wrapping_add(0x00000170);
                p.r[4] = p.r[21];
                p.r[31] = 0x80133768;
                p.r[5] = 0x0000232D;
                p.cycles = cyc; p.pc = 0x80137FB0; return;
            }
            0x80133768 => {
                cyc += 4;
                p.r[20] = p.r[29].wrapping_add(0x00000178);
                p.r[4] = p.r[20];
                p.r[31] = 0x80133778;
                p.r[5] = 0x0000232C;
                p.cycles = cyc; p.pc = 0x80137FB0; return;
            }
            0x80133778 => {
                cyc += 4;
                p.r[19] = p.r[29].wrapping_add(0x00000180);
                p.r[4] = p.r[19];
                p.r[31] = 0x80133788;
                p.r[5] = 0x00002332;
                p.cycles = cyc; p.pc = 0x80137FB0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133788(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80133788 => {
                cyc += 4;
                p.r[18] = p.r[29].wrapping_add(0x00000188);
                p.r[4] = p.r[18];
                p.r[31] = 0x80133798;
                p.r[5] = 0x0000232F;
                p.cycles = cyc; p.pc = 0x80137FB0; return;
            }
            0x80133798 => {
                cyc += 4;
                p.r[17] = p.r[29].wrapping_add(0x00000190);
                p.r[4] = p.r[17];
                p.r[31] = 0x801337A8;
                p.r[5] = 0x00002331;
                p.cycles = cyc; p.pc = 0x80137FB0; return;
            }
            0x801337A8 => {
                cyc += 4;
                p.r[16] = p.r[29].wrapping_add(0x00000198);
                p.r[4] = p.r[16];
                p.r[31] = 0x801337B8;
                p.r[5] = 0x00002330;
                p.cycles = cyc; p.pc = 0x80137FB0; return;
            }
            0x801337B8 => {
                cyc += 10;
                p.r[4] = p.r[30];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[17]);
                p.r[31] = 0x801337E0;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[16]);
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x801337E0 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                p.r[6] = 0x00000002;
                cur_pc = if b_taken { 0x8013380C } else { 0x801337EC };
            }
            0x801337EC => {
                cyc += 2;
                p.r[31] = 0x801337F4;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x801337F4 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80133808 } else { 0x80133800 };
            }
            0x80133800 => {
                cyc += 2;
                p.r[6] = 0x00000002;
                cur_pc = 0x8013380C;
            }
            0x80133808 => {
                cyc += 1;
                p.r[6] = 0x00000000;
                cur_pc = 0x8013380C;
            }
            0x8013380C => {
                cyc += 7;
                p.r[21] = p.r[29].wrapping_add(0x000001A0);
                p.r[4] = p.r[21];
                p.r[18] = 0x80160000;
                p.r[18] = 0x8016303C;
                p.r[5] = 0x8016303C;
                p.r[31] = 0x80133828;
                p.r[7] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x801237D4; return;
            }
            0x80133828 => {
                cyc += 5;
                p.r[22] = p.r[29].wrapping_add(0x000001B8);
                p.r[4] = p.r[22];
                p.r[5] = p.r[18];
                p.r[31] = 0x8013383C;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123870; return;
            }
            0x8013383C => {
                cyc += 15;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000218));
                                p.r[2] = p.r[10] << 2;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[16] = (p.r16(p.r[1].wrapping_add(0x000048A0)) as i16 as i32) as u32;
                p.r[2] = p.r[10] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x000048A0)) as i16 as i32) as u32;
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[31] = 0x80133878;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80138858; return;
            }
            0x80133878 => {
                cyc += 4;
                p.r[6] = 0xFFFFFFF5;
                p.r[20] = p.r[29].wrapping_add(0x000001D0);
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[19] = p.r[29].wrapping_add(0x00000070);
                cur_pc = if b_taken { 0x8013388C } else { 0x80133888 };
            }
            0x80133888 => {
                cyc += 1;
                p.r[6] = 0x0000000B;
                cur_pc = 0x8013388C;
            }
            0x8013388C => {
                cyc += 6;
                p.r[4] = p.r[20];
                p.r[5] = p.r[19];
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801338A4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x801239CC; return;
            }
            0x801338A4 => {
                cyc += 9;
                p.r[16] = p.r[29].wrapping_add(0x000001F0);
                p.r[4] = p.r[16];
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[6] = 0x0000001D;
                p.r[7] = 0x00000000;
                p.r[23] = 0x00000000;
                p.r[31] = 0x801338C8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x80137DE8; return;
            }
            0x801338C8 => {
                cyc += 4;
                p.r[4] = p.r[18];
                p.r[17] = p.r[29].wrapping_add(0x00000040);
                p.r[31] = 0x801338D8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80137E50; return;
            }
            0x801338D8 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x801338E4;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80122534; return;
            }
            0x801338E4 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x801338F0;
                p.r[5] = p.r[29].wrapping_add(0x000000A8);
                p.cycles = cyc; p.pc = 0x801224F4; return;
            }
            0x801338F0 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x801338FC;
                p.r[5] = p.r[29].wrapping_add(0x000000E0);
                p.cycles = cyc; p.pc = 0x801224F4; return;
            }
            0x801338FC => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133908;
                p.r[5] = p.r[29].wrapping_add(0x00000118);
                p.cycles = cyc; p.pc = 0x801224F4; return;
            }
            0x80133908 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133914;
                p.r[5] = p.r[29].wrapping_add(0x00000160);
                p.cycles = cyc; p.pc = 0x801224B4; return;
            }
            0x80133914 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133920;
                p.r[5] = p.r[29].wrapping_add(0x00000168);
                p.cycles = cyc; p.pc = 0x801224B4; return;
            }
            0x80133920 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8013392C;
                p.r[5] = p.r[29].wrapping_add(0x00000170);
                p.cycles = cyc; p.pc = 0x801224B4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013392c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013392C => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133938;
                p.r[5] = p.r[29].wrapping_add(0x00000178);
                p.cycles = cyc; p.pc = 0x801224B4; return;
            }
            0x80133938 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133944;
                p.r[5] = p.r[29].wrapping_add(0x00000180);
                p.cycles = cyc; p.pc = 0x801224B4; return;
            }
            0x80133944 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133950;
                p.r[5] = p.r[29].wrapping_add(0x00000188);
                p.cycles = cyc; p.pc = 0x801224B4; return;
            }
            0x80133950 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8013395C;
                p.r[5] = p.r[29].wrapping_add(0x00000190);
                p.cycles = cyc; p.pc = 0x801224B4; return;
            }
            0x8013395C => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133968;
                p.r[5] = p.r[29].wrapping_add(0x00000198);
                p.cycles = cyc; p.pc = 0x801224B4; return;
            }
            0x80133968 => {
                cyc += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80133980;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80133980 => {
                cyc += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80133998;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80133998 => {
                cyc += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801339B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801339B0 => {
                cyc += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801339C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801339C8 => {
                cyc += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801339E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801339E0 => {
                cyc += 6;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000002;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000000;
                p.r[31] = 0x801339F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801339F8 => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFFA4;
                p.r[31] = 0x80133A08;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80122750; return;
            }
            0x80133A08 => {
                cyc += 2;
                p.r[31] = 0x80133A10;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            0x80133A10 => {
                cyc += 4;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[31] = 0x80133A20;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x80133A20 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80133A40 } else { 0x80133A2C };
            }
            0x80133A2C => {
                cyc += 2;
                p.r[31] = 0x80133A34;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x80133A34 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80133A44 } else { 0x80133A40 };
            }
            0x80133A40 => {
                cyc += 1;
                p.r[23] = 0x00000001;
                cur_pc = 0x80133A44;
            }
            0x80133A44 => {
                cyc += 2;
                let b_taken = p.r[23] == 0u32;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80133A8C; return; }
                cur_pc = 0x80133A4C;
            }
            0x80133A4C => {
                cyc += 1;
                p.r[16] = p.r[29].wrapping_add(0x00000020);
                cur_pc = 0x80133A50;
            }
            0x80133A50 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80133A60;
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x80133A60 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80133A8C; return; }
                cur_pc = 0x80133A70;
            }
            0x80133A70 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = 0x00000001;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x80133A84;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80133A84 => {
                cyc += 2;
                cur_pc = 0x80133A50;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133a8c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80133A8C => {
                cyc += 4;
                p.r[16] = 0x80180000;
                p.r[16] = p.ram[0x60386];
                p.r[31] = 0x80133A9C;
                p.cycles = cyc; p.pc = 0x800D362C; return;
            }
            0x80133A9C => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3];
                cur_pc = if b_taken { 0x80133AB8 } else { 0x80133AB4 };
            }
            0x80133AB4 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x80133AB8;
            }
            0x80133AB8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[9] = p.r[2];
                p.r[2] = if (p.r[5] as i32) < (p.r[9] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80133ADC } else { 0x80133AD8 };
            }
            0x80133AD8 => {
                cyc += 1;
                p.r[9] = p.r[5];
                cur_pc = 0x80133ADC;
            }
            0x80133ADC => {
                cyc += 20;
                p.r[8] = 0x80180000;
                p.r[8] = p.ram[0x602F2];
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                p.r[5] = 0x0000001B;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000063;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[9]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80133B2C;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80133B2C => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[31] = 0x80133B3C;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x80133B3C => {
                cyc += 11;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x602F2];
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80133B68;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80133B68 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60389];
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80133B84 } else { 0x80133B80 };
            }
            0x80133B80 => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x80133B84;
            }
            0x80133B84 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[4]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80133BA8 } else { 0x80133BA4 };
            }
            0x80133BA4 => {
                cyc += 1;
                p.r[3] = p.r[16];
                cur_pc = 0x80133BA8;
            }
            0x80133BA8 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016303C;
                p.r[31] = 0x80133BC0;
                p.cycles = cyc; p.pc = 0x80122B34; return;
            }
            0x80133BC0 => {
                cyc += 4;
                p.r[4] = p.r[29].wrapping_add(0x00000118);
                p.r[5] = 0x00000002;
                p.r[31] = 0x80133BD0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137394; return;
            }
            0x80133BD0 => {
                cyc += 1;
                p.r[2] = p.r[16];
                cur_pc = 0x80133BD4;
            }
            0x80133BD4 => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80133C08 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFF818);
                p.w32(p.r[29].wrapping_add(0x000007C0), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.ram[0x60386];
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
                p.cycles = cyc; p.pc = 0x800D362C; return;
            }
            0x80133C40 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3];
                cur_pc = if b_taken { 0x80133C5C } else { 0x80133C58 };
            }
            0x80133C58 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x80133C5C;
            }
            0x80133C5C => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80133C80 } else { 0x80133C7C };
            }
            0x80133C7C => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x80133C80;
            }
            0x80133C80 => {
                cyc += 7;
                p.r[4] = 0x0000001B;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[31] = 0x80133C9C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80133C9C => {
                cyc += 2;
                p.r[31] = 0x80133CA4;
                p.cycles = cyc; p.pc = 0x800D34C0; return;
            }
            0x80133CA4 => {
                cyc += 2;
                p.r[31] = 0x80133CAC;
                p.cycles = cyc; p.pc = 0x800D34E8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133cac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80133CAC => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60389];
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80133CC8 } else { 0x80133CC4 };
            }
            0x80133CC4 => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x80133CC8;
            }
            0x80133CC8 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[4]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80133CEC } else { 0x80133CE8 };
            }
            0x80133CE8 => {
                cyc += 1;
                p.r[3] = p.r[16];
                cur_pc = 0x80133CEC;
            }
            0x80133CEC => {
                cyc += 13;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[17] = 0x80130000;
                p.r[17] = 0x8012DF84;
                p.r[5] = 0x8012DF84;
                p.r[6] = 0x8012DF84;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DE3C;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[31] = 0x80133D20;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x801222F0; return;
            }
            0x80133D20 => {
                cyc += 8;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFB50;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80133D40;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80137F34; return;
            }
            0x80133D40 => {
                cyc += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFFB8;
                p.r[6] = 0x80040000;
                p.r[31] = 0x80133D58;
                p.r[6] = 0x80048270;
                p.cycles = cyc; p.pc = 0x80121FA8; return;
            }
            0x80133D58 => {
                cyc += 6;
                p.r[19] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[19];
                p.r[5] = 0x00002329;
                p.r[6] = 0x00000001;
                p.r[31] = 0x80133D70;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x80133D70 => {
                cyc += 5;
                p.r[4] = p.r[19];
                p.r[5] = 0xFFFFF908;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133D84;
                p.r[7] = 0x00000168;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80133D84 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80133D90;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x80133D90 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80133D9C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x80133D9C => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80133DA8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x80133DA8 => {
                cyc += 6;
                p.r[20] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[20];
                p.r[5] = 0x0000232A;
                p.r[6] = 0x00000001;
                p.r[31] = 0x80133DC0;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x80133DC0 => {
                cyc += 5;
                p.r[4] = p.r[20];
                p.r[5] = 0xFFFFFDB8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133DD4;
                p.r[7] = 0x000000B0;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80133DD4 => {
                cyc += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80133DE0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x80133DE0 => {
                cyc += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80133DEC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x80133DEC => {
                cyc += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80133DF8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x80133DF8 => {
                cyc += 8;
                p.r[21] = p.r[29].wrapping_add(0x000000C0);
                p.r[4] = p.r[21];
                p.r[5] = 0x0000232B;
                p.r[6] = 0x00000001;
                p.r[17] = 0x80130000;
                p.r[17] = 0x80135088;
                p.r[31] = 0x80133E18;
                p.r[7] = 0x80135088;
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x80133E18 => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[5] = 0xFFFFF908;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133E2C;
                p.r[7] = 0xFFFFFFF8;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80133E2C => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80133E38;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x80133E38 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80133E44;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x80133E44 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80133E50;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x80133E50 => {
                cyc += 6;
                p.r[18] = p.r[29].wrapping_add(0x000000F8);
                p.r[4] = p.r[18];
                p.r[5] = 0x00002331;
                p.r[6] = 0x00000001;
                p.r[31] = 0x80133E68;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x80133E68 => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[5] = 0xFFFFFDB8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133E7C;
                p.r[7] = 0xFFFFFF40;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80133e7c(p: &mut Psx) {
    match p.pc {
            0x80133E7C => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133E88;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80133E88 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133E94;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80133E94 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80133EA0;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80133EA0 => {
                p.cycles += 7;
                p.r[22] = p.r[29].wrapping_add(0x00000130);
                p.r[4] = p.r[22];
                p.r[5] = 0x0000232C;
                p.r[7] = 0x80130000;
                p.r[7] = 0x80135844;
                p.r[31] = 0x80133EBC;
                p.r[6] = 0x00000001;
                p.pc = 0x80137F60; return;
            }
            0x80133EBC => {
                p.cycles += 5;
                p.r[4] = p.r[22];
                p.r[5] = 0xFFFFF908;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133ED0;
                p.r[7] = 0xFFFFFE88;
                p.pc = 0x80123E1C; return;
            }
            0x80133ED0 => {
                p.cycles += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x80133EDC;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80133EDC => {
                p.cycles += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x80133EE8;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80133EE8 => {
                p.cycles += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x80133EF4;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80133EF4 => {
                p.cycles += 7;
                p.r[30] = p.r[29].wrapping_add(0x00000168);
                p.r[4] = p.r[30];
                p.r[5] = 0x0000232D;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8013629C;
                p.r[31] = 0x80133F10;
                p.r[6] = 0x00000001;
                p.pc = 0x80137F60; return;
            }
            0x80133F10 => {
                p.cycles += 5;
                p.r[4] = p.r[30];
                p.r[5] = 0xFFFFFDB8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133F24;
                p.r[7] = 0xFFFFFDD0;
                p.pc = 0x80123E1C; return;
            }
            0x80133F24 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80133F30;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80133F30 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80133F3C;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80133F3C => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80133F48;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80133F48 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000001A0);
                p.w32(p.r[29].wrapping_add(0x00000698), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[5] = 0x0000232E;
                p.r[31] = 0x80133F60;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80133F60 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[5] = 0xFFFFFEC0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133F74;
                p.r[7] = 0x00000168;
                p.pc = 0x80123E1C; return;
            }
            0x80133F74 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x80133F80;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80133F80 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x80133F8C;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80133F8C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x80133F98;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80133F98 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000001D8);
                p.w32(p.r[29].wrapping_add(0x000006A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[5] = 0x0000232F;
                p.r[31] = 0x80133FB0;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80133FB0 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[5] = 0xFFFFFEC0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80133FC4;
                p.r[7] = 0x000000B0;
                p.pc = 0x80123E1C; return;
            }
            0x80133FC4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80133FD0;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80133FD0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80133FDC;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80133FDC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80133FE8;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80133FE8 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000210);
                p.w32(p.r[29].wrapping_add(0x000006A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[5] = 0x00002330;
                p.r[31] = 0x80134000;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

