// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80130F9C {
        if v_pc >= 0x80130254 && v_pc <= 0x80130434 { f_80130254(p); return; }
        if v_pc >= 0x80130450 && v_pc <= 0x80130650 { f_80130450(p); return; }
        if v_pc >= 0x8013066C && v_pc <= 0x8013076C { f_8013066c(p); return; }
        if v_pc >= 0x80130774 && v_pc <= 0x801308E4 { f_80130774(p); return; }
        if v_pc >= 0x801308EC && v_pc <= 0x80130A6C { f_801308ec(p); return; }
        if v_pc >= 0x80130A7C && v_pc <= 0x80130BC0 { f_80130a7c(p); return; }
        if v_pc >= 0x80130BD4 && v_pc <= 0x80130D08 { f_80130bd4(p); return; }
        if v_pc >= 0x80130D14 && v_pc <= 0x80130F74 { f_80130d14(p); return; }
    } else {
        if v_pc >= 0x80130F9C && v_pc <= 0x80131214 { f_80130f9c(p); return; }
        if v_pc >= 0x80131234 && v_pc <= 0x8013139C { f_80131234(p); return; }
        if v_pc >= 0x801313B8 && v_pc <= 0x801315BC { f_801313b8(p); return; }
        if v_pc >= 0x801315D8 && v_pc <= 0x801317E8 { f_801315d8(p); return; }
        if v_pc >= 0x80131804 && v_pc <= 0x80131A18 { f_80131804(p); return; }
        if v_pc >= 0x80131A34 && v_pc <= 0x80131C14 { f_80131a34(p); return; }
        if v_pc >= 0x80131C20 && v_pc <= 0x80131CDC { f_80131c20(p); return; }
        if v_pc >= 0x80131CE4 && v_pc <= 0x80131E24 { f_80131ce4(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80130254(p: &mut Psx) {
    match p.pc {
            0x80130254 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013026C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8013026C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000458));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130288;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130288 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801302A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801302A0 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801302B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x801302B8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000458));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801302D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801302D4 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x11;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801302EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801302EC => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x11;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80130304;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x80130304 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000470));
                p.r[5] = 0u32 | 0x11;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80130320;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130320 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x12;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80130338;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80130338 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x12;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80130350;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x80130350 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000470));
                p.r[5] = 0u32 | 0x12;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013036C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013036C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x13;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80130384;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80130384 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x13;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013039C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8013039C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000470));
                p.r[5] = 0u32 | 0x13;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801303B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801303B8 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801303D0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x801303D0 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801303E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801303E8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000460));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130404;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130404 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013041C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8013041C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80130434;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80130434 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000468));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130450;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80130450(p: &mut Psx) {
    match p.pc {
            0x80130450 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013046C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013046C => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130484;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80130484 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8013049C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x8013049C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801304B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801304B8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000478));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801304D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801304D4 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801304EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574;
                return;
            }
            0x801304EC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004B0));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130508;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130508 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004C8));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80130524;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130524 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000480));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130540;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130540 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000498));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013055C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013055C => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80130578;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130578 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000498));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130590;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x80130590 => {
                p.cycles += 6;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801305A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801305A8 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D8));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801305C4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801305C4 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000488));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801305E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801305E0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801305FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801305FC => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004B8));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130618;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130618 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004C0));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80130634;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130634 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000490));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130650;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130650 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004A8));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013066C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8013066c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8013066C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A0));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000004D0));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80130688;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80130688 => {
                p.cycles += 6;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x000004A8));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801306A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574;
                return;
            }
            0x801306A0 => {
                p.cycles += 7;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000460));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801306BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801306BC => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFEE8);
                p.r[31] = 0x801306CC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x801306CC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000004E0));
                p.r[31] = 0x801306D8;
                p.pc = 0x80121FE8;
                return;
            }
            0x801306D8 => {
                p.cycles += 2;
                p.r[31] = 0x801306E0;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            0x801306E0 => {
                p.cycles += 3;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x801306EC;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137F1C;
                return;
            }
            0x801306EC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80130758 } else { 0x801306F4 };
            }
            0x801306F4 => {
                p.cycles += 2;
                p.r[31] = 0x801306FC;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801220B0;
                return;
            }
            0x801306FC => {
                p.cycles += 5;
                p.r[17] = 0x80160000;
                p.r[17] = p.r[17].wrapping_add(0x0000475C);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80130710;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.pc = 0x80137814;
                return;
            }
            0x80130710 => {
                p.cycles += 2;
                p.r[31] = 0x80130718;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x80130718 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                p.pc = if b_taken { 0x801307AC } else { 0x80130724 };
                if b_taken { return; }
            }
            0x80130724 => {
                p.cycles += 2;
                p.r[31] = 0x8013072C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80137808;
                return;
            }
            0x8013072C => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80130738;
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8012AFE8;
                return;
            }
            0x80130738 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80130744;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            0x80130744 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80130750;
                p.r[5] = p.r[16].wrapping_sub(p.r[2]);
                p.pc = 0x80137918;
                return;
            }
            0x80130750 => {
                p.cycles += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                p.pc = 0x801307AC;
                return;
            }
            0x80130758 => {
                p.cycles += 2;
                p.r[31] = 0x80130760;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x80137F1C;
                return;
            }
            0x80130760 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                p.pc = if b_taken { 0x801307AC } else { 0x8013076C };
                if b_taken { return; }
            }
            0x8013076C => {
                p.cycles += 2;
                p.r[31] = 0x80130774;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = 0x80137490;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80130774(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80130774 => {
                p.cycles += 5;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[2] = p.r[2] & 0xFF;
                p.r[31] = 0x80130788;
                p.r[5] = p.r[2].wrapping_add(0x0000000A);
                p.pc = 0x80137814;
                return;
            }
            0x80130788 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x2;
                p.r[5] = 0u32 | 0x9F;
                p.r[7] = 0x800D0000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFFEFC);
                p.r[31] = 0x801307A0;
                p.r[6] = 0u32 | 0x95;
                p.pc = 0x801136B8;
                return;
            }
            0x801307A0 => {
                p.cycles += 3;
                p.r[18] = 0x80130000;
                p.r[18] = p.r[18].wrapping_add(0x000007EC);
                p.r[4] = p.r[29].wrapping_add(0x00000190);
                p.pc = 0x801307AC;
            }
            0x801307AC => {
                p.cycles += 2;
                p.r[31] = 0x801307B4;
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x80137394;
                return;
            }
            0x801307B4 => {
                p.cycles += 14;
                p.r[2] = p.r[18].wrapping_add(0u32);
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
                p.pc = j_tgt;
                return;
            }
            0x801307EC => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFF758);
                p.w32(p.r[29].wrapping_add(0x00000888), p.r[18]);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[7] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = 0x800D0000;
                p.r[6] = p.r[6].wrapping_add(0xFFFFFF14);
                p.r[8] = p.r[6].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x000008A4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000008A0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000089C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000898), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000894), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000890), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000088C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000884), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000880), p.r[16]);
                p.pc = 0x8013082C;
            }
            0x8013082C => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.w32(p.r[7].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.w32(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.w32(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                p.pc = if b_taken { 0x8013082C } else { 0x80130858 };
                if p.cycles >= p.next_event { return; }
            }
            0x80130858 => {
                p.cycles += 4;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000475C);
                p.r[31] = 0x80130868;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801378F4;
                return;
            }
            0x80130868 => {
                p.cycles += 1;
                p.r[17] = p.r[2] & 0xFF;
                p.pc = 0x8013086C;
            }
            0x8013086C => {
                p.cycles += 2;
                p.r[31] = 0x80130874;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            0x80130874 => {
                p.cycles += 3;
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x80130894 } else { 0x80130880 };
            }
            0x80130880 => {
                p.cycles += 3;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8013088C;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801378A4;
                return;
            }
            0x8013088C => {
                p.cycles += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.pc = 0x8013086C;
                if p.cycles >= p.next_event { return; }
            }
            0x80130894 => {
                p.cycles += 1;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x80130898;
            }
            0x80130898 => {
                p.cycles += 5;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801308AC;
                p.r[6] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80137854;
                return;
            }
            0x801308AC => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80130898 } else { 0x801308BC };
                if p.cycles >= p.next_event { return; }
            }
            0x801308BC => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x801308CC;
                p.pc = 0x8013793C;
                return;
            }
            0x801308CC => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                p.pc = if b_taken { 0x80130928 } else { 0x801308DC };
                if b_taken { return; }
            }
            0x801308DC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801308F4 } else { 0x801308E4 };
                if b_taken { return; }
            }
            0x801308E4 => {
                p.cycles += 2;
                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80130908 } else { 0x801308EC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801308ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801308EC => {
                p.cycles += 2;
                p.pc = 0x80130930;
            }
            0x801308F4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80130930 } else { 0x80130900 };
            }
            0x80130900 => {
                p.cycles += 2;
                p.pc = 0x80130918;
            }
            0x80130908 => {
                p.cycles += 4;
                p.r[18] = 0x80130000;
                p.r[18] = p.r[18].wrapping_add(0xFFFFE908);
                p.pc = 0x80130930;
            }
            0x80130918 => {
                p.cycles += 4;
                p.r[18] = 0x80130000;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFD30);
                p.pc = 0x80130930;
            }
            0x80130928 => {
                p.cycles += 2;
                p.r[18] = 0x80130000;
                p.r[18] = p.r[18].wrapping_add(0xFFFFF5F8);
                p.pc = 0x80130930;
            }
            0x80130930 => {
                p.cycles += 10;
                p.r[16] = 0x80160000;
                p.r[16] = p.r[16].wrapping_add(0x0000303C);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0x80130000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFDF84);
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDE3C);
                p.r[31] = 0x80130958;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0;
                return;
            }
            0x80130958 => {
                p.cycles += 9;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFB50);
                p.r[7] = 0u32 | 0x50;
                p.r[2] = 0u32 | 0xAA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x8013097C;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34;
                return;
            }
            0x8013097C => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC8;
                p.r[7] = 0u32 | 0xC8;
                p.r[2] = 0u32 | 0xC8;
                p.r[31] = 0x80130998;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x801538A8;
                return;
            }
            0x80130998 => {
                p.cycles += 7;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0x64;
                p.r[7] = 0u32 | 0x64;
                p.r[2] = 0u32 | 0x64;
                p.r[31] = 0x801309B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x801538A8;
                return;
            }
            0x801309B4 => {
                p.cycles += 6;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801309CC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801538A8;
                return;
            }
            0x801309CC => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xD2;
                p.r[31] = 0x801309E0;
                p.r[7] = 0u32 | 0x3C;
                p.pc = 0x801536F4;
                return;
            }
            0x801309E0 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x1;
                p.r[6] = 0u32 | 0xD2;
                p.r[31] = 0x801309F4;
                p.r[7] = 0u32 | 0x3C;
                p.pc = 0x801536F4;
                return;
            }
            0x801309F4 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0u32 | 0xD2;
                p.r[31] = 0x80130A08;
                p.r[7] = 0u32 | 0x3C;
                p.pc = 0x801536F4;
                return;
            }
            0x80130A08 => {
                p.cycles += 5;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0u32 | 0x64;
                p.r[6] = 0u32 | 0x64;
                p.r[31] = 0x80130A1C;
                p.r[7] = 0u32 | 0x64;
                p.pc = 0x80153964;
                return;
            }
            0x80130A1C => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000050);
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFF44);
                p.r[6] = 0x80040000;
                p.r[31] = 0x80130A34;
                p.r[6] = p.r[6] | 0x8270;
                p.pc = 0x80121FA8;
                return;
            }
            0x80130A34 => {
                p.cycles += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.r[4].wrapping_add(0x0000475C);
                p.r[31] = 0x80130A44;
                p.pc = 0x8013793C;
                return;
            }
            0x80130A44 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if p.r[3] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80130A9C } else { 0x80130A54 };
                if b_taken { return; }
            }
            0x80130A54 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000003BC));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x80130A6C => {
                p.cycles += 4;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x00001EEC);
                p.r[23] = p.r[29].wrapping_add(0x00000080);
                p.pc = 0x80130AA8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80130a7c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80130A7C => {
                p.cycles += 4;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x000034E8);
                p.r[23] = p.r[29].wrapping_add(0x00000080);
                p.pc = 0x80130AA8;
            }
            0x80130A8C => {
                p.cycles += 4;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0x000034C0);
                p.r[23] = p.r[29].wrapping_add(0x00000080);
                p.pc = 0x80130AA8;
            }
            0x80130A9C => {
                p.cycles += 3;
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDF84);
                p.r[23] = p.r[29].wrapping_add(0x00000080);
                p.pc = 0x80130AA8;
            }
            0x80130AA8 => {
                p.cycles += 4;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2329;
                p.r[31] = 0x80130AB8;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80137F60;
                return;
            }
            0x80130AB8 => {
                p.cycles += 5;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFDA8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130ACC;
                p.r[7] = 0u32 | 0x2D0;
                p.pc = 0x80123E1C;
                return;
            }
            0x80130ACC => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x80130AD8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80130AD8 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x80130AE4;
                p.r[5] = 0u32 | 0xFFE;
                p.pc = 0x80123E5C;
                return;
            }
            0x80130AE4 => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x80130AF0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80130AF0 => {
                p.cycles += 6;
                p.r[21] = p.r[29].wrapping_add(0x000000B8);
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232A;
                p.r[6] = 0u32 | 0x1;
                p.r[31] = 0x80130B08;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80137F60;
                return;
            }
            0x80130B08 => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x258;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130B1C;
                p.r[7] = 0u32 | 0x218;
                p.pc = 0x80123E1C;
                return;
            }
            0x80130B1C => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80130B28;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80130B28 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80130B34;
                p.r[5] = 0u32 | 0xFFE;
                p.pc = 0x80123E5C;
                return;
            }
            0x80130B34 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80130B40;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80130B40 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x000000F0);
                p.w32(p.r[29].wrapping_add(0x00000730), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0u32 | 0x232C;
                p.r[31] = 0x80130B58;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80130B58 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0u32.wrapping_add(0xFFFFFF00);
                p.r[6] = 0u32.wrapping_add(0xFFFFFD80);
                p.r[31] = 0x80130B6C;
                p.r[7] = 0u32.wrapping_add(0xFFFFFF10);
                p.pc = 0x80123E1C;
                return;
            }
            0x80130B6C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xAA;
                p.r[31] = 0x80130B80;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E08;
                return;
            }
            0x80130B80 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000128);
                p.w32(p.r[29].wrapping_add(0x00000738), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0u32 | 0x232C;
                p.r[31] = 0x80130B98;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80130B98 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0u32 | 0x100;
                p.r[6] = 0u32.wrapping_add(0xFFFFFD80);
                p.r[31] = 0x80130BAC;
                p.r[7] = 0u32.wrapping_add(0xFFFFFF10);
                p.pc = 0x80123E1C;
                return;
            }
            0x80130BAC => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0xAA;
                p.r[31] = 0x80130BC0;
                p.r[7] = 0u32 | 0x800;
                p.pc = 0x80123E08;
                return;
            }
            0x80130BC0 => {
                p.cycles += 5;
                p.r[18] = p.r[29].wrapping_add(0x00000160);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232D;
                p.r[31] = 0x80130BD4;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80130bd4(p: &mut Psx) {
    match p.pc {
            0x80130BD4 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFC40);
                p.r[31] = 0x80130BE8;
                p.r[7] = 0u32.wrapping_add(0xFFFFFFD8);
                p.pc = 0x80123E1C;
                return;
            }
            0x80130BE8 => {
                p.cycles += 5;
                p.r[22] = p.r[29].wrapping_add(0x00000198);
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232E;
                p.r[31] = 0x80130BFC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80130BFC => {
                p.cycles += 5;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFCE0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130C10;
                p.r[7] = 0u32 | 0x198;
                p.pc = 0x80123E1C;
                return;
            }
            0x80130C10 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x80130C1C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80130C1C => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x80130C28;
                p.r[5] = 0u32 | 0xFFE;
                p.pc = 0x80123E5C;
                return;
            }
            0x80130C28 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x80130C34;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80130C34 => {
                p.cycles += 5;
                p.r[20] = p.r[29].wrapping_add(0x000001D0);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x232F;
                p.r[31] = 0x80130C48;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E98;
                return;
            }
            0x80130C48 => {
                p.cycles += 5;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0xFFFFFCE0);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130C5C;
                p.r[7] = 0u32 | 0x198;
                p.pc = 0x80123E1C;
                return;
            }
            0x80130C5C => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80130C68;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80130C68 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80130C74;
                p.r[5] = 0u32 | 0xFFE;
                p.pc = 0x80123E5C;
                return;
            }
            0x80130C74 => {
                p.cycles += 3;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80130C80;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80130C80 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000208);
                p.w32(p.r[29].wrapping_add(0x00000740), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0u32 | 0x2330;
                p.r[31] = 0x80130C98;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123E98;
                return;
            }
            0x80130C98 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[5] = 0u32 | 0x3C0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130CAC;
                p.r[7] = 0u32 | 0x238;
                p.pc = 0x80123E1C;
                return;
            }
            0x80130CAC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x80130CB8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80130CB8 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x80130CC4;
                p.r[5] = 0u32 | 0xFFE;
                p.pc = 0x80123E5C;
                return;
            }
            0x80130CC4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x80130CD0;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80130CD0 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000240);
                p.w32(p.r[29].wrapping_add(0x00000748), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0u32 | 0x2331;
                p.r[31] = 0x80130CE8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E98;
                return;
            }
            0x80130CE8 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[5] = 0u32.wrapping_add(0xFFFFFC40);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80130CFC;
                p.r[7] = 0u32 | 0x238;
                p.pc = 0x80123E1C;
                return;
            }
            0x80130CFC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[31] = 0x80130D08;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E74;
                return;
            }
            0x80130D08 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[31] = 0x80130D14;
                p.r[5] = 0u32 | 0xFFE;
                p.pc = 0x80123E5C;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80130d14(p: &mut Psx) {
    match p.pc {
            0x80130D14 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[31] = 0x80130D20;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E3C;
                return;
            }
            0x80130D20 => {
                p.cycles += 14;
                p.r[9] = p.r[29].wrapping_add(0x00000278);
                p.w32(p.r[29].wrapping_add(0x00000750), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000D10);
                p.r[7] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0xA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0xCD;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.r[31] = 0x80130D58;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x801373EC;
                return;
            }
            0x80130D58 => {
                p.cycles += 7;
                p.r[9] = p.r[29].wrapping_add(0x000002C0);
                p.w32(p.r[29].wrapping_add(0x00000758), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[19] = 0x80160000;
                p.r[19] = p.r[19].wrapping_add(0x0000303C);
                p.r[31] = 0x80130D74;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80137B8C;
                return;
            }
            0x80130D74 => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x000002D0);
                p.w32(p.r[29].wrapping_add(0x00000760), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[31] = 0x80130D88;
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80137B34;
                return;
            }
            0x80130D88 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000002E0);
                p.w32(p.r[29].wrapping_add(0x00000768), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = 0u32 | 0x7D0;
                p.r[31] = 0x80130DAC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8012DB10;
                return;
            }
            0x80130DAC => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000320);
                p.w32(p.r[29].wrapping_add(0x00000770), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80130DC4;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123870;
                return;
            }
            0x80130DC4 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000338);
                p.w32(p.r[29].wrapping_add(0x00000778), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80130DDC;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80123870;
                return;
            }
            0x80130DDC => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000350);
                p.w32(p.r[29].wrapping_add(0x00000780), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80130DF4;
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x80123870;
                return;
            }
            0x80130DF4 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000368);
                p.w32(p.r[29].wrapping_add(0x00000788), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000D04);
                p.r[31] = 0x80130E14;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x8013775C;
                return;
            }
            0x80130E14 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000380);
                p.w32(p.r[29].wrapping_add(0x00000790), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[6] = 0x80180000;
                p.r[6] = p.r[6].wrapping_add(0x00000D05);
                p.r[31] = 0x80130E34;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x8013775C;
                return;
            }
            0x80130E34 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000398);
                p.w32(p.r[29].wrapping_add(0x00000798), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x28;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0xF;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130E5C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x80130E5C => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000003B8);
                p.w32(p.r[29].wrapping_add(0x000007A0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130E80;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x80130E80 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000003D8);
                p.w32(p.r[29].wrapping_add(0x000007A8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80130EA0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80130EA0 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000003F8);
                p.w32(p.r[29].wrapping_add(0x000007B0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80130EC0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80130EC0 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000418);
                p.w32(p.r[29].wrapping_add(0x000007B8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80130EE0;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80130EE0 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000438);
                p.w32(p.r[29].wrapping_add(0x000007C0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80130F00;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64;
                return;
            }
            0x80130F00 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000458);
                p.w32(p.r[29].wrapping_add(0x000007C8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x100;
                p.r[16] = 0u32 | 0x10;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130F28;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x80130F28 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000478);
                p.w32(p.r[29].wrapping_add(0x000007D0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x100;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130F4C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x80130F4C => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000498);
                p.w32(p.r[29].wrapping_add(0x000007D8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x14;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80130F74;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x801239CC;
                return;
            }
            0x80130F74 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000004B8);
                p.w32(p.r[29].wrapping_add(0x000007E0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFEC0);
                p.r[7] = 0u32.wrapping_add(0xFFFFFC40);
                p.r[17] = 0u32.wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x80130F9C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80130f9c(p: &mut Psx) {
    match p.pc {
            0x80130F9C => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x000004D8);
                p.w32(p.r[29].wrapping_add(0x000007E8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x140;
                p.r[7] = 0u32.wrapping_add(0xFFFFFC40);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.r[31] = 0x80130FC0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8;
                return;
            }
            0x80130FC0 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000004F8);
                p.w32(p.r[29].wrapping_add(0x000007F0), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007F0));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFD80);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x80130FE8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123AC8;
                return;
            }
            0x80130FE8 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000518);
                p.w32(p.r[29].wrapping_add(0x000007F8), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x000007F8));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x800;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013100C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A74;
                return;
            }
            0x8013100C => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x00000538);
                p.w32(p.r[29].wrapping_add(0x00000800), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFE0);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80131034;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x80131034 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000558);
                p.w32(p.r[29].wrapping_add(0x00000808), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0xFFFFFFE0);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x80131058;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x80131058 => {
                p.cycles += 9;
                p.r[9] = p.r[29].wrapping_add(0x00000578);
                p.w32(p.r[29].wrapping_add(0x00000810), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x20;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013107C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8013107C => {
                p.cycles += 8;
                p.r[17] = p.r[29].wrapping_add(0x00000598);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x20;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013109C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x8013109C => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000005B8);
                p.w32(p.r[29].wrapping_add(0x00000818), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFE0);
                p.r[2] = 0u32 | 0x8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801310C4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x801310C4 => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000005D8);
                p.w32(p.r[29].wrapping_add(0x00000820), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFEC0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801310EC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.pc = 0x80123A20;
                return;
            }
            0x801310EC => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000005F8);
                p.w32(p.r[29].wrapping_add(0x00000828), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000828));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[16] = 0x80130000;
                p.r[16] = p.r[16].wrapping_add(0xFFFFCC10);
                p.r[31] = 0x80131114;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64;
                return;
            }
            0x80131114 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000618);
                p.w32(p.r[29].wrapping_add(0x00000830), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000830));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80131134;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64;
                return;
            }
            0x80131134 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000638);
                p.w32(p.r[29].wrapping_add(0x00000838), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000838));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131154;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80123B64;
                return;
            }
            0x80131154 => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000658);
                p.w32(p.r[29].wrapping_add(0x00000840), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8013116C;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80137288;
                return;
            }
            0x8013116C => {
                p.cycles += 6;
                p.r[9] = p.r[29].wrapping_add(0x00000670);
                p.w32(p.r[29].wrapping_add(0x00000848), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.r[31] = 0x80131184;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80137288;
                return;
            }
            0x80131184 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x00000688);
                p.w32(p.r[29].wrapping_add(0x00000850), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDD0C);
                p.r[31] = 0x801311A4;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80136FB8;
                return;
            }
            0x801311A4 => {
                p.cycles += 8;
                p.r[9] = p.r[29].wrapping_add(0x000006A8);
                p.w32(p.r[29].wrapping_add(0x00000858), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000858));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[7] = 0x80130000;
                p.r[7] = p.r[7].wrapping_add(0xFFFFDD38);
                p.r[31] = 0x801311C4;
                p.r[6] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80136FB8;
                return;
            }
            0x801311C4 => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x000006C8);
                p.w32(p.r[29].wrapping_add(0x00000860), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000860));
                p.r[31] = 0x801311D8;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.pc = 0x80137C84;
                return;
            }
            0x801311D8 => {
                p.cycles += 5;
                p.r[9] = p.r[29].wrapping_add(0x000006D8);
                p.w32(p.r[29].wrapping_add(0x00000868), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000868));
                p.r[31] = 0x801311EC;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80137CF0;
                return;
            }
            0x801311EC => {
                p.cycles += 10;
                p.r[9] = p.r[29].wrapping_add(0x000006E8);
                p.w32(p.r[29].wrapping_add(0x00000870), p.r[9]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[6] = 0u32 | 0x1C;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000878), p.r[18]);
                p.r[31] = 0x80131214;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            0x80131214 => {
                p.cycles += 8;
                p.r[16] = p.r[29].wrapping_add(0x00000708);
                p.r[5] = 0x80180000;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000BC8));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1D;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131234;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80131234(p: &mut Psx) {
    match p.pc {
            0x80131234 => {
                p.cycles += 4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.r[31] = 0x80131244;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80137E50;
                return;
            }
            0x80131244 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80131250;
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x80131250 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8013125C;
                p.r[5] = p.r[21].wrapping_add(0u32);
                p.pc = 0x80122534;
                return;
            }
            0x8013125C => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000730));
                p.r[31] = 0x80131268;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80131268 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[31] = 0x80131274;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80131274 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131280;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80131280 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x8013128C;
                p.r[5] = p.r[22].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x8013128C => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80131298;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x80131298 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[31] = 0x801312A4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x801312A4 => {
                p.cycles += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000740));
                p.r[31] = 0x801312B0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x801312B0 => {
                p.cycles += 5;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000748));
                p.r[30] = 0x80160000;
                p.r[30] = p.r[30].wrapping_add(0x0000475C);
                p.r[31] = 0x801312C4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x801224F4;
                return;
            }
            0x801312C4 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801312E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801312E0 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801312FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801312FC => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131318;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131318 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000758));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131334;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131334 => {
                p.cycles += 6;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013134C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8013134C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80131368;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131368 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131384;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131384 => {
                p.cycles += 6;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013139C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x8013139C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801313B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801313b8(p: &mut Psx) {
    match p.pc {
            0x801313B8 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801313D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801313D4 => {
                p.cycles += 6;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x11;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801313EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x801313EC => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = 0u32 | 0x11;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131408;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131408 => {
                p.cycles += 6;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x12;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131420;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x80131420 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000790));
                p.r[5] = 0u32 | 0x12;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013143C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013143C => {
                p.cycles += 6;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131454;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x80131454 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80131470;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131470 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[5] = 0u32 | 0xF;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013148C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013148C => {
                p.cycles += 6;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801314A4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x80122574;
                return;
            }
            0x801314A4 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801314C0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801314C0 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000780));
                p.r[5] = 0u32 | 0x10;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801314DC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801314DC => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801314F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801314F8 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131514;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131514 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000828));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131530;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131530 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013154C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013154C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131568;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131568 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131584;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131584 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801315A0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801315A0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801315BC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801315BC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801315D8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801315d8(p: &mut Psx) {
    match p.pc {
            0x801315D8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000798));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801315F4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801315F4 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131610;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131610 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013162C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013162C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007B0));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131648;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131648 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131664;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131664 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000860));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131680;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131680 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000868));
                p.r[5] = 0u32 | 0x3;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013169C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013169C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000860));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801316B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801316B8 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000868));
                p.r[5] = 0u32 | 0xE;
                p.r[6] = p.r[23].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801316D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801316D4 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801316F0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801316F0 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0u32 | 0x7;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013170C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013170C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131728;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131728 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0u32 | 0x8;
                p.r[6] = p.r[21].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131744;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131744 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131760;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131760 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x8013177C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013177C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80131798;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131798 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801317B4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801317B4 => {
                p.cycles += 6;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x9;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801317CC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574;
                return;
            }
            0x801317CC => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000830));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801317E8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801317E8 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131804;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80131804(p: &mut Psx) {
    match p.pc {
            0x80131804 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131820;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131820 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013183C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013183C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131858;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131858 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[5] = 0u32 | 0x2;
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131874;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131874 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131890;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131890 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000810));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801318AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801318AC => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801318C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801318C8 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x801318E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801318E4 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80131900;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131900 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x8013191C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013191C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[5] = 0u32 | 0xA;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131938;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131938 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000828));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131954;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131954 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131970;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131970 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x8013198C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x8013198C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801319A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801319A8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007E8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x801319C4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801319C4 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000808));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801319E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801319E0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x801319FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x801319FC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000800));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131A18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131A18 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000858));
                p.r[5] = 0u32 | 0xB;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131A34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80131a34(p: &mut Psx) {
    match p.pc {
            0x80131A34 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000870));
                p.r[5] = 0u32 | 0xB;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131A50;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131A50 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[5] = 0u32 | 0xB;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80131A6C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131A6C => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[5] = 0u32 | 0xB;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0x1;
                p.r[31] = 0x80131A88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131A88 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[5] = 0u32 | 0xB;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131AA4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131AA4 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[5] = 0u32 | 0xB;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131AC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131AC0 => {
                p.cycles += 7;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[5] = 0u32 | 0xB;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131ADC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131ADC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000838));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131AF8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131AF8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000840));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131B14;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131B14 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000848));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131B30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131B30 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007F0));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131B4C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131B4C => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007F8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131B68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131B68 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000820));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131B84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131B84 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131BA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131BA0 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131BBC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131BBC => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000818));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000850));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32 | 0x2;
                p.r[31] = 0x80131BD8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131BD8 => {
                p.cycles += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000768));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000778));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x2;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131BF4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x80122574;
                return;
            }
            0x80131BF4 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFF58);
                p.r[31] = 0x80131C04;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80122750;
                return;
            }
            0x80131C04 => {
                p.cycles += 2;
                p.r[31] = 0x80131C0C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x80121FE8;
                return;
            }
            0x80131C0C => {
                p.cycles += 2;
                p.r[31] = 0x80131C14;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x801378F4;
                return;
            }
            0x80131C14 => {
                p.cycles += 3;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[31] = 0x80131C20;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80137924;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80131c20(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80131C20 => {
                p.cycles += 4;
                p.r[16] = p.r[16] & 0xFF;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.r[16] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80131E98 } else { 0x80131C30 };
                if b_taken { return; }
            }
            0x80131C30 => {
                p.cycles += 2;
                p.r[31] = 0x80131C38;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x80131C38 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x4;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x80131C58 } else { 0x80131C44 };
            }
            0x80131C44 => {
                p.cycles += 2;
                p.r[31] = 0x80131C4C;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x8013793C;
                return;
            }
            0x80131C4C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[29].wrapping_add(0x000002E0);
                p.pc = if b_taken { 0x80131C74 } else { 0x80131C58 };
            }
            0x80131C58 => {
                p.cycles += 2;
                p.r[31] = 0x80131C60;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x801378F4;
                return;
            }
            0x80131C60 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80131C70 } else { 0x80131C6C };
            }
            0x80131C6C => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x80131C70;
            }
            0x80131C70 => {
                p.cycles += 1;
                p.r[4] = p.r[29].wrapping_add(0x000002E0);
                p.pc = 0x80131C74;
            }
            0x80131C74 => {
                p.cycles += 2;
                p.r[31] = 0x80131C7C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x801374B0;
                return;
            }
            0x80131C7C => {
                p.cycles += 4;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000340));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131C8C;
                p.pc = 0x80122078;
                return;
            }
            0x80131C8C => {
                p.cycles += 2;
                p.r[31] = 0x80131C94;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80122B34;
                return;
            }
            0x80131C94 => {
                p.cycles += 3;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80131CA0;
                p.w32(p.r[29].wrapping_add(0x00000728), p.r[2]);
                p.pc = 0x80137F1C;
                return;
            }
            0x80131CA0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80131E6C } else { 0x80131CA8 };
                if b_taken { return; }
            }
            0x80131CA8 => {
                p.cycles += 2;
                p.r[31] = 0x80131CB0;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x80131CB0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[23];
                p.pc = if b_taken { 0x80131D34 } else { 0x80131CB8 };
                if b_taken { return; }
            }
            0x80131CB8 => {
                p.cycles += 2;
                p.r[31] = 0x80131CC0;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x801378F4;
                return;
            }
            0x80131CC0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131CCC;
                p.r[16] = p.r[2] & 0xFF;
                p.pc = 0x801220B0;
                return;
            }
            0x80131CCC => {
                p.cycles += 4;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80131CDC;
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801378A4;
                return;
            }
            0x80131CDC => {
                p.cycles += 2;
                p.r[31] = 0x80131CE4;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.pc = 0x801378F4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80131ce4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80131CE4 => {
                p.cycles += 4;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[2] = p.r[2] & 0xFF;
                p.r[31] = 0x80131CF4;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.pc = 0x80137900;
                return;
            }
            0x80131CF4 => {
                p.cycles += 5;
                p.r[4] = p.r[29].wrapping_add(0x00000198);
                p.r[5] = 0u32 | 0x320;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131D08;
                p.r[7] = 0u32 | 0x198;
                p.pc = 0x80123E1C;
                return;
            }
            0x80131D08 => {
                p.cycles += 5;
                p.r[4] = p.r[29].wrapping_add(0x000001D0);
                p.r[5] = 0u32 | 0x320;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131D1C;
                p.r[7] = 0u32 | 0x198;
                p.pc = 0x80123E1C;
                return;
            }
            0x80131D1C => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000208);
                p.r[31] = 0x80131D28;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80123E8C;
                return;
            }
            0x80131D28 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000240);
                p.r[31] = 0x80131D34;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E8C;
                return;
            }
            0x80131D34 => {
                p.cycles += 2;
                p.r[31] = 0x80131D3C;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x80137E5C;
                return;
            }
            0x80131D3C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[21];
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = if b_taken { 0x80131DE8 } else { 0x80131D44 };
            }
            0x80131D44 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131D50;
                p.pc = 0x801220B0;
                return;
            }
            0x80131D50 => {
                p.cycles += 16;
                p.r[3] = 0x92490000;
                p.r[3] = p.r[3] | 0x2493;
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
                p.pc = 0x80121BAC;
                return;
            }
            0x80131D90 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000878));
                p.r[31] = 0x80131D9C;
                p.pc = 0x801220B0;
                return;
            }
            0x80131D9C => {
                p.cycles += 7;
                p.r[3] = 0x80160000;
                p.r[3] = p.r[3].wrapping_add(0x00004868);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[31] = 0x80131DB8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C64;
                return;
            }
            0x80131DB8 => {
                p.cycles += 6;
                p.r[4] = 0u32 | 0x1;
                p.r[5] = 0x80040000;
                p.r[5] = p.r[5] | 0x8270;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131DD0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x80121C8C;
                return;
            }
            0x80131DD0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131DDC;
                p.r[5] = 0u32 | 0x708;
                p.pc = 0x801291CC;
                return;
            }
            0x80131DDC => {
                p.cycles += 2;
                p.r[31] = 0x80131DE4;
                p.r[4] = p.r[29].wrapping_add(0x00000050);
                p.pc = 0x80121FE8;
                return;
            }
            0x80131DE4 => {
                p.cycles += 1;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.pc = 0x80131DE8;
            }
            0x80131DE8 => {
                p.cycles += 4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFDA8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131DF8;
                p.r[7] = 0u32 | 0x2D0;
                p.pc = 0x80123E1C;
                return;
            }
            0x80131DF8 => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[5] = 0u32 | 0x258;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[31] = 0x80131E0C;
                p.r[7] = 0u32 | 0x218;
                p.pc = 0x80123E1C;
                return;
            }
            0x80131E0C => {
                p.cycles += 3;
                p.r[4] = p.r[23].wrapping_add(0u32);
                p.r[31] = 0x80131E18;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80122078;
                return;
            }
            0x80131E18 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80131E24;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80122078;
                return;
            }
            0x80131E24 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000198);
                p.r[31] = 0x80131E30;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x80123E8C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

