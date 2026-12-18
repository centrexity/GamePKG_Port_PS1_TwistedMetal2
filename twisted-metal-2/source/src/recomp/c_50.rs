// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80131114 {
        if v_pc >= 0x80130018 && v_pc <= 0x801302A0 { f_80130018(p); return; }
        if v_pc >= 0x801302B8 && v_pc <= 0x80130508 { f_801302b8(p); return; }
        if v_pc >= 0x80130524 && v_pc <= 0x80130718 { f_80130524(p); return; }
        if v_pc >= 0x80130724 && v_pc <= 0x801308AC { f_80130724(p); return; }
        if v_pc >= 0x801308BC && v_pc <= 0x80130A6C { f_801308bc(p); return; }
        if v_pc >= 0x80130A7C && v_pc <= 0x80130C10 { f_80130a7c(p); return; }
        if v_pc >= 0x80130C1C && v_pc <= 0x80130DDC { f_80130c1c(p); return; }
        if v_pc >= 0x80130DF4 && v_pc <= 0x801310EC { f_80130df4(p); return; }
    } else {
        if v_pc >= 0x80131114 && v_pc <= 0x801312FC { f_80131114(p); return; }
        if v_pc >= 0x80131318 && v_pc <= 0x80131584 { f_80131318(p); return; }
        if v_pc >= 0x801315A0 && v_pc <= 0x80131820 { f_801315a0(p); return; }
        if v_pc >= 0x8013183C && v_pc <= 0x80131AC0 { f_8013183c(p); return; }
        if v_pc >= 0x80131ADC && v_pc <= 0x80131C74 { f_80131adc(p); return; }
        if v_pc >= 0x80131C7C && v_pc <= 0x80131DDC { f_80131c7c(p); return; }
        if v_pc >= 0x80131DE4 && v_pc <= 0x80131F34 { f_80131de4(p); return; }
        if v_pc >= 0x80131F48 && v_pc <= 0x80131FF8 { f_80131f48(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80130018(p: &mut Psx) {
    match p.pc {
            0x80130018 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000002B8);
                p.w32(p.r[29].wrapping_add(0x00000488), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000488));
                p.r[5] = p.r[17];
                p.r[6] = 0xFFFFFF00;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013003C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x8013003C => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000002D8);
                p.w32(p.r[29].wrapping_add(0x00000490), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000490));
                p.r[5] = p.r[17];
                p.r[6] = 0xFFFFFF00;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130060;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x80130060 => {
                p.cycles += 9;
                p.r[20] = p.r[29].wrapping_add(0x000002F8);
                p.r[4] = p.r[20];
                p.r[22] = p.r[29].wrapping_add(0x000000E8);
                p.r[5] = p.r[22];
                p.r[6] = 0x00000100;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130084;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x80130084 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000318);
                p.w32(p.r[29].wrapping_add(0x00000498), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000498));
                p.r[5] = p.r[22];
                p.r[6] = 0x00000100;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801300A8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x801300A8 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000338);
                p.w32(p.r[29].wrapping_add(0x000004A0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[5] = p.r[22];
                p.r[6] = 0xFFFFFF00;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801300CC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x801300CC => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000358);
                p.w32(p.r[29].wrapping_add(0x000004A8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004A8));
                p.r[5] = p.r[22];
                p.r[6] = 0xFFFFFF00;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801300F0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x801300F0 => {
                p.cycles += 11;
                p.r[9] = p.r[29].wrapping_add(0x00000378);
                p.w32(p.r[29].wrapping_add(0x000004B0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004B0));
                p.r[21] = p.r[29].wrapping_add(0x00000120);
                p.r[5] = p.r[21];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000100;
                p.r[16] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013011C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x8013011C => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000398);
                p.w32(p.r[29].wrapping_add(0x000004B8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004B8));
                p.r[19] = p.r[29].wrapping_add(0x00000158);
                p.r[5] = p.r[19];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000100;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130144;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x80130144 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000003B8);
                p.w32(p.r[29].wrapping_add(0x000004C0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004C0));
                p.r[5] = p.r[22];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80130164;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80130164 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000003D8);
                p.w32(p.r[29].wrapping_add(0x000004C8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004C8));
                p.r[5] = p.r[22];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80130184;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80130184 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000003F8);
                p.w32(p.r[29].wrapping_add(0x000004D0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[18] = p.r[29].wrapping_add(0x00000190);
                p.r[5] = p.r[18];
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DD48;
                p.r[31] = 0x801301A8;
                p.r[6] = p.r[22];
                p.pc = 0x80136FB8; return;
            }
            0x801301A8 => {
                p.cycles += 9;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[9] = p.r[29].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x000004D8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[6] = 0x0000001C;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801301CC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x801301CC => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000438);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[16];
                p.r[6] = 0x0000001D;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801301EC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x801301EC => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x00000080);
                p.w32(p.r[29].wrapping_add(0x000004E0), p.r[9]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x000004E0));
                p.r[31] = 0x80130200;
                p.r[4] = p.r[30];
                p.pc = 0x80137E50; return;
            }
            0x80130200 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x8013020C;
                p.r[5] = p.r[17];
                p.pc = 0x80122534; return;
            }
            0x8013020C => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80130218;
                p.r[5] = p.r[22];
                p.pc = 0x801224F4; return;
            }
            0x80130218 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80130224;
                p.r[5] = p.r[21];
                p.pc = 0x801224F4; return;
            }
            0x80130224 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80130230;
                p.r[5] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x80130230 => {
                p.cycles += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x8013023C;
                p.r[5] = p.r[18];
                p.pc = 0x801224F4; return;
            }
            0x8013023C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80130254;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80130254 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013026C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x8013026C => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000458));
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130288;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80130288 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801302A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x801302A0 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801302B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801302b8(p: &mut Psx) {
    match p.pc {
            0x801302B8 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000458));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801302D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801302D4 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000011;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801302EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x801302EC => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000011;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80130304;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x80130304 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000470));
                p.r[5] = 0x00000011;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80130320;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80130320 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000012;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80130338;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80130338 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000012;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80130350;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x80130350 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000470));
                p.r[5] = 0x00000012;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013036C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013036C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000013;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80130384;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80130384 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000013;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013039C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x8013039C => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000470));
                p.r[5] = 0x00000013;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801303B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801303B8 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801303D0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x801303D0 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801303E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x801303E8 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000460));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130404;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80130404 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013041C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x8013041C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80130434;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80130434 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000468));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130450;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80130450 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013046C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013046C => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130484;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x80130484 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x8013049C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x8013049C => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801304B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801304B8 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000478));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801304D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801304D4 => {
                p.cycles += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801304EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x801304EC => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004B0));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130508;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80130508 => {
                p.cycles += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004C8));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80130524;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80130524(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80130524 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000480));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130540;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80130540 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000498));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013055C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x8013055C => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80130578;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80130578 => {
                cyc += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000498));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130590;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80130590 => {
                cyc += 6;
                p.r[4] = p.r[30];
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801305A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801305A8 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801305C4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801305C4 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000488));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801305E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801305E0 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801305FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801305FC => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004B8));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130618;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80130618 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004C0));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80130634;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80130634 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000490));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80130650;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80130650 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004A8));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013066C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x8013066C => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80130688;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80130688 => {
                cyc += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A8));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801306A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801306A0 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000460));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000000;
                p.r[31] = 0x801306BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801306BC => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFEE8;
                p.r[31] = 0x801306CC;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80122750; return;
            }
            0x801306CC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004E0));
                p.r[31] = 0x801306D8;
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            0x801306D8 => {
                cyc += 2;
                p.r[31] = 0x801306E0;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80122B34; return;
            }
            0x801306E0 => {
                cyc += 3;
                p.r[18] = p.r[2];
                p.r[31] = 0x801306EC;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80137F1C; return;
            }
            0x801306EC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80130758; return; }
                cur_pc = 0x801306F4;
            }
            0x801306F4 => {
                cyc += 2;
                p.r[31] = 0x801306FC;
                p.r[4] = p.r[22];
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x801306FC => {
                cyc += 5;
                p.r[17] = 0x80160000;
                p.r[17] = 0x8016475C;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80130710;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80137814; return;
            }
            0x80130710 => {
                cyc += 2;
                p.r[31] = 0x80130718;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x80130718 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                p.cycles = cyc; p.pc = if b_taken { 0x801307AC } else { 0x80130724 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80130724(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80130724 => {
                cyc += 2;
                p.r[31] = 0x8013072C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x8013072C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80130738;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8012AFE8; return;
            }
            0x80130738 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80130744;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137924; return;
            }
            0x80130744 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80130750;
                p.r[5] = p.r[16].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80137918; return;
            }
            0x80130750 => {
                cyc += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                cur_pc = 0x801307AC;
            }
            0x80130758 => {
                cyc += 2;
                p.r[31] = 0x80130760;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80137F1C; return;
            }
            0x80130760 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                cur_pc = if b_taken { 0x801307AC } else { 0x8013076C };
            }
            0x8013076C => {
                cyc += 2;
                p.r[31] = 0x80130774;
                p.r[4] = p.r[23];
                p.cycles = cyc; p.pc = 0x80137490; return;
            }
            0x80130774 => {
                cyc += 5;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[2] = p.r[2] & 0xFF;
                p.r[31] = 0x80130788;
                p.r[5] = p.r[2].wrapping_add(0x0000000A);
                p.cycles = cyc; p.pc = 0x80137814; return;
            }
            0x80130788 => {
                cyc += 6;
                p.r[4] = 0x00000002;
                p.r[5] = 0x0000009F;
                p.r[7] = 0x800D0000;
                p.r[7] = 0x800CFEFC;
                p.r[31] = 0x801307A0;
                p.r[6] = 0x00000095;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x801307A0 => {
                cyc += 3;
                p.r[18] = 0x80130000;
                p.r[18] = 0x801307EC;
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                cur_pc = 0x801307AC;
            }
            0x801307AC => {
                cyc += 2;
                p.r[31] = 0x801307B4;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80137394; return;
            }
            0x801307B4 => {
                cyc += 14;
                p.r[2] = p.r[18];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000050C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000508));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000504));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000500));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000004FC));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000004F8));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000004F4));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000004F0));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000004EC));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000004E8));
                p.r[29] = p.r[29].wrapping_add(0x00000510);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801307EC => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFF758);
                p.w32(p.r[29].wrapping_add(0x00000888), p.r[18]);
                p.r[18] = 0x00000000;
                p.r[7] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800CFF14;
                p.r[8] = 0x800CFF44;
                p.w32(p.r[29].wrapping_add(0x000008A4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000008A0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000089C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000898), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000894), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000890), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000088C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000884), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000880), p.r[16]);
                cur_pc = 0x8013082C;
            }
            0x8013082C => {
                cyc += 11;
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7], p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8013082C } else { 0x80130858 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80130858 => {
                cyc += 4;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016475C;
                p.r[31] = 0x80130868;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x801378F4; return;
            }
            0x80130868 => {
                cyc += 1;
                p.r[17] = p.r[2] & 0xFF;
                cur_pc = 0x8013086C;
            }
            0x8013086C => {
                cyc += 2;
                p.r[31] = 0x80130874;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80137924; return;
            }
            0x80130874 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80130894 } else { 0x80130880 };
            }
            0x80130880 => {
                cyc += 3;
                p.r[5] = p.r[17];
                p.r[31] = 0x8013088C;
                p.r[6] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x801378A4; return;
            }
            0x8013088C => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8013086C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80130894 => {
                cyc += 1;
                p.r[17] = 0x00000000;
                cur_pc = 0x80130898;
            }
            0x80130898 => {
                cyc += 5;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[5] = p.r[17];
                p.r[31] = 0x801308AC;
                p.r[6] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80137854; return;
            }
            0x801308AC => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if !b_taken { p.cycles = cyc; p.pc = 0x801308BC; return; }
                cur_pc = 0x80130898;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801308bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801308BC => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x801308CC;
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x801308CC => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80130928 } else { 0x801308DC };
            }
            0x801308DC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801308F4 } else { 0x801308E4 };
            }
            0x801308E4 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x80130908 } else { 0x801308EC };
            }
            0x801308EC => {
                cyc += 2;
                cur_pc = 0x80130930;
            }
            0x801308F4 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80130930 } else { 0x80130900 };
            }
            0x80130900 => {
                cyc += 2;
                cur_pc = 0x80130918;
            }
            0x80130908 => {
                cyc += 4;
                p.r[18] = 0x80130000;
                p.r[18] = 0x8012E908;
                cur_pc = 0x80130930;
            }
            0x80130918 => {
                cyc += 4;
                p.r[18] = 0x80130000;
                p.r[18] = 0x8012FD30;
                cur_pc = 0x80130930;
            }
            0x80130928 => {
                cyc += 2;
                p.r[18] = 0x80130000;
                p.r[18] = 0x8012F5F8;
                cur_pc = 0x80130930;
            }
            0x80130930 => {
                cyc += 10;
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[5] = 0x80130000;
                p.r[5] = 0x8012DF84;
                p.r[6] = p.r[18];
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DE3C;
                p.r[31] = 0x80130958;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x801222F0; return;
            }
            0x80130958 => {
                cyc += 9;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFB50;
                p.r[7] = 0x00000050;
                p.r[2] = 0x000000AA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8013097C;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80137F34; return;
            }
            0x8013097C => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000C8;
                p.r[7] = 0x000000C8;
                p.r[2] = 0x000000C8;
                p.r[31] = 0x80130998;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x80130998 => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000064;
                p.r[7] = 0x00000064;
                p.r[2] = 0x00000064;
                p.r[31] = 0x801309B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x801309B4 => {
                cyc += 6;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000002;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801309CC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x801309CC => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000D2;
                p.r[31] = 0x801309E0;
                p.r[7] = 0x0000003C;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x801309E0 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[6] = 0x000000D2;
                p.r[31] = 0x801309F4;
                p.r[7] = 0x0000003C;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x801309F4 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000002;
                p.r[6] = 0x000000D2;
                p.r[31] = 0x80130A08;
                p.r[7] = 0x0000003C;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            0x80130A08 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000064;
                p.r[6] = 0x00000064;
                p.r[31] = 0x80130A1C;
                p.r[7] = 0x00000064;
                p.cycles = cyc; p.pc = 0x80153964; return;
            }
            0x80130A1C => {
                cyc += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000050);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFF44;
                p.r[6] = 0x80040000;
                p.r[31] = 0x80130A34;
                p.r[6] = 0x80048270;
                p.cycles = cyc; p.pc = 0x80121FA8; return;
            }
            0x80130A34 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80130A44;
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x80130A44 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = if p.r[3] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x80130A9C; return; }
                cur_pc = 0x80130A54;
            }
            0x80130A54 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000003BC));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80130A6C => {
                cyc += 4;
                p.r[7] = 0x80130000;
                p.r[7] = 0x80131EEC;
                p.r[23] = p.r[29].wrapping_add(0x00000080);
                p.cycles = cyc; p.pc = 0x80130AA8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80130a7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80130A7C => {
                cyc += 4;
                p.r[7] = 0x80130000;
                p.r[7] = 0x801334E8;
                p.r[23] = p.r[29].wrapping_add(0x00000080);
                cur_pc = 0x80130AA8;
            }
            0x80130A8C => {
                cyc += 4;
                p.r[7] = 0x80130000;
                p.r[7] = 0x801334C0;
                p.r[23] = p.r[29].wrapping_add(0x00000080);
                cur_pc = 0x80130AA8;
            }
            0x80130A9C => {
                cyc += 3;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DF84;
                p.r[23] = p.r[29].wrapping_add(0x00000080);
                cur_pc = 0x80130AA8;
            }
            0x80130AA8 => {
                cyc += 4;
                p.r[4] = p.r[23];
                p.r[5] = 0x00002329;
                p.r[31] = 0x80130AB8;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x80130AB8 => {
                cyc += 5;
                p.r[4] = p.r[23];
                p.r[5] = 0xFFFFFDA8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80130ACC;
                p.r[7] = 0x000002D0;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80130ACC => {
                cyc += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x80130AD8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x80130AD8 => {
                cyc += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x80130AE4;
                p.r[5] = 0x00000FFE;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x80130AE4 => {
                cyc += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x80130AF0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x80130AF0 => {
                cyc += 6;
                p.r[21] = p.r[29].wrapping_add(0x000000B8);
                p.r[4] = p.r[21];
                p.r[5] = 0x0000232A;
                p.r[6] = 0x00000001;
                p.r[31] = 0x80130B08;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80137F60; return;
            }
            0x80130B08 => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[5] = 0x00000258;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80130B1C;
                p.r[7] = 0x00000218;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80130B1C => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80130B28;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            0x80130B28 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80130B34;
                p.r[5] = 0x00000FFE;
                p.cycles = cyc; p.pc = 0x80123E5C; return;
            }
            0x80130B34 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80130B40;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E3C; return;
            }
            0x80130B40 => {
                cyc += 6;
                p.r[9] = p.r[29].wrapping_add(0x000000F0);
                p.w32(p.r[29].wrapping_add(0x00000730), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0x0000232C;
                p.r[31] = 0x80130B58;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x80130B58 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0xFFFFFF00;
                p.r[6] = 0xFFFFFD80;
                p.r[31] = 0x80130B6C;
                p.r[7] = 0xFFFFFF10;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80130B6C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000AA;
                p.r[31] = 0x80130B80;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E08; return;
            }
            0x80130B80 => {
                cyc += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000128);
                p.w32(p.r[29].wrapping_add(0x00000738), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0x0000232C;
                p.r[31] = 0x80130B98;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x80130B98 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0x00000100;
                p.r[6] = 0xFFFFFD80;
                p.r[31] = 0x80130BAC;
                p.r[7] = 0xFFFFFF10;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80130BAC => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000AA;
                p.r[31] = 0x80130BC0;
                p.r[7] = 0x00000800;
                p.cycles = cyc; p.pc = 0x80123E08; return;
            }
            0x80130BC0 => {
                cyc += 5;
                p.r[18] = p.r[29].wrapping_add(0x00000160);
                p.r[4] = p.r[18];
                p.r[5] = 0x0000232D;
                p.r[31] = 0x80130BD4;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x80130BD4 => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFC40;
                p.r[31] = 0x80130BE8;
                p.r[7] = 0xFFFFFFD8;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80130BE8 => {
                cyc += 5;
                p.r[22] = p.r[29].wrapping_add(0x00000198);
                p.r[4] = p.r[22];
                p.r[5] = 0x0000232E;
                p.r[31] = 0x80130BFC;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x80130BFC => {
                cyc += 5;
                p.r[4] = p.r[22];
                p.r[5] = 0xFFFFFCE0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80130C10;
                p.r[7] = 0x00000198;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80130C10 => {
                cyc += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x80130C1C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E74; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80130c1c(p: &mut Psx) {
    match p.pc {
            0x80130C1C => {
                p.cycles += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x80130C28;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x80130C28 => {
                p.cycles += 3;
                p.r[4] = p.r[22];
                p.r[31] = 0x80130C34;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80130C34 => {
                p.cycles += 5;
                p.r[20] = p.r[29].wrapping_add(0x000001D0);
                p.r[4] = p.r[20];
                p.r[5] = 0x0000232F;
                p.r[31] = 0x80130C48;
                p.r[6] = 0x00000000;
                p.pc = 0x80123E98; return;
            }
            0x80130C48 => {
                p.cycles += 5;
                p.r[4] = p.r[20];
                p.r[5] = 0xFFFFFCE0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80130C5C;
                p.r[7] = 0x00000198;
                p.pc = 0x80123E1C; return;
            }
            0x80130C5C => {
                p.cycles += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80130C68;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80130C68 => {
                p.cycles += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80130C74;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x80130C74 => {
                p.cycles += 3;
                p.r[4] = p.r[20];
                p.r[31] = 0x80130C80;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80130C80 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000208);
                p.w32(p.r[29].wrapping_add(0x00000740), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0x00002330;
                p.r[31] = 0x80130C98;
                p.r[6] = 0x00000001;
                p.pc = 0x80123E98; return;
            }
            0x80130C98 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0x000003C0;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80130CAC;
                p.r[7] = 0x00000238;
                p.pc = 0x80123E1C; return;
            }
            0x80130CAC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x80130CB8;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80130CB8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x80130CC4;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x80130CC4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x80130CD0;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80130CD0 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000240);
                p.w32(p.r[29].wrapping_add(0x00000748), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0x00002331;
                p.r[31] = 0x80130CE8;
                p.r[6] = 0x00000000;
                p.pc = 0x80123E98; return;
            }
            0x80130CE8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0xFFFFFC40;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80130CFC;
                p.r[7] = 0x00000238;
                p.pc = 0x80123E1C; return;
            }
            0x80130CFC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[31] = 0x80130D08;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80130D08 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[31] = 0x80130D14;
                p.r[5] = 0x00000FFE;
                p.pc = 0x80123E5C; return;
            }
            0x80130D14 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[31] = 0x80130D20;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80130D20 => {
                p.cycles += 14;
                p.r[9] = p.r[29].wrapping_add(0x00000278);
                p.w32(p.r[29].wrapping_add(0x00000750), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0x00000002;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180D10;
                p.r[7] = 0x00000001;
                p.r[2] = 0x000000A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x000000CD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[31] = 0x80130D58;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801373EC; return;
            }
            0x80130D58 => {
                p.cycles += 7;
                p.r[9] = p.r[29].wrapping_add(0x000002C0);
                p.w32(p.r[29].wrapping_add(0x00000758), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[19] = 0x80160000;
                p.r[19] = 0x8016303C;
                p.r[31] = 0x80130D74;
                p.r[5] = 0x8016303C;
                p.pc = 0x80137B8C; return;
            }
            0x80130D74 => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x000002D0);
                p.w32(p.r[29].wrapping_add(0x00000760), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[31] = 0x80130D88;
                p.r[5] = p.r[19];
                p.pc = 0x80137B34; return;
            }
            0x80130D88 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000002E0);
                p.w32(p.r[29].wrapping_add(0x00000768), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = p.r[19];
                p.r[6] = 0x00000000;
                p.r[7] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = 0x000007D0;
                p.r[31] = 0x80130DAC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8012DB10; return;
            }
            0x80130DAC => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000320);
                p.w32(p.r[29].wrapping_add(0x00000770), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = p.r[19];
                p.r[31] = 0x80130DC4;
                p.r[6] = 0x00000000;
                p.pc = 0x80123870; return;
            }
            0x80130DC4 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000338);
                p.w32(p.r[29].wrapping_add(0x00000778), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = p.r[19];
                p.r[31] = 0x80130DDC;
                p.r[6] = 0x00000001;
                p.pc = 0x80123870; return;
            }
            0x80130DDC => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000350);
                p.w32(p.r[29].wrapping_add(0x00000780), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = p.r[19];
                p.r[31] = 0x80130DF4;
                p.r[6] = 0x00000002;
                p.pc = 0x80123870; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80130df4(p: &mut Psx) {
    match p.pc {
            0x80130DF4 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000368);
                p.w32(p.r[29].wrapping_add(0x00000788), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = p.r[19];
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180D04;
                p.r[31] = 0x80130E14;
                p.r[7] = 0x00000001;
                p.pc = 0x8013775C; return;
            }
            0x80130E14 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000380);
                p.w32(p.r[29].wrapping_add(0x00000790), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = p.r[19];
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180D05;
                p.r[31] = 0x80130E34;
                p.r[7] = 0x00000001;
                p.pc = 0x8013775C; return;
            }
            0x80130E34 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000398);
                p.w32(p.r[29].wrapping_add(0x00000798), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = p.r[23];
                p.r[6] = 0x00000028;
                p.r[7] = 0x00000000;
                p.r[16] = 0x0000000F;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130E5C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80130E5C => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000003B8);
                p.w32(p.r[29].wrapping_add(0x000007A0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = p.r[21];
                p.r[6] = 0xFFFFFFD8;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130E80;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80130E80 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000003D8);
                p.w32(p.r[29].wrapping_add(0x000007A8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = p.r[23];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80130EA0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80130EA0 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000003F8);
                p.w32(p.r[29].wrapping_add(0x000007B0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = p.r[23];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80130EC0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80130EC0 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x000007B8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = p.r[21];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80130EE0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80130EE0 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000438);
                p.w32(p.r[29].wrapping_add(0x000007C0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[5] = p.r[21];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80130F00;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x80130F00 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000458);
                p.w32(p.r[29].wrapping_add(0x000007C8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000100;
                p.r[16] = 0x00000010;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130F28;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x80130F28 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000478);
                p.w32(p.r[29].wrapping_add(0x000007D0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000100;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130F4C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x80130F4C => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000498);
                p.w32(p.r[29].wrapping_add(0x000007D8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000014;
                p.r[7] = 0x00000000;
                p.r[16] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130F74;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC; return;
            }
            0x80130F74 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000004B8);
                p.w32(p.r[29].wrapping_add(0x000007E0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[5] = p.r[18];
                p.r[6] = 0xFFFFFEC0;
                p.r[7] = 0xFFFFFC40;
                p.r[17] = 0xFFFFFFD8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x80130F9C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8; return;
            }
            0x80130F9C => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000004D8);
                p.w32(p.r[29].wrapping_add(0x000007E8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000140;
                p.r[7] = 0xFFFFFC40;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x80130FC0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8; return;
            }
            0x80130FC0 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000004F8);
                p.w32(p.r[29].wrapping_add(0x000007F0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007F0));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFD80;
                p.r[2] = 0xFFFFFF88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80130FE8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8; return;
            }
            0x80130FE8 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000518);
                p.w32(p.r[29].wrapping_add(0x000007F8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007F8));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000800;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013100C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A74; return;
            }
            0x8013100C => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000538);
                p.w32(p.r[29].wrapping_add(0x00000800), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[5] = p.r[18];
                p.r[6] = 0xFFFFFFE0;
                p.r[7] = 0x00000000;
                p.r[16] = 0x0000000A;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80131034;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80131034 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000558);
                p.w32(p.r[29].wrapping_add(0x00000808), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = p.r[18];
                p.r[6] = 0xFFFFFFE0;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80131058;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x80131058 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000578);
                p.w32(p.r[29].wrapping_add(0x00000810), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000020;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013107C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x8013107C => {
                p.cycles += 8;
                p.r[17] = p.r[29].wrapping_add(0x00000598);
                p.r[4] = p.r[17];
                p.r[5] = p.r[18];
                p.r[6] = 0x00000020;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013109C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x8013109C => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000005B8);
                p.w32(p.r[29].wrapping_add(0x00000818), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFE0;
                p.r[2] = 0x00000008;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801310C4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x801310C4 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000005D8);
                p.w32(p.r[29].wrapping_add(0x00000820), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0xFFFFFEC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801310EC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20; return;
            }
            0x801310EC => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000005F8);
                p.w32(p.r[29].wrapping_add(0x00000828), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000828));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[16] = 0x80130000;
                p.r[16] = 0x8012CC10;
                p.r[31] = 0x80131114;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80131114(p: &mut Psx) {
    match p.pc {
            0x80131114 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000618);
                p.w32(p.r[29].wrapping_add(0x00000830), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000830));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x80131134;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64; return;
            }
            0x80131134 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000638);
                p.w32(p.r[29].wrapping_add(0x00000838), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000838));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131154;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64; return;
            }
            0x80131154 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000658);
                p.w32(p.r[29].wrapping_add(0x00000840), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[5] = p.r[22];
                p.r[31] = 0x8013116C;
                p.r[6] = p.r[18];
                p.pc = 0x80137288; return;
            }
            0x8013116C => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000670);
                p.w32(p.r[29].wrapping_add(0x00000848), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[5] = p.r[20];
                p.r[31] = 0x80131184;
                p.r[6] = p.r[18];
                p.pc = 0x80137288; return;
            }
            0x80131184 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000688);
                p.w32(p.r[29].wrapping_add(0x00000850), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DD0C;
                p.r[31] = 0x801311A4;
                p.r[6] = p.r[18];
                p.pc = 0x80136FB8; return;
            }
            0x801311A4 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000006A8);
                p.w32(p.r[29].wrapping_add(0x00000858), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000858));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DD38;
                p.r[31] = 0x801311C4;
                p.r[6] = p.r[18];
                p.pc = 0x80136FB8; return;
            }
            0x801311C4 => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x000006C8);
                p.w32(p.r[29].wrapping_add(0x00000860), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000860));
                p.r[31] = 0x801311D8;
                p.r[5] = p.r[22];
                p.pc = 0x80137C84; return;
            }
            0x801311D8 => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x000006D8);
                p.w32(p.r[29].wrapping_add(0x00000868), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000868));
                p.r[31] = 0x801311EC;
                p.r[5] = p.r[20];
                p.pc = 0x80137CF0; return;
            }
            0x801311EC => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000006E8);
                p.w32(p.r[29].wrapping_add(0x00000870), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[6] = 0x0000001C;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000878), p.r[18]);
                p.r[31] = 0x80131214;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x80131214 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000708);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[16];
                p.r[6] = 0x0000001D;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131234;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x80131234 => {
                p.cycles += 4;
                p.r[4] = p.r[19];
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.r[31] = 0x80131244;
                p.r[5] = p.r[18];
                p.pc = 0x80137E50; return;
            }
            0x80131244 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80131250;
                p.r[5] = p.r[23];
                p.pc = 0x80122534; return;
            }
            0x80131250 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x8013125C;
                p.r[5] = p.r[21];
                p.pc = 0x80122534; return;
            }
            0x8013125C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[31] = 0x80131268;
                p.r[4] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x80131268 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80131274;
                p.r[4] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x80131274 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131280;
                p.r[4] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x80131280 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x8013128C;
                p.r[5] = p.r[22];
                p.pc = 0x801224F4; return;
            }
            0x8013128C => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80131298;
                p.r[5] = p.r[20];
                p.pc = 0x801224F4; return;
            }
            0x80131298 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[31] = 0x801312A4;
                p.r[4] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x801312A4 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x801312B0;
                p.r[4] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x801312B0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[30] = 0x80160000;
                p.r[30] = 0x8016475C;
                p.r[31] = 0x801312C4;
                p.r[4] = p.r[19];
                p.pc = 0x801224F4; return;
            }
            0x801312C4 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801312E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801312E0 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801312FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801312FC => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131318;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80131318(p: &mut Psx) {
    match p.pc {
            0x80131318 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131334;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131334 => {
                p.cycles += 6;
                p.r[4] = p.r[19];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013134C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x8013134C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80131368;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131368 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131384;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131384 => {
                p.cycles += 6;
                p.r[4] = p.r[19];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013139C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x8013139C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801313B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801313B8 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801313D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801313D4 => {
                p.cycles += 6;
                p.r[4] = p.r[19];
                p.r[5] = 0x00000011;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801313EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x801313EC => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = 0x00000011;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131408;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131408 => {
                p.cycles += 6;
                p.r[4] = p.r[19];
                p.r[5] = 0x00000012;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131420;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x80131420 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = 0x00000012;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013143C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013143C => {
                p.cycles += 6;
                p.r[4] = p.r[19];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131454;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x80131454 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80131470;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131470 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013148C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013148C => {
                p.cycles += 6;
                p.r[4] = p.r[19];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801314A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574; return;
            }
            0x801314A4 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801314C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801314C0 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801314DC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801314DC => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801314F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801314F8 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131514;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131514 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000828));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131530;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131530 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013154C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013154C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131568;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131568 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131584;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131584 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801315A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801315a0(p: &mut Psx) {
    match p.pc {
            0x801315A0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801315BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801315BC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801315D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801315D8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801315F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801315F4 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131610;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131610 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013162C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013162C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131648;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131648 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131664;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131664 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000860));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131680;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131680 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000868));
                p.r[5] = 0x00000003;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013169C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013169C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000860));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801316B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801316B8 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000868));
                p.r[5] = 0x0000000E;
                p.r[6] = p.r[23];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801316D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801316D4 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801316F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801316F0 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013170C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013170C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131728;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131728 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[21];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131744;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131744 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131760;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131760 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x8013177C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013177C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80131798;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131798 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801317B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801317B4 => {
                p.cycles += 6;
                p.r[4] = p.r[19];
                p.r[5] = 0x00000009;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801317CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x801317CC => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000830));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801317E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801317E8 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131804;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131804 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131820;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131820 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013183C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8013183c(p: &mut Psx) {
    match p.pc {
            0x8013183C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131858;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131858 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131874;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131874 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131890;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131890 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801318AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801318AC => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801318C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801318C8 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801318E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801318E4 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80131900;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131900 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013191C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013191C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = 0x0000000A;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131938;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131938 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000828));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131954;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131954 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131970;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131970 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013198C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x8013198C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801319A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801319A8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801319C4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801319C4 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801319E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801319E0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801319FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x801319FC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131A18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131A18 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000858));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131A34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131A34 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131A50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131A50 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80131A6C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131A6C => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80131A88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131A88 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131AA4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131AA4 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131AC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            0x80131AC0 => {
                p.cycles += 7;
                p.r[4] = p.r[19];
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[5] = 0x0000000B;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131ADC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80131adc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80131ADC => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000838));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131AF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131AF8 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131B14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131B14 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131B30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131B30 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007F0));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131B4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131B4C => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007F8));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131B68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131B68 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131B84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131B84 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131BA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131BA0 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131BBC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131BBC => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80131BD8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131BD8 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[4] = p.r[19];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131BF4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80131BF4 => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CFF58;
                p.r[31] = 0x80131C04;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80122750; return;
            }
            0x80131C04 => {
                cyc += 2;
                p.r[31] = 0x80131C0C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            0x80131C0C => {
                cyc += 2;
                p.r[31] = 0x80131C14;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378F4; return;
            }
            0x80131C14 => {
                cyc += 3;
                p.r[4] = p.r[30];
                p.r[31] = 0x80131C20;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137924; return;
            }
            0x80131C20 => {
                cyc += 4;
                p.r[16] = p.r[16] & 0xFF;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x80131E98; return; }
                cur_pc = 0x80131C30;
            }
            0x80131C30 => {
                cyc += 2;
                p.r[31] = 0x80131C38;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x80131C38 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80131C58 } else { 0x80131C44 };
            }
            0x80131C44 => {
                cyc += 2;
                p.r[31] = 0x80131C4C;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x80131C4C => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x000002E0);
                cur_pc = if b_taken { 0x80131C74 } else { 0x80131C58 };
            }
            0x80131C58 => {
                cyc += 2;
                p.r[31] = 0x80131C60;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378F4; return;
            }
            0x80131C60 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80131C70 } else { 0x80131C6C };
            }
            0x80131C6C => {
                cyc += 1;
                p.r[16] = 0x00000001;
                cur_pc = 0x80131C70;
            }
            0x80131C70 => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x000002E0);
                cur_pc = 0x80131C74;
            }
            0x80131C74 => {
                cyc += 2;
                p.r[31] = 0x80131C7C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801374B0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80131c7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80131C7C => {
                cyc += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000340));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131C8C;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80131C8C => {
                cyc += 2;
                p.r[31] = 0x80131C94;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80122B34; return;
            }
            0x80131C94 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80131CA0;
                p.w32(p.r[29].wrapping_add(0x00000728), p.r[2]);
                p.cycles = cyc; p.pc = 0x80137F1C; return;
            }
            0x80131CA0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80131E6C; return; }
                cur_pc = 0x80131CA8;
            }
            0x80131CA8 => {
                cyc += 2;
                p.r[31] = 0x80131CB0;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x80131CB0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[23];
                cur_pc = if b_taken { 0x80131D34 } else { 0x80131CB8 };
            }
            0x80131CB8 => {
                cyc += 2;
                p.r[31] = 0x80131CC0;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378F4; return;
            }
            0x80131CC0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131CCC;
                p.r[16] = p.r[2] & 0xFF;
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80131CCC => {
                cyc += 4;
                p.r[4] = p.r[30];
                p.r[5] = p.r[16];
                p.r[31] = 0x80131CDC;
                p.r[6] = p.r[2];
                p.cycles = cyc; p.pc = 0x801378A4; return;
            }
            0x80131CDC => {
                cyc += 2;
                p.r[31] = 0x80131CE4;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x801378F4; return;
            }
            0x80131CE4 => {
                cyc += 4;
                p.r[4] = p.r[30];
                p.r[2] = p.r[2] & 0xFF;
                p.r[31] = 0x80131CF4;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80137900; return;
            }
            0x80131CF4 => {
                cyc += 5;
                p.r[4] = p.r[29].wrapping_add(0x00000198);
                p.r[5] = 0x00000320;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80131D08;
                p.r[7] = 0x00000198;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80131D08 => {
                cyc += 5;
                p.r[4] = p.r[29].wrapping_add(0x000001D0);
                p.r[5] = 0x00000320;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80131D1C;
                p.r[7] = 0x00000198;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80131D1C => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000208);
                p.r[31] = 0x80131D28;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80131D28 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000240);
                p.r[31] = 0x80131D34;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80131D34 => {
                cyc += 2;
                p.r[31] = 0x80131D3C;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80137E5C; return;
            }
            0x80131D3C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[21];
                p.r[4] = p.r[23];
                if b_taken { p.cycles = cyc; p.pc = 0x80131DE8; return; }
                cur_pc = 0x80131D44;
            }
            0x80131D44 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131D50;
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80131D50 => {
                cyc += 16;
                p.r[3] = 0x92490000;
                p.r[3] = 0x92492493;
                p.r[2] = p.r[2].wrapping_add(0x0000000D);
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[4] = p.r[9].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 3) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[4] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000340), p.r[2]);
                p.r[31] = 0x80131D90;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x80131D90 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131D9C;
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80131D9C => {
                cyc += 7;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80164868;
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2]);
                p.r[31] = 0x80131DB8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C64; return;
            }
            0x80131DB8 => {
                cyc += 6;
                p.r[4] = 0x00000001;
                p.r[5] = 0x80040000;
                p.r[5] = 0x80048270;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80131DD0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x80131DD0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x80131DDC;
                p.r[5] = 0x00000708;
                p.cycles = cyc; p.pc = 0x801291CC; return;
            }
            0x80131DDC => {
                cyc += 2;
                p.r[31] = 0x80131DE4;
                p.r[4] = p.r[29].wrapping_add(0x00000050);
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80131de4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80131DE4 => {
                cyc += 1;
                p.r[4] = p.r[23];
                cur_pc = 0x80131DE8;
            }
            0x80131DE8 => {
                cyc += 4;
                p.r[5] = 0xFFFFFDA8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80131DF8;
                p.r[7] = 0x000002D0;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80131DF8 => {
                cyc += 5;
                p.r[4] = p.r[21];
                p.r[5] = 0x00000258;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80131E0C;
                p.r[7] = 0x00000218;
                p.cycles = cyc; p.pc = 0x80123E1C; return;
            }
            0x80131E0C => {
                cyc += 3;
                p.r[4] = p.r[23];
                p.r[31] = 0x80131E18;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80131E18 => {
                cyc += 3;
                p.r[4] = p.r[21];
                p.r[31] = 0x80131E24;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80131E24 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000198);
                p.r[31] = 0x80131E30;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80131E30 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x000001D0);
                p.r[31] = 0x80131E3C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80131E3C => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80131E48;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80137F28; return;
            }
            0x80131E48 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80131E54;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80137F10; return;
            }
            0x80131E54 => {
                cyc += 2;
                p.r[31] = 0x80131E5C;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80137E38; return;
            }
            0x80131E5C => {
                cyc += 2;
                p.r[31] = 0x80131E64;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80137E2C; return;
            }
            0x80131E64 => {
                cyc += 2;
                p.r[4] = 0x0000001E;
                cur_pc = 0x80131E88;
            }
            0x80131E6C => {
                cyc += 2;
                p.r[31] = 0x80131E74;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80137F1C; return;
            }
            0x80131E74 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000278);
                cur_pc = if b_taken { 0x80131E98 } else { 0x80131E80 };
            }
            0x80131E80 => {
                cyc += 2;
                cur_pc = 0x80131EAC;
            }
            0x80131E88 => {
                cyc += 2;
                p.r[31] = 0x80131E90;
                p.r[5] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x80131E90 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80131C0C; return;
            }
            0x80131E98 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80131EA8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80137900; return;
            }
            0x80131EA8 => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000278);
                cur_pc = 0x80131EAC;
            }
            0x80131EAC => {
                cyc += 2;
                p.r[31] = 0x80131EB4;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80137394; return;
            }
            0x80131EB4 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000728));
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000008A4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000008A0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000089C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000898));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000894));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000890));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000088C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000888));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000884));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000880));
                p.r[29] = p.r[29].wrapping_add(0x000008A8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80131EEC => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFF7C0);
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x0000083C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000838), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000834), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000830), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000082C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000828), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000824), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000820), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000081C), p.r[17]);
                p.r[31] = 0x80131F24;
                p.w32(p.r[29].wrapping_add(0x00000818), p.r[16]);
                p.cycles = cyc; p.pc = 0x801378DC; return;
            }
            0x80131F24 => {
                cyc += 4;
                p.r[16] = p.r[2] & 0xFF;
                p.r[2] = if (p.r[16] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80131F58; return; }
                cur_pc = 0x80131F34;
            }
            0x80131F34 => {
                cyc += 5;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[5] = p.r[16];
                p.r[31] = 0x80131F48;
                p.r[6] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80137854; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80131f48(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80131F48 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80131F34; return; }
                cur_pc = 0x80131F58;
            }
            0x80131F58 => {
                cyc += 10;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016303C;
                p.r[5] = 0x80130000;
                p.r[5] = 0x8012DF84;
                p.r[6] = 0x80130000;
                p.r[6] = 0x801307EC;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DE3C;
                p.r[31] = 0x80131F80;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x801222F0; return;
            }
            0x80131F80 => {
                cyc += 10;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016303C;
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFB50;
                p.r[7] = 0x00000050;
                p.r[2] = 0x000000AA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80131FA8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80137F34; return;
            }
            0x80131FA8 => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000C8;
                p.r[7] = 0x000000C8;
                p.r[2] = 0x000000C8;
                p.r[31] = 0x80131FC4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x80131FC4 => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000064;
                p.r[7] = 0x00000064;
                p.r[2] = 0x00000064;
                p.r[31] = 0x80131FE0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x80131FE0 => {
                cyc += 6;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000002;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80131FF8;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.cycles = cyc; p.pc = 0x801538A8; return;
            }
            0x80131FF8 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x000000D2;
                p.r[31] = 0x8013200C;
                p.r[7] = 0x0000003C;
                p.cycles = cyc; p.pc = 0x801536F4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

