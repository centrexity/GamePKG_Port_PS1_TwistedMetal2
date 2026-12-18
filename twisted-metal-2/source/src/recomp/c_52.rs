// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80135014 {
        if v_pc >= 0x80134000 && v_pc <= 0x80134228 { f_80134000(p); return; }
        if v_pc >= 0x80134248 && v_pc <= 0x801344F0 { f_80134248(p); return; }
        if v_pc >= 0x801344FC && v_pc <= 0x80134700 { f_801344fc(p); return; }
        if v_pc >= 0x8013471C && v_pc <= 0x80134988 { f_8013471c(p); return; }
        if v_pc >= 0x801349A4 && v_pc <= 0x80134C04 { f_801349a4(p); return; }
        if v_pc >= 0x80134C20 && v_pc <= 0x80134E90 { f_80134c20(p); return; }
        if v_pc >= 0x80134EA8 && v_pc <= 0x8013500C { f_80134ea8(p); return; }
    } else {
        if v_pc >= 0x80135014 && v_pc <= 0x801351E4 { f_80135014(p); return; }
        if v_pc >= 0x80135200 && v_pc <= 0x8013542C { f_80135200(p); return; }
        if v_pc >= 0x80135438 && v_pc <= 0x80135664 { f_80135438(p); return; }
        if v_pc >= 0x80135680 && v_pc <= 0x801357FC { f_80135680(p); return; }
        if v_pc >= 0x8013580C && v_pc <= 0x801359DC { f_8013580c(p); return; }
        if v_pc >= 0x801359F4 && v_pc <= 0x80135BC0 { f_801359f4(p); return; }
        if v_pc >= 0x80135BE0 && v_pc <= 0x80135DD4 { f_80135be0(p); return; }
        if v_pc >= 0x80135DEC && v_pc <= 0x80135FF4 { f_80135dec(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80134000(p: &mut Psx) {
    match p.pc {
            0x80134000 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[5] = 0xFFFFFEC0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80134014;
                p.r[7] = 0xFFFFFFF8;
                p.pc = 0x80123E1C; return;
            }
            0x80134014 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x80134020;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80134020 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x8013402C;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x8013402C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x80134038;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80134038 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000248);
                p.w32(p.r[29].wrapping_add(0x000006B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[5] = 0x00002332;
                p.r[31] = 0x80134050;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80134050 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[5] = 0xFFFFFEC0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80134064;
                p.r[7] = 0xFFFFFF40;
                p.pc = 0x80123E1C; return;
            }
            0x80134064 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x80134070;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80134070 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x8013407C;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x8013407C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x80134088;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80134088 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000280);
                p.w32(p.r[29].wrapping_add(0x000006B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B8));
                p.r[31] = 0x8013409C;
                p.r[5] = p.r[16];
                p.pc = 0x80137B8C; return;
            }
            0x8013409C => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000290);
                p.w32(p.r[29].wrapping_add(0x000006C0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006C0));
                p.r[31] = 0x801340B0;
                p.r[5] = p.r[16];
                p.pc = 0x80137B34; return;
            }
            0x801340B0 => {
                p.cycles += 6;
                p.r[23] = p.r[29].wrapping_add(0x000002A0);
                p.r[4] = p.r[23];
                p.r[5] = p.r[16];
                p.r[6] = 0x00000000;
                p.r[31] = 0x801340C8;
                p.r[7] = 0x000007D0;
                p.pc = 0x80123828; return;
            }
            0x801340C8 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x000002B8);
                p.w32(p.r[29].wrapping_add(0x000006C8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = p.r[16];
                p.r[6] = 0x00000002;
                p.r[31] = 0x801340E4;
                p.r[7] = 0x000007D0;
                p.pc = 0x80123828; return;
            }
            0x801340E4 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002D0);
                p.w32(p.r[29].wrapping_add(0x000006D0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = p.r[16];
                p.r[31] = 0x801340FC;
                p.r[6] = 0x00000000;
                p.pc = 0x80123870; return;
            }
            0x801340FC => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002E8);
                p.w32(p.r[29].wrapping_add(0x000006D8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = p.r[16];
                p.r[31] = 0x80134114;
                p.r[6] = 0x00000001;
                p.pc = 0x80123870; return;
            }
            0x80134114 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000300);
                p.w32(p.r[29].wrapping_add(0x000006E0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006E0));
                p.r[5] = p.r[16];
                p.r[31] = 0x8013412C;
                p.r[6] = 0x00000002;
                p.pc = 0x80123870; return;
            }
            0x8013412C => {
                p.cycles += 10;
                p.r[8] = p.r[29].wrapping_add(0x00000318);
                p.w32(p.r[29].wrapping_add(0x000006E8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[5] = p.r[19];
                p.r[6] = 0x00000028;
                p.r[7] = 0x00000000;
                p.r[17] = 0x0000000F;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80134154;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20; return;
            }
            0x80134154 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000338);
                p.w32(p.r[29].wrapping_add(0x000006F0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006F0));
                p.r[5] = p.r[20];
                p.r[6] = 0xFFFFFFD8;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80134178;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20; return;
            }
            0x80134178 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000358);
                p.w32(p.r[29].wrapping_add(0x000006F8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = p.r[21];
                p.r[6] = 0x00000028;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013419C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20; return;
            }
            0x8013419C => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000378);
                p.w32(p.r[29].wrapping_add(0x00000700), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000700));
                p.r[5] = p.r[18];
                p.r[6] = 0xFFFFFFD8;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801341C0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20; return;
            }
            0x801341C0 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000398);
                p.w32(p.r[29].wrapping_add(0x00000708), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000708));
                p.r[5] = p.r[22];
                p.r[6] = 0x00000028;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801341E4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20; return;
            }
            0x801341E4 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000003B8);
                p.w32(p.r[29].wrapping_add(0x00000710), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000710));
                p.r[5] = p.r[30];
                p.r[6] = 0xFFFFFFD8;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80134208;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20; return;
            }
            0x80134208 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003D8);
                p.w32(p.r[29].wrapping_add(0x00000718), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[5] = p.r[19];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134228;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134228 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000003F8);
                p.w32(p.r[29].wrapping_add(0x00000720), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000720));
                p.r[5] = p.r[19];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80134248;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80134248(p: &mut Psx) {
    match p.pc {
            0x80134248 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x00000728), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000728));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134268;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134268 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000438);
                p.w32(p.r[29].wrapping_add(0x00000730), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80134288;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134288 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000458);
                p.w32(p.r[29].wrapping_add(0x00000738), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = p.r[20];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801342A8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801342A8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000478);
                p.w32(p.r[29].wrapping_add(0x00000740), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = p.r[20];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x801342C8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801342C8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000498);
                p.w32(p.r[29].wrapping_add(0x00000748), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801342E8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801342E8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000004B8);
                p.w32(p.r[29].wrapping_add(0x00000750), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80134308;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134308 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000004D8);
                p.w32(p.r[29].wrapping_add(0x00000758), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = p.r[21];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134328;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134328 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000004F8);
                p.w32(p.r[29].wrapping_add(0x00000760), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = p.r[21];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80134348;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134348 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000518);
                p.w32(p.r[29].wrapping_add(0x00000768), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134368;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134368 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000538);
                p.w32(p.r[29].wrapping_add(0x00000770), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80134388;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134388 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000558);
                p.w32(p.r[29].wrapping_add(0x00000778), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801343A8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801343A8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000578);
                p.w32(p.r[29].wrapping_add(0x00000780), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x801343C8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801343C8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000598);
                p.w32(p.r[29].wrapping_add(0x00000788), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801343E8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801343E8 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000005B8);
                p.w32(p.r[29].wrapping_add(0x00000790), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80134408;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134408 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000005D8);
                p.w32(p.r[29].wrapping_add(0x00000798), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = p.r[22];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134428;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134428 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x000005F8);
                p.w32(p.r[29].wrapping_add(0x000007A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = p.r[22];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80134448;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134448 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000618);
                p.w32(p.r[29].wrapping_add(0x000007A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = p.r[30];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134468;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134468 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000638);
                p.w32(p.r[29].wrapping_add(0x000007B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = p.r[30];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80134488;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80134488 => {
                p.cycles += 8;
                p.r[17] = p.r[29].wrapping_add(0x00000658);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[17];
                p.r[6] = 0x0000001C;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801344A8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x801344A8 => {
                p.cycles += 9;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[8] = p.r[29].wrapping_add(0x00000678);
                p.w32(p.r[29].wrapping_add(0x000007B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[6] = 0x0000001D;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801344CC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x801344CC => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801344D8;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50; return;
            }
            0x801344D8 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801344E4;
                p.r[5] = p.r[19];
                p.pc = 0x80122534; return;
            }
            0x801344E4 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x801344F0;
                p.r[4] = p.r[16];
                p.pc = 0x801224F4; return;
            }
            0x801344F0 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x801344FC;
                p.r[5] = p.r[20];
                p.pc = 0x80122534; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801344fc(p: &mut Psx) {
    match p.pc {
            0x801344FC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80134508;
                p.r[4] = p.r[16];
                p.pc = 0x801224F4; return;
            }
            0x80134508 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80134514;
                p.r[5] = p.r[21];
                p.pc = 0x80122534; return;
            }
            0x80134514 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x80134520;
                p.r[4] = p.r[16];
                p.pc = 0x801224F4; return;
            }
            0x80134520 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8013452C;
                p.r[5] = p.r[18];
                p.pc = 0x80122534; return;
            }
            0x8013452C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x80134538;
                p.r[4] = p.r[16];
                p.pc = 0x801224F4; return;
            }
            0x80134538 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80134544;
                p.r[5] = p.r[22];
                p.pc = 0x80122534; return;
            }
            0x80134544 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80134550;
                p.r[5] = p.r[30];
                p.pc = 0x80122534; return;
            }
            0x80134550 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134568;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80134568 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C0));
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134584;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134584 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013459C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x8013459C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006B8));
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801345B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801345B8 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801345D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801345D4 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801345EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x801345EC => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134608;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134608 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134624;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134624 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134640;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134640 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134658;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134658 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134674;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134674 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006E0));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134690;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134690 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801346AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801346AC => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F0));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801346C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801346C8 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006F8));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801346E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801346E4 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000700));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134700;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134700 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000708));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013471C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8013471c(p: &mut Psx) {
    match p.pc {
            0x8013471C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000710));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134738;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134738 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134750;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80134750 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013476C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x8013476C => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006E8));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134784;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134784 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000720));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801347A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801347A0 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801347BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801347BC => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000720));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801347D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801347D8 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801347F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801347F4 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000009;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013480C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x8013480C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0x00000009;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134828;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134828 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134840;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80134840 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000728));
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013485C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x8013485C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134878;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134878 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134894;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134894 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801348B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801348B0 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801348CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801348CC => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000009;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801348E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x801348E4 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0x00000009;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134900;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134900 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134918;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80134918 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134934;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134934 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134950;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134950 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013496C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x8013496C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134988;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134988 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801349A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801349a4(p: &mut Psx) {
    match p.pc {
            0x801349A4 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000008;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000001;
                p.r[31] = 0x801349BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x801349BC => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000000;
                p.r[31] = 0x801349D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801349D8 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000009;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801349F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x801349F0 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x00000009;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134A0C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134A0C => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134A24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80134A24 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134A40;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134A40 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134A5C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134A5C => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000003;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134A74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134A74 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134A90;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134A90 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134AAC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134AAC => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134AC4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134AC4 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134AE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134AE0 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134AFC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134AFC => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134B18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134B18 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134B34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134B34 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000007;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134B4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134B4C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134B68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134B68 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134B84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134B84 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134BA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134BA0 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134BB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134BB8 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000009;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134BD0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80134BD0 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = 0x00000009;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134BEC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134BEC => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134C04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80134C04 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134C20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80134c20(p: &mut Psx) {
    match p.pc {
            0x80134C20 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134C3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134C3C => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000003;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134C54;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134C54 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134C70;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134C70 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134C8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134C8C => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134CA4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134CA4 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134CC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134CC0 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134CDC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134CDC => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134CF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134CF8 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000007;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134D10;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134D10 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134D2C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134D2C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134D48;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134D48 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134D64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134D64 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134D80;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134D80 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000003;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134D98;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134D98 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134DB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134DB4 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134DD0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134DD0 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134DE8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80134DE8 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134E04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134E04 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134E20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134E20 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134E3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134E3C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134E58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134E58 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000718));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134E74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134E74 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134E90;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80134E90 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000003;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134EA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80134ea8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80134EA8 => {
                cyc += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134EC4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80134EC4 => {
                cyc += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134EE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80134EE0 => {
                cyc += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000001;
                p.r[31] = 0x80134EF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80134EF8 => {
                cyc += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D0));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[30];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80134F14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80134F14 => {
                cyc += 7;
                p.r[4] = p.r[16];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134F30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80134F30 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000006C8));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000006D8));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80134F4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80134F4C => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFFCC;
                p.r[31] = 0x80134F5C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80122750; return;
            }
            0x80134F5C => {
                cyc += 2;
                p.r[31] = 0x80134F64;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            0x80134F64 => {
                cyc += 4;
                p.r[17] = 0x80160000;
                p.r[17] = 0x8016475C;
                p.r[31] = 0x80134F74;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x801377D8; return;
            }
            0x80134F74 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000698));
                p.r[31] = 0x80134F80;
                p.r[5] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80134F80 => {
                cyc += 2;
                p.r[31] = 0x80134F88;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801377C0; return;
            }
            0x80134F88 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A0));
                p.r[31] = 0x80134F94;
                p.r[5] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80134F94 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80134FA0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80137798; return;
            }
            0x80134FA0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006A8));
                p.r[31] = 0x80134FAC;
                p.r[5] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80134FAC => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80134FB8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80137798; return;
            }
            0x80134FB8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000006B0));
                p.r[31] = 0x80134FC4;
                p.r[5] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80134FC4 => {
                cyc += 2;
                p.r[31] = 0x80134FCC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80122B34; return;
            }
            0x80134FCC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80134FD8;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x80134FD8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[21];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80134FEC } else { 0x80134FE0 };
            }
            0x80134FE0 => {
                cyc += 3;
                p.w8(p.r[28].wrapping_add(0x00000348), 0u32 as u8);
                cur_pc = 0x80134FF0;
            }
            0x80134FEC => {
                cyc += 1;
                p.w8(p.r[28].wrapping_add(0x00000348), p.r[2] as u8);
                cur_pc = 0x80134FF0;
            }
            0x80134FF0 => {
                cyc += 2;
                p.r[31] = 0x80134FF8;
                p.r[4] = p.r[29].wrapping_add(0x000001A0);
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80134FF8 => {
                cyc += 5;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x8013500C;
                p.r[5] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x801377E4; return;
            }
            0x8013500C => {
                cyc += 2;
                p.r[31] = 0x80135014;
                p.r[4] = p.r[29].wrapping_add(0x000001D8);
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80135014(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80135014 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80135020;
                p.r[5] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x801377CC; return;
            }
            0x80135020 => {
                cyc += 2;
                p.r[31] = 0x80135028;
                p.r[4] = p.r[29].wrapping_add(0x00000210);
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80135028 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[31] = 0x80135038;
                p.r[6] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x801377AC; return;
            }
            0x80135038 => {
                cyc += 2;
                p.r[31] = 0x80135040;
                p.r[4] = p.r[29].wrapping_add(0x00000248);
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80135040 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000001;
                p.r[31] = 0x80135050;
                p.r[6] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x801377AC; return;
            }
            0x80135050 => {
                cyc += 14;
                p.r[2] = p.r[17];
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80135088 => {
                cyc += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFBF8);
                p.w32(p.r[29].wrapping_add(0x000003E0), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[5] = 0x80130000;
                p.r[5] = 0x8012DF84;
                p.r[6] = 0x80130000;
                p.r[6] = 0x80133C08;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DE3C;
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
                p.cycles = cyc; p.pc = 0x801222F0; return;
            }
            0x801350E0 => {
                cyc += 8;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFB50;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80135100;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80137F34; return;
            }
            0x80135100 => {
                cyc += 5;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80135114;
                p.cycles = cyc; p.pc = 0x80137798; return;
            }
            0x80135114 => {
                cyc += 4;
                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80135168 } else { 0x80135124 };
            }
            0x80135124 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8013513C } else { 0x8013512C };
            }
            0x8013512C => {
                cyc += 2;
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80135158 } else { 0x80135134 };
            }
            0x80135134 => {
                cyc += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                cur_pc = 0x80135194;
            }
            0x8013513C => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80135178 } else { 0x80135148 };
            }
            0x80135148 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80135188 } else { 0x80135150 };
            }
            0x80135150 => {
                cyc += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                cur_pc = 0x80135194;
            }
            0x80135158 => {
                cyc += 4;
                p.r[17] = 0x800D0000;
                p.r[17] = 0x800CFFE0;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                cur_pc = 0x80135194;
            }
            0x80135168 => {
                cyc += 4;
                p.r[17] = 0x800D0000;
                p.r[17] = 0x800CFFF8;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                cur_pc = 0x80135194;
            }
            0x80135178 => {
                cyc += 4;
                p.r[17] = 0x800D0000;
                p.r[17] = 0x800D0010;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                cur_pc = 0x80135194;
            }
            0x80135188 => {
                cyc += 3;
                p.r[17] = 0x800D0000;
                p.r[17] = 0x800D0028;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                cur_pc = 0x80135194;
            }
            0x80135194 => {
                cyc += 4;
                p.r[5] = p.r[17];
                p.r[6] = 0x80040000;
                p.r[31] = 0x801351A4;
                p.r[6] = 0x80048270;
                p.cycles = cyc; p.pc = 0x80121FA8; return;
            }
            0x801351A4 => {
                cyc += 9;
                p.r[8] = p.r[29].wrapping_add(0x00000050);
                p.w32(p.r[29].wrapping_add(0x00000380), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000380));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[16] = 0x80130000;
                p.r[16] = 0x80133C08;
                p.r[31] = 0x801351C8;
                p.r[7] = 0x80133C08;
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x801351C8 => {
                cyc += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000088);
                p.w32(p.r[29].wrapping_add(0x00000388), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000388));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801351E4;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x801351E4 => {
                cyc += 7;
                p.r[8] = p.r[29].wrapping_add(0x000000C0);
                p.w32(p.r[29].wrapping_add(0x00000390), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000390));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80135200;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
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
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013521C;
                p.r[7] = p.r[16];
                p.pc = 0x80137F60; return;
            }
            0x8013521C => {
                p.cycles += 5;
                p.r[19] = p.r[29].wrapping_add(0x00000130);
                p.r[4] = p.r[19];
                p.r[5] = 0x0000232C;
                p.r[31] = 0x80135230;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80135230 => {
                p.cycles += 5;
                p.r[4] = p.r[19];
                p.r[5] = 0xFFFFFE60;
                p.r[6] = 0xFFFFFE70;
                p.r[31] = 0x80135244;
                p.r[7] = 0x00000028;
                p.pc = 0x80123E1C; return;
            }
            0x80135244 => {
                p.cycles += 5;
                p.r[17] = p.r[29].wrapping_add(0x00000168);
                p.r[4] = p.r[17];
                p.r[5] = 0x0000232C;
                p.r[31] = 0x80135258;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80135258 => {
                p.cycles += 5;
                p.r[4] = p.r[17];
                p.r[5] = 0x000001A0;
                p.r[6] = 0xFFFFFE70;
                p.r[31] = 0x8013526C;
                p.r[7] = 0x00000028;
                p.pc = 0x80123E1C; return;
            }
            0x8013526C => {
                p.cycles += 5;
                p.r[4] = p.r[17];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80135280;
                p.r[7] = 0x00000800;
                p.pc = 0x80123E08; return;
            }
            0x80135280 => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000001A0);
                p.w32(p.r[29].wrapping_add(0x000003A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003A0));
                p.r[30] = 0x80160000;
                p.r[30] = 0x8016303C;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CFFE0;
                p.r[31] = 0x801352A4;
                p.r[5] = 0x8016303C;
                p.pc = 0x80137C04; return;
            }
            0x801352A4 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x000001D8);
                p.w32(p.r[29].wrapping_add(0x000003A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003A8));
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CFFF8;
                p.r[31] = 0x801352C0;
                p.r[5] = p.r[30];
                p.pc = 0x80137C04; return;
            }
            0x801352C0 => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000210);
                p.w32(p.r[29].wrapping_add(0x000003B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003B0));
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800D0010;
                p.r[31] = 0x801352DC;
                p.r[5] = p.r[30];
                p.pc = 0x80137C04; return;
            }
            0x801352DC => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000248);
                p.w32(p.r[29].wrapping_add(0x000003B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003B8));
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800D0028;
                p.r[31] = 0x801352F8;
                p.r[5] = p.r[30];
                p.pc = 0x80137C04; return;
            }
            0x801352F8 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000280);
                p.w32(p.r[29].wrapping_add(0x000003C0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003C0));
                p.r[31] = 0x8013530C;
                p.r[5] = p.r[30];
                p.pc = 0x80137B8C; return;
            }
            0x8013530C => {
                p.cycles += 4;
                p.r[22] = p.r[29].wrapping_add(0x00000290);
                p.r[4] = p.r[22];
                p.r[31] = 0x8013531C;
                p.r[5] = p.r[30];
                p.pc = 0x80137B34; return;
            }
            0x8013531C => {
                p.cycles += 8;
                p.r[18] = p.r[29].wrapping_add(0x000002A0);
                p.r[6] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[4] = p.r[18];
                p.r[5] = p.r[30];
                p.r[7] = 0x000007D0;
                p.r[6] = if 0u32 < p.r[6] { 1 } else { 0 };
                p.r[31] = 0x8013533C;
                p.r[6] = p.r[6] << 1;
                p.pc = 0x80123828; return;
            }
            0x8013533C => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002B8);
                p.w32(p.r[29].wrapping_add(0x000003C8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003C8));
                p.r[5] = p.r[30];
                p.r[31] = 0x80135354;
                p.r[6] = 0x00000000;
                p.pc = 0x80123870; return;
            }
            0x80135354 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002D0);
                p.w32(p.r[29].wrapping_add(0x000003D0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003D0));
                p.r[5] = p.r[30];
                p.r[31] = 0x8013536C;
                p.r[6] = 0x00000001;
                p.pc = 0x80123870; return;
            }
            0x8013536C => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000002E8);
                p.w32(p.r[29].wrapping_add(0x000003D8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000003D8));
                p.r[5] = p.r[30];
                p.r[31] = 0x80135384;
                p.r[6] = 0x00000002;
                p.pc = 0x80123870; return;
            }
            0x80135384 => {
                p.cycles += 9;
                p.r[23] = p.r[29].wrapping_add(0x00000300);
                p.r[4] = p.r[23];
                p.r[5] = p.r[19];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000200;
                p.r[16] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801353A8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x801353A8 => {
                p.cycles += 8;
                p.r[21] = p.r[29].wrapping_add(0x00000320);
                p.r[4] = p.r[21];
                p.r[5] = p.r[17];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000200;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801353C8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x801353C8 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000340);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[16];
                p.r[6] = 0x0000001C;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801353E8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x801353E8 => {
                p.cycles += 8;
                p.r[20] = p.r[29].wrapping_add(0x00000360);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[20];
                p.r[6] = 0x0000001D;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135408;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x80135408 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135414;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50; return;
            }
            0x80135414 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000380));
                p.r[31] = 0x80135420;
                p.r[4] = p.r[30];
                p.pc = 0x80122534; return;
            }
            0x80135420 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000388));
                p.r[31] = 0x8013542C;
                p.r[4] = p.r[30];
                p.pc = 0x80122534; return;
            }
            0x8013542C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000390));
                p.r[31] = 0x80135438;
                p.r[4] = p.r[30];
                p.pc = 0x80122534; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135438(p: &mut Psx) {
    match p.pc {
            0x80135438 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000398));
                p.r[31] = 0x80135444;
                p.r[4] = p.r[30];
                p.pc = 0x80122534; return;
            }
            0x80135444 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135450;
                p.r[5] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x80135450 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x8013545C;
                p.r[5] = p.r[17];
                p.pc = 0x801224F4; return;
            }
            0x8013545C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135474;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574; return;
            }
            0x80135474 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013548C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x8013548C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801354A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x801354A4 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801354BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574; return;
            }
            0x801354BC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000380));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003B8));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801354D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801354D8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000388));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003A0));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801354F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801354F4 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000390));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003A8));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135510;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135510 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000398));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003B0));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013552C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x8013552C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135544;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x80135544 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013555C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574; return;
            }
            0x8013555C => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003C0));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135578;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135578 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000380));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003A8));
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000A;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135594;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135594 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000388));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003B0));
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000A;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801355B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801355B0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000390));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003B8));
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000A;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801355CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801355CC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000398));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003A0));
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000A;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801355E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x801355E8 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135600;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x80135600 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80135618;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574; return;
            }
            0x80135618 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003C8));
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135634;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135634 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013564C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x8013564C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80135664;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.pc = 0x80122574; return;
            }
            0x80135664 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003C8));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135680;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135680(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80135680 => {
                cyc += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135698;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80135698 => {
                cyc += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801356B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801356B0 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003D0));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801356CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801356CC => {
                cyc += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801356E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801356E4 => {
                cyc += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801356FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[18]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801356FC => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003D8));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135718;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80135718 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000003D0));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135734;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80135734 => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0040;
                p.r[31] = 0x80135744;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80122750; return;
            }
            0x80135744 => {
                cyc += 2;
                p.r[31] = 0x8013574C;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            0x8013574C => {
                cyc += 5;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[31] = 0x80135760;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x80137798; return;
            }
            0x80135760 => {
                cyc += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x8013576C;
                p.r[5] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x80137F10; return;
            }
            0x8013576C => {
                cyc += 2;
                p.r[31] = 0x80135774;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80122B34; return;
            }
            0x80135774 => {
                cyc += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135780;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x80135780 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000380));
                                let b_taken = p.r[2] != p.r[8];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x8013579C } else { 0x80135790 };
            }
            0x80135790 => {
                cyc += 3;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[31] = 0x8013579C;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801377AC; return;
            }
            0x8013579C => {
                cyc += 2;
                p.r[31] = 0x801357A4;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x801357A4 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000388));
                                let b_taken = p.r[2] != p.r[8];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x801357C0 } else { 0x801357B4 };
            }
            0x801357B4 => {
                cyc += 3;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[31] = 0x801357C0;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x801377AC; return;
            }
            0x801357C0 => {
                cyc += 2;
                p.r[31] = 0x801357C8;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x801357C8 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000390));
                                let b_taken = p.r[2] != p.r[8];
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x801357E4 } else { 0x801357D8 };
            }
            0x801357D8 => {
                cyc += 3;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[31] = 0x801357E4;
                p.r[6] = 0x00000002;
                p.cycles = cyc; p.pc = 0x801377AC; return;
            }
            0x801357E4 => {
                cyc += 2;
                p.r[31] = 0x801357EC;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x801357EC => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000398));
                                let b_taken = p.r[2] != p.r[8];
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80135810; return; }
                cur_pc = 0x801357FC;
            }
            0x801357FC => {
                cyc += 4;
                p.r[5] = p.r8(p.r[28].wrapping_add(0x00000348)) as u32;
                p.r[4] = p.r[16];
                p.r[31] = 0x8013580C;
                p.r[6] = 0x00000003;
                p.cycles = cyc; p.pc = 0x801377AC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8013580c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8013580C => {
                cyc += 1;
                p.r[2] = p.r[17];
                cur_pc = 0x80135810;
            }
            0x80135810 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000404));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000400));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000003FC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000003F8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000003F4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000003F0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000003EC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000003E8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000003E4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000003E0));
                p.r[29] = p.r[29].wrapping_add(0x00000408);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80135844 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFF818);
                p.r[4] = 0x0000001B;
                p.w32(p.r[29].wrapping_add(0x000007E4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000007E0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x000007DC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000007D8), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x000007D4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000007D0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x000007CC), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x000007C8), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x000007C4), p.r[17]);
                p.r[31] = 0x80135878;
                p.w32(p.r[29].wrapping_add(0x000007C0), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D3464; return;
            }
            0x80135878 => {
                cyc += 2;
                p.r[31] = 0x80135880;
                p.cycles = cyc; p.pc = 0x800D34C0; return;
            }
            0x80135880 => {
                cyc += 2;
                p.r[31] = 0x80135888;
                p.cycles = cyc; p.pc = 0x800D34E8; return;
            }
            0x80135888 => {
                cyc += 12;
                p.r[30] = 0x80160000;
                p.r[30] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[5] = 0x80130000;
                p.r[5] = 0x8012DF84;
                p.r[16] = 0x80130000;
                p.r[16] = 0x80133C08;
                p.r[6] = 0x80133C08;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DE3C;
                p.r[31] = 0x801358B8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x801222F0; return;
            }
            0x801358B8 => {
                cyc += 8;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFB50;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x801358D8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80137F34; return;
            }
            0x801358D8 => {
                cyc += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0050;
                p.r[6] = 0x80040000;
                p.r[31] = 0x801358F0;
                p.r[6] = 0x80048270;
                p.cycles = cyc; p.pc = 0x80121FA8; return;
            }
            0x801358F0 => {
                cyc += 6;
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[18];
                p.r[5] = 0x00002329;
                p.r[6] = 0x00000001;
                p.r[31] = 0x80135908;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x80135908 => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[5] = 0xFFFFF908;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013591C;
                p.r[7] = 0x00000168;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x8013591C => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80135928;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x80135928 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80135934;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x80135934 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80135940;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x80135940 => {
                cyc += 5;
                p.r[21] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[21];
                p.r[5] = 0x0000232D;
                p.r[31] = 0x80135954;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x80135954 => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[5] = 0xFFFFFFB0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80135968;
                p.r[7] = 0x00000168;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80135968 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80135974;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x80135974 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80135980;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x80135980 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x8013598C;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x8013598C => {
                cyc += 6;
                p.r[8] = p.r[29].wrapping_add(0x000000C0);
                p.w32(p.r[29].wrapping_add(0x00000738), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0x0000232E;
                p.r[31] = 0x801359A4;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012D844; return;
            }
            0x801359A4 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0xFFFFFFB0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801359B8;
                p.r[7] = 0x00000168;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x801359B8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x801359C4;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x801359C4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x801359D0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x801359D0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x801359DC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x801359DC => {
                cyc += 6;
                p.r[17] = p.r[29].wrapping_add(0x000002D8);
                p.r[4] = p.r[17];
                p.r[5] = 0x0000232A;
                p.r[6] = 0x00000001;
                p.r[31] = 0x801359F4;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801359f4(p: &mut Psx) {
    match p.pc {
            0x801359F4 => {
                p.cycles += 5;
                p.r[4] = p.r[17];
                p.r[5] = 0xFFFFFDB8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80135A08;
                p.r[7] = 0x000000B0;
                p.pc = 0x80123E1C; return;
            }
            0x80135A08 => {
                p.cycles += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80135A14;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80135A14 => {
                p.cycles += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80135A20;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80135A20 => {
                p.cycles += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80135A2C;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80135A2C => {
                p.cycles += 5;
                p.r[19] = p.r[29].wrapping_add(0x00000310);
                p.r[4] = p.r[19];
                p.r[5] = 0x0000232D;
                p.r[31] = 0x80135A40;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80135A40 => {
                p.cycles += 5;
                p.r[4] = p.r[19];
                p.r[5] = 0xFFFFFFB0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80135A54;
                p.r[7] = 0x000000B0;
                p.pc = 0x80123E1C; return;
            }
            0x80135A54 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80135A60;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80135A60 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80135A6C;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80135A6C => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80135A78;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80135A78 => {
                p.cycles += 5;
                p.r[23] = p.r[29].wrapping_add(0x00000348);
                p.r[4] = p.r[23];
                p.r[5] = 0x0000232E;
                p.r[31] = 0x80135A8C;
                p.r[6] = 0x00000001;
                p.pc = 0x8012D844; return;
            }
            0x80135A8C => {
                p.cycles += 5;
                p.r[4] = p.r[23];
                p.r[5] = 0xFFFFFFB0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80135AA0;
                p.r[7] = 0x000000B0;
                p.pc = 0x80123E1C; return;
            }
            0x80135AA0 => {
                p.cycles += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x80135AAC;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80135AAC => {
                p.cycles += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x80135AB8;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80135AB8 => {
                p.cycles += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x80135AC4;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80135AC4 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000560);
                p.w32(p.r[29].wrapping_add(0x00000740), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x80135AD8;
                p.r[5] = p.r[30];
                p.pc = 0x80137B8C; return;
            }
            0x80135AD8 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x00000570);
                p.w32(p.r[29].wrapping_add(0x00000748), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[31] = 0x80135AEC;
                p.r[5] = p.r[30];
                p.pc = 0x80137B34; return;
            }
            0x80135AEC => {
                p.cycles += 7;
                p.r[8] = p.r[29].wrapping_add(0x00000580);
                p.w32(p.r[29].wrapping_add(0x00000750), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = p.r[30];
                p.r[6] = 0x00000000;
                p.r[31] = 0x80135B08;
                p.r[7] = 0x000007D0;
                p.pc = 0x80123828; return;
            }
            0x80135B08 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000598);
                p.w32(p.r[29].wrapping_add(0x00000758), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = p.r[30];
                p.r[31] = 0x80135B20;
                p.r[6] = 0x00000001;
                p.pc = 0x80123870; return;
            }
            0x80135B20 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000005B0);
                p.w32(p.r[29].wrapping_add(0x00000760), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = p.r[30];
                p.r[31] = 0x80135B38;
                p.r[6] = 0x00000002;
                p.pc = 0x80123870; return;
            }
            0x80135B38 => {
                p.cycles += 9;
                p.r[22] = p.r[29].wrapping_add(0x000005C8);
                p.r[4] = p.r[22];
                p.r[5] = p.r[18];
                p.r[6] = 0x00000028;
                p.r[7] = 0x00000000;
                p.r[16] = 0x0000000F;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80135B5C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80135B5C => {
                p.cycles += 9;
                p.r[8] = p.r[29].wrapping_add(0x000005E8);
                p.w32(p.r[29].wrapping_add(0x00000768), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = p.r[17];
                p.r[6] = 0xFFFFFFD8;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80135B80;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80135B80 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000608);
                p.w32(p.r[29].wrapping_add(0x00000770), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80135BA0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80135BA0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000628);
                p.w32(p.r[29].wrapping_add(0x00000778), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80135BC0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80135BC0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000648);
                p.w32(p.r[29].wrapping_add(0x00000780), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = p.r[17];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80135BE0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135be0(p: &mut Psx) {
    match p.pc {
            0x80135BE0 => {
                p.cycles += 8;
                p.r[8] = p.r[29].wrapping_add(0x00000668);
                p.w32(p.r[29].wrapping_add(0x00000788), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = p.r[17];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80135C00;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80135C00 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000688);
                p.w32(p.r[29].wrapping_add(0x00000790), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80135C18;
                p.pc = 0x801375CC; return;
            }
            0x80135C18 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x00000698);
                p.w32(p.r[29].wrapping_add(0x00000798), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80135C30;
                p.pc = 0x80137528; return;
            }
            0x80135C30 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x000006A8);
                p.w32(p.r[29].wrapping_add(0x000007A0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[31] = 0x80135C44;
                p.r[5] = p.r[23];
                p.pc = 0x801375CC; return;
            }
            0x80135C44 => {
                p.cycles += 5;
                p.r[8] = p.r[29].wrapping_add(0x000006B8);
                p.w32(p.r[29].wrapping_add(0x000007A8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[31] = 0x80135C58;
                p.r[5] = p.r[23];
                p.pc = 0x80137528; return;
            }
            0x80135C58 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000006C8);
                p.w32(p.r[29].wrapping_add(0x000007B0), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80135C70;
                p.r[6] = 0x00000001;
                p.pc = 0x80137200; return;
            }
            0x80135C70 => {
                p.cycles += 6;
                p.r[8] = p.r[29].wrapping_add(0x000006E0);
                p.w32(p.r[29].wrapping_add(0x000007B8), p.r[8]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = p.r[23];
                p.r[31] = 0x80135C88;
                p.r[6] = 0x00000000;
                p.pc = 0x80137200; return;
            }
            0x80135C88 => {
                p.cycles += 8;
                p.r[20] = p.r[29].wrapping_add(0x000006F8);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[20];
                p.r[6] = 0x0000001C;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135CA8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x80135CA8 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000718);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[16];
                p.r[6] = 0x0000001D;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135CC8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x80135CC8 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135CD4;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50; return;
            }
            0x80135CD4 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135CE0;
                p.r[5] = p.r[18];
                p.pc = 0x80122534; return;
            }
            0x80135CE0 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135CEC;
                p.r[5] = p.r[21];
                p.pc = 0x801224F4; return;
            }
            0x80135CEC => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80135CF8;
                p.r[4] = p.r[30];
                p.pc = 0x801224F4; return;
            }
            0x80135CF8 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135D04;
                p.r[5] = p.r[17];
                p.pc = 0x80122534; return;
            }
            0x80135D04 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135D10;
                p.r[5] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x80135D10 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80135D1C;
                p.r[5] = p.r[23];
                p.pc = 0x801224F4; return;
            }
            0x80135D1C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135D34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x80135D34 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135D50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135D50 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135D68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x80135D68 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135D84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135D84 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135D9C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x80135D9C => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80135DB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135DB8 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135DD4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135DD4 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135DEC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80135dec(p: &mut Psx) {
    match p.pc {
            0x80135DEC => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80135E08;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135E08 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135E24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135E24 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135E3C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x80135E3C => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80135E58;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135E58 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135E74;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135E74 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135E8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574; return;
            }
            0x80135E8C => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135EA8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135EA8 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000002;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135EC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x80135EC0 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135EDC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135EDC => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80135EF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135EF8 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135F14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135F14 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135F30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135F30 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135F4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135F4C => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135F68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135F68 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = 0x00000009;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135F84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135F84 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0x00000009;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135FA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135FA0 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135FBC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135FBC => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135FD8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135FD8 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80135FF4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            0x80135FF4 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136010;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

