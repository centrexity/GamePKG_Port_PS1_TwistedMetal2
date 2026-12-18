// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E42A4 {
        if v_pc >= 0x800E3534 && v_pc <= 0x800E36D0 { f_800e3534(p); return; }
        if v_pc >= 0x800E36D8 && v_pc <= 0x800E38A8 { f_800e36d8(p); return; }
        if v_pc >= 0x800E38B8 && v_pc <= 0x800E3A70 { f_800e38b8(p); return; }
        if v_pc >= 0x800E3A8C && v_pc <= 0x800E3C34 { f_800e3a8c(p); return; }
        if v_pc >= 0x800E3C3C && v_pc <= 0x800E3DFC { f_800e3c3c(p); return; }
        if v_pc >= 0x800E3E00 && v_pc <= 0x800E3F10 { f_800e3e00(p); return; }
        if v_pc >= 0x800E3F14 && v_pc <= 0x800E40DC { f_800e3f14(p); return; }
        if v_pc >= 0x800E4124 && v_pc <= 0x800E4294 { f_800e4124(p); return; }
    } else {
        if v_pc >= 0x800E42A4 && v_pc <= 0x800E4470 { f_800e42a4(p); return; }
        if v_pc >= 0x800E4478 && v_pc <= 0x800E4570 { f_800e4478(p); return; }
        if v_pc >= 0x800E4580 && v_pc <= 0x800E4690 { f_800e4580(p); return; }
        if v_pc >= 0x800E46AC && v_pc <= 0x800E4894 { f_800e46ac(p); return; }
        if v_pc >= 0x800E489C && v_pc <= 0x800E49AC { f_800e489c(p); return; }
        if v_pc >= 0x800E49BC && v_pc <= 0x800E4AF8 { f_800e49bc(p); return; }
        if v_pc >= 0x800E4B04 && v_pc <= 0x800E4C5C { f_800e4b04(p); return; }
        if v_pc >= 0x800E4C74 && v_pc <= 0x800E4D84 { f_800e4c74(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800e3534(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E3534 => {
                p.cycles += 2;
                p.pc = 0x800E356C;
            }
            0x800E353C => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000282)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000035A)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000034C);
                p.pc = if b_taken { 0x800E356C } else { 0x800E3560 };
            }
            0x800E3560 => {
                p.cycles += 3;
                p.r[5] = p.r[16].wrapping_add(0x00000274);
                p.r[31] = 0x800E356C;
                p.r[6] = 0u32 | 0x24;
                p.pc = 0x80138878;
                return;
            }
            0x800E356C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[23].wrapping_add(0x000000B4));
                p.r[21] = p.r[21].wrapping_add(0x00000024);
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000024);
                p.pc = if b_taken { 0x800E3348 } else { 0x800E3584 };
                if b_taken { return; }
            }
            0x800E3584 => {
                p.cycles += 7;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000034C)) as u32;
                                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E35AC } else { 0x800E35A0 };
            }
            0x800E35A0 => {
                p.cycles += 3;
                p.w16(p.r[17].wrapping_add(0x00000010), 0u32 as u16);
                p.pc = 0x800E35C0;
            }
            0x800E35AC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                p.pc = 0x800E35C0;
            }
            0x800E35C0 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E35F4 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000014)) as u32;
                p.r[19] = p.r[5].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E3628;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CFD0;
                return;
            }
            0x800E3628 => {
                p.cycles += 3;
                p.r[3] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x800E37DC } else { 0x800E3634 };
                if b_taken { return; }
            }
            0x800E3634 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[20] = p.r[3].wrapping_add(0x00000234);
                p.pc = if b_taken { 0x800E364C } else { 0x800E3644 };
            }
            0x800E3644 => {
                p.cycles += 2;
                p.r[18] = p.r[3].wrapping_add(0x000006DC);
                p.pc = 0x800E3654;
            }
            0x800E364C => {
                p.cycles += 2;
                p.r[20] = p.r[3].wrapping_add(0x000000D8);
                p.r[18] = p.r[3].wrapping_add(0x0000071C);
                p.pc = 0x800E3654;
            }
            0x800E3654 => {
                p.cycles += 9;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x000000C4));
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000001A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 16;
                let b_taken = (p.r[3] as i32) >= 0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = if b_taken { 0x800E3680 } else { 0x800E3678 };
            }
            0x800E3678 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800E3680;
            }
            0x800E3680 => {
                p.cycles += 2;
                p.r[31] = 0x800E3688;
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E3688 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = 0u32 | 0x800;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E36A4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E36A4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E36BC;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E36BC => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[3] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < -1024 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E36D8 } else { 0x800E36D0 };
                if b_taken { return; }
            }
            0x800E36D0 => {
                p.cycles += 2;
                p.r[17] = 0u32 | 0x1;
                p.pc = 0x800E36F4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e36d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E36D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E36E8 } else { 0x800E36E0 };
            }
            0x800E36E0 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E36F4;
            }
            0x800E36E8 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[17] = 0u32 | 0x3;
                p.pc = if b_taken { 0x800E36F4 } else { 0x800E36F0 };
            }
            0x800E36F0 => {
                p.cycles += 1;
                p.r[17] = 0u32 | 0x2;
                p.pc = 0x800E36F4;
            }
            0x800E36F4 => {
                p.cycles += 8;
                p.r[16] = p.r[17] << 3;
                p.r[16] = p.r[16].wrapping_add(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[20]);
                p.r[4] = p.r[16].wrapping_add(0x0000019C);
                p.r[5] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x800E3714;
                p.r[6] = 0u32 | 0x24;
                p.pc = 0x80138878;
                return;
            }
            0x800E3714 => {
                p.cycles += 5;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x0000019D), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x0000019F), p.r[17] as u8);
                p.r[31] = 0x800E3728;
                p.r[19] = 0x51EB0000;
                p.pc = 0x8015531C;
                return;
            }
            0x800E3728 => {
                p.cycles += 20;
                p.r[19] = p.r[19] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[19]);
                p.r[4] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3784 } else { 0x800E3778 };
            }
            0x800E3778 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.pc = 0x800E37C0;
            }
            0x800E3784 => {
                p.cycles += 2;
                p.r[31] = 0x800E378C;
                p.pc = 0x8015531C;
                return;
            }
            0x800E378C => {
                p.cycles += 13;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[19]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.pc = 0x800E37C0;
            }
            0x800E37C0 => {
                p.cycles += 7;
                p.w16(p.r[16].wrapping_add(0x000001A2), p.r[2] as u16);
                p.r[2] = p.r[17] << 3;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[20].wrapping_add(p.r[2]);
                p.w16(p.r[2].wrapping_add(0x000001A8), p.r[3] as u16);
                p.pc = 0x800E37DC;
            }
            0x800E37DC => {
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
            0x800E3800 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF68);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[16] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000008C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[19]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[18]);
                p.pc = if b_taken { 0x800E3854 } else { 0x800E3838 };
            }
            0x800E3838 => {
                p.cycles += 7;
                p.r[19] = p.r[17].wrapping_add(0x00000234);
                p.r[23] = p.r[17].wrapping_add(0x0000009C);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000000)) as u32;
                p.r[22] = p.r[17].wrapping_add(0x0000014C);
                p.r[20] = p.r[17].wrapping_add(0x000006DC);
                p.r[18] = p.r[17].wrapping_add(0x000005A4);
                p.pc = 0x800E386C;
            }
            0x800E3854 => {
                p.cycles += 6;
                p.r[19] = p.r[17].wrapping_add(0x000000D8);
                p.r[23] = p.r[17].wrapping_add(0x0000006C);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[17].wrapping_add(0x000004FC);
                p.r[20] = p.r[17].wrapping_add(0x0000071C);
                p.r[18] = p.r[17].wrapping_add(0x000005E4);
                p.pc = 0x800E386C;
            }
            0x800E386C => {
                p.cycles += 6;
                p.r[2] = p.r[2] << 16;
                p.r[21] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3898 } else { 0x800E3884 };
            }
            0x800E3884 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3898 } else { 0x800E3894 };
            }
            0x800E3894 => {
                p.cycles += 1;
                p.w8(p.r[19].wrapping_add(0x0000034C), 0u32 as u8);
                p.pc = 0x800E3898;
            }
            0x800E3898 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E402C } else { 0x800E38A8 };
                if b_taken { return; }
            }
            0x800E38A8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E39A0 } else { 0x800E38B8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e38b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E38B8 => {
                p.cycles += 6;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = if b_taken { 0x800E3920 } else { 0x800E38D0 };
            }
            0x800E38D0 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E391C } else { 0x800E38E4 };
            }
            0x800E38E4 => {
                p.cycles += 3;
                p.r[5] = p.r[16] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.pc = if b_taken { 0x800E3928 } else { 0x800E38F0 };
            }
            0x800E38F0 => {
                p.cycles += 2;
                p.r[31] = 0x800E38F8;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011D280;
                return;
            }
            0x800E38F8 => {
                p.cycles += 9;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                p.r[6] = p.r[19].wrapping_add(0x00000364);
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E391C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x800E5628;
                return;
            }
            0x800E391C => {
                p.cycles += 1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x800E3920;
            }
            0x800E3920 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E3970 } else { 0x800E3928 };
            }
            0x800E3928 => {
                p.cycles += 2;
                p.r[31] = 0x800E3930;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E17DC;
                return;
            }
            0x800E3930 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000358)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x6AA;
                p.pc = if b_taken { 0x800E3968 } else { 0x800E394C };
            }
            0x800E394C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000358)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < -1706 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_add(0xFFFFF956);
                p.pc = if b_taken { 0x800E396C } else { 0x800E3968 };
            }
            0x800E3968 => {
                p.cycles += 1;
                p.w16(p.r[19].wrapping_add(0x00000358), p.r[2] as u16);
                p.pc = 0x800E396C;
            }
            0x800E396C => {
                p.cycles += 1;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E3970;
            }
            0x800E3970 => {
                p.cycles += 10;
                p.r[7] = p.r16(p.r[19].wrapping_add(0x00000358)) as u32;
                p.r[5] = p.r[16] & 0xFF;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034F)) as u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = p.r[7] << 16;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[31] = 0x800E3998;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E4754;
                return;
            }
            0x800E3998 => {
                p.cycles += 2;
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.pc = 0x800E3A70;
            }
            0x800E39A0 => {
                p.cycles += 18;
                p.w8(p.r[19].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000354)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[20].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000352)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[16] = p.r[16] & 0xFF;
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[7] = p.r16(p.r[19].wrapping_add(0x00000358)) as u32;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[7] = p.r[7] << 16;
                p.r[31] = 0x800E39E8;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.pc = 0x800E4754;
                return;
            }
            0x800E39E8 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x800E39F4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8011D280;
                return;
            }
            0x800E39F4 => {
                p.cycles += 11;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[5] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                p.r[6] = p.r[19].wrapping_add(0x00000364);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000360)) as u32;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x800E3A20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800E5628;
                return;
            }
            0x800E3A20 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800E3A2C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800E46F4;
                return;
            }
            0x800E3A2C => {
                p.cycles += 17;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                p.r[4] = 0x2AAA0000;
                p.r[4] = p.r[4] | 0xAAAB;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = 0u32 | 0x1E;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.pc = 0x800E3A70;
            }
            0x800E3A70 => {
                p.cycles += 7;
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000356)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[16] = p.r[29].wrapping_add(0x00000050);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E3A8C;
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.pc = 0x801409D4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3a8c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E3A8C => {
                p.cycles += 8;
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000001A)) as u32;
                p.r[3] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 14) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E3AB0 } else { 0x800E3AAC };
            }
            0x800E3AAC => {
                p.cycles += 1;
                p.on_break(0x800E3AAC);
                return;
            }
            0x800E3AB0 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E3AC8 } else { 0x800E3ABC };
            }
            0x800E3ABC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E3AC8 } else { 0x800E3AC4 };
            }
            0x800E3AC4 => {
                p.cycles += 1;
                p.on_break(0x800E3AC4);
                return;
            }
            0x800E3AC8 => {
                p.cycles += 13;
                p.r[17] = p.lo;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000035A)) as u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000002);
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800E3AFC;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x800E3AFC => {
                p.cycles += 25;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034F)) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[3] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if p.r[3] < 0x00000006 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x800E3D60 } else { 0x800E3B60 };
                if b_taken { return; }
            }
            0x800E3B60 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB10));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x800E3B78 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                p.pc = if b_taken { 0x800E3B90 } else { 0x800E3B88 };
            }
            0x800E3B88 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800E3B94;
            }
            0x800E3B90 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[17]);
                p.pc = 0x800E3B94;
            }
            0x800E3B94 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000054));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000058));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000005C));
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E3CCC;
                return;
            }
            0x800E3BBC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                p.pc = if b_taken { 0x800E3BD4 } else { 0x800E3BCC };
            }
            0x800E3BCC => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[17]);
                p.pc = 0x800E3BD8;
            }
            0x800E3BD4 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800E3BD8;
            }
            0x800E3BD8 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000009C));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A0));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000A4));
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E3CCC;
                return;
            }
            0x800E3C00 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[23].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3C24 } else { 0x800E3C10 };
            }
            0x800E3C10 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x800E3C24;
            }
            0x800E3C24 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                p.pc = if b_taken { 0x800E3C3C } else { 0x800E3C34 };
                if b_taken { return; }
            }
            0x800E3C34 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[17]);
                p.pc = 0x800E3C40;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3c3c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E3C3C => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800E3C40;
            }
            0x800E3C40 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000012C));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000130));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000134));
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E3CCC;
            }
            0x800E3C68 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[23].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3C8C } else { 0x800E3C78 };
            }
            0x800E3C78 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x800E3C8C;
            }
            0x800E3C8C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000001F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32.wrapping_sub(p.r[17]);
                p.pc = if b_taken { 0x800E3CA4 } else { 0x800E3C9C };
            }
            0x800E3C9C => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800E3CA8;
            }
            0x800E3CA4 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[17]);
                p.pc = 0x800E3CA8;
            }
            0x800E3CA8 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000E4));
                                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000E8));
                                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000EC));
                p.r[2] = p.r[2] << 16;
                p.pc = 0x800E3CCC;
            }
            0x800E3CCC => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[3]);
                p.pc = 0x800E3ECC;
                return;
            }
            0x800E3CDC => {
                p.cycles += 33;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2] << 1;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x0000009C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000058));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000A0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.pc = 0x800E3ECC;
                return;
            }
            0x800E3D60 => {
                p.cycles += 15;
                p.r[2] = p.r[17] << 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000044), 0u32);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000046)) as u32;
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[3]);
                p.r[2] = p.r8(p.r[23].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3ECC } else { 0x800E3D9C };
                if b_taken { return; }
            }
            0x800E3D9C => {
                p.cycles += 2;
                p.r[31] = 0x800E3DA4;
                p.r[16] = 0u32.wrapping_add(0xFFFFFD80);
                p.pc = 0x8015531C;
                return;
            }
            0x800E3DA4 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E3DBC } else { 0x800E3DB8 };
            }
            0x800E3DB8 => {
                p.cycles += 1;
                p.on_break(0x800E3DB8);
                return;
            }
            0x800E3DBC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E3DD4 } else { 0x800E3DC8 };
            }
            0x800E3DC8 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E3DD4 } else { 0x800E3DD0 };
            }
            0x800E3DD0 => {
                p.cycles += 1;
                p.on_break(0x800E3DD0);
                return;
            }
            0x800E3DD4 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[31] = 0x800E3DE8;
                p.pc = 0x8015531C;
                return;
            }
            0x800E3DE8 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E3E00 } else { 0x800E3DFC };
                if b_taken { return; }
            }
            0x800E3DFC => {
                p.cycles += 1;
                p.on_break(0x800E3DFC);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3e00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E3E00 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E3E18 } else { 0x800E3E0C };
            }
            0x800E3E0C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E3E18 } else { 0x800E3E14 };
            }
            0x800E3E14 => {
                p.cycles += 1;
                p.on_break(0x800E3E14);
                return;
            }
            0x800E3E18 => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000074), p.r[2] as u16);
                p.r[31] = 0x800E3E2C;
                p.pc = 0x8015531C;
                return;
            }
            0x800E3E2C => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E3E44 } else { 0x800E3E40 };
            }
            0x800E3E40 => {
                p.cycles += 1;
                p.on_break(0x800E3E40);
                return;
            }
            0x800E3E44 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E3E5C } else { 0x800E3E50 };
            }
            0x800E3E50 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E3E5C } else { 0x800E3E58 };
            }
            0x800E3E58 => {
                p.cycles += 1;
                p.on_break(0x800E3E58);
                return;
            }
            0x800E3E5C => {
                p.cycles += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[31] = 0x800E3E70;
                p.pc = 0x8015531C;
                return;
            }
            0x800E3E70 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E3E88 } else { 0x800E3E84 };
            }
            0x800E3E84 => {
                p.cycles += 1;
                p.on_break(0x800E3E84);
                return;
            }
            0x800E3E88 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E3EA0 } else { 0x800E3E94 };
            }
            0x800E3E94 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E3EA0 } else { 0x800E3E9C };
            }
            0x800E3E9C => {
                p.cycles += 1;
                p.on_break(0x800E3E9C);
                return;
            }
            0x800E3EA0 => {
                p.cycles += 11;
                p.r[16] = p.lo;
                                p.w16(p.r[18].wrapping_add(0x00000104), p.r[16] as u16);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[20].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x800E3ECC;
            }
            0x800E3ECC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E3EE8 } else { 0x800E3EE4 };
            }
            0x800E3EE4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E3EE8;
            }
            0x800E3EE8 => {
                p.cycles += 10;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[3] << 5;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E3F14 } else { 0x800E3F10 };
                if b_taken { return; }
            }
            0x800E3F10 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E3F14;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e3f14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E3F14 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E3F2C } else { 0x800E3F20 };
            }
            0x800E3F20 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x000000B8));
                p.pc = 0x800E3F48;
            }
            0x800E3F2C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E3F48 } else { 0x800E3F44 };
            }
            0x800E3F44 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E3F48;
            }
            0x800E3F48 => {
                p.cycles += 3;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E3F58 } else { 0x800E3F54 };
            }
            0x800E3F54 => {
                p.cycles += 1;
                p.on_break(0x800E3F54);
                return;
            }
            0x800E3F58 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E3F70 } else { 0x800E3F64 };
            }
            0x800E3F64 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[1];
                p.pc = if b_taken { 0x800E3F70 } else { 0x800E3F6C };
            }
            0x800E3F6C => {
                p.cycles += 1;
                p.on_break(0x800E3F6C);
                return;
            }
            0x800E3F70 => {
                p.cycles += 7;
                p.r[2] = p.lo;
                p.r[4] = p.r[20].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[31] = 0x800E3F8C;
                p.pc = 0x80154118;
                return;
            }
            0x800E3F8C => {
                p.cycles += 20;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[20].wrapping_add(0x00000028), p.r[2]);
                p.r[16] = p.r16(p.r[20].wrapping_add(0x0000001A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800E3FDC;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x8015531C;
                return;
            }
            0x800E3FDC => {
                p.cycles += 18;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000040);
                p.pc = if b_taken { 0x800E402C } else { 0x800E4024 };
            }
            0x800E4024 => {
                p.cycles += 2;
                p.r[31] = 0x800E402C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111314;
                return;
            }
            0x800E402C => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[29] = p.r[29].wrapping_add(0x00000098);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E405C => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[22]);
                p.r[22] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[22] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.pc = if b_taken { 0x800E40AC } else { 0x800E4090 };
            }
            0x800E4090 => {
                p.cycles += 7;
                p.r[18] = p.r[4].wrapping_add(0x000006DC);
                p.r[21] = p.r[4].wrapping_add(0x0000009C);
                p.r[23] = p.r[4].wrapping_add(0x0000014C);
                p.r[17] = p.r[4].wrapping_add(0x00000234);
                p.r[20] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[4].wrapping_add(0x000005A4);
                p.pc = 0x800E40C4;
            }
            0x800E40AC => {
                p.cycles += 6;
                p.r[18] = p.r[4].wrapping_add(0x0000071C);
                p.r[21] = p.r[4].wrapping_add(0x0000006C);
                p.r[17] = p.r[4].wrapping_add(0x000000D8);
                p.r[23] = p.r[4].wrapping_add(0x000004FC);
                p.r[20] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[4].wrapping_add(0x000005E4);
                p.pc = 0x800E40C4;
            }
            0x800E40C4 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4690 } else { 0x800E40D4 };
                if b_taken { return; }
            }
            0x800E40D4 => {
                p.cycles += 2;
                p.r[31] = 0x800E40DC;
                p.pc = 0x8015531C;
                return;
            }
            0x800E40DC => {
                p.cycles += 18;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                p.r[2] = 0x51EB0000;
                p.r[2] = p.r[2] | 0x851F;
                p.op_mult(p.r[4], p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[16] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E416C } else { 0x800E4124 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4124(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E4124 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4160 } else { 0x800E4134 };
            }
            0x800E4134 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4164 } else { 0x800E4144 };
            }
            0x800E4144 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4164 } else { 0x800E4160 };
            }
            0x800E4160 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x2;
                p.pc = 0x800E4164;
            }
            0x800E4164 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800E4434 } else { 0x800E416C };
                if b_taken { return; }
            }
            0x800E416C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[17].wrapping_add(0x00000364);
                p.pc = if b_taken { 0x800E4198 } else { 0x800E417C };
            }
            0x800E417C => {
                p.cycles += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[5] = p.r[20] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E4194;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011EB78;
                return;
            }
            0x800E4194 => {
                p.cycles += 1;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800E4198;
            }
            0x800E4198 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.op_mult(p.r[16], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = ((p.r[2] as i32) >> 12) as u32;
                p.pc = if b_taken { 0x800E41B8 } else { 0x800E41B0 };
            }
            0x800E41B0 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.r[4] = ((p.r[2] as i32) >> 12) as u32;
                p.pc = 0x800E41B8;
            }
            0x800E41B8 => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[4]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000004));
                                p.op_mult(p.r[16], p.r[2]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E41D8 } else { 0x800E41D4 };
            }
            0x800E41D4 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                p.pc = 0x800E41D8;
            }
            0x800E41D8 => {
                p.cycles += 11;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E4204;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.pc = 0x8015531C;
                return;
            }
            0x800E4204 => {
                p.cycles += 20;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.op_mult(p.r[2], p.r[4]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[3] = ((p.r[7] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[3] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32.wrapping_sub(p.r[3]);
                p.pc = if b_taken { 0x800E4264 } else { 0x800E4254 };
            }
            0x800E4254 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[16] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x800E427C;
            }
            0x800E4264 => {
                p.cycles += 3;
                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4280 } else { 0x800E4270 };
            }
            0x800E4270 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[16] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.pc = 0x800E427C;
            }
            0x800E427C => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800E4280;
            }
            0x800E4280 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0u32.wrapping_sub(p.r[3]);
                p.pc = if b_taken { 0x800E42A4 } else { 0x800E4294 };
                if b_taken { return; }
            }
            0x800E4294 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[16] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r[16].wrapping_sub(p.r[2]);
                p.pc = 0x800E42BC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e42a4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E42A4 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E42C0 } else { 0x800E42B0 };
            }
            0x800E42B0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[16] = p.r[3].wrapping_add(0u32);
                p.r[2] = p.r[5].wrapping_sub(p.r[2]);
                p.pc = 0x800E42BC;
            }
            0x800E42BC => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.pc = 0x800E42C0;
            }
            0x800E42C0 => {
                p.cycles += 16;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[18].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[31] = 0x800E4300;
                p.pc = 0x8015531C;
                return;
            }
            0x800E4300 => {
                p.cycles += 17;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E4384 } else { 0x800E4344 };
            }
            0x800E4344 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[21].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[31] = 0x800E4354;
                p.pc = 0x800DFDF0;
                return;
            }
            0x800E4354 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E4368 } else { 0x800E4364 };
            }
            0x800E4364 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800E4368;
            }
            0x800E4368 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800E4378;
                p.pc = 0x80140E04;
                return;
            }
            0x800E4378 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x00000040), p.r[2]);
                p.pc = 0x800E4398;
            }
            0x800E4384 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4398 } else { 0x800E4394 };
            }
            0x800E4394 => {
                p.cycles += 1;
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.pc = 0x800E4398;
            }
            0x800E4398 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[2] = p.r[16] >> 31;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[31] = 0x800E43CC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.pc = 0x800EF340;
                return;
            }
            0x800E43CC => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[16] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[16] as i32) <= 0;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = if b_taken { 0x800E4434 } else { 0x800E43E0 };
            }
            0x800E43E0 => {
                p.cycles += 21;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[18].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x0000005C));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[19].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[19].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[19].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000134));
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w32(p.r[19].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r[22] & 0xFF;
                p.pc = 0x800E4434;
            }
            0x800E4434 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E447C } else { 0x800E443C };
                if b_taken { return; }
            }
            0x800E443C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E447C } else { 0x800E444C };
                if b_taken { return; }
            }
            0x800E444C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 120 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4478 } else { 0x800E4468 };
                if b_taken { return; }
            }
            0x800E4468 => {
                p.cycles += 2;
                p.r[31] = 0x800E4470;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E4D54;
                return;
            }
            0x800E4470 => {
                p.cycles += 2;
                p.pc = 0x800E447C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4478(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E4478 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000014), 0u32 as u16);
                p.pc = 0x800E447C;
            }
            0x800E447C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E44A0 } else { 0x800E448C };
            }
            0x800E448C => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[16] = 0u32 | 0x1;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x800E458C;
                return;
            }
            0x800E44A0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E45A4 } else { 0x800E44B0 };
                if b_taken { return; }
            }
            0x800E44B0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E44C8;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E44C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E4520 } else { 0x800E44D8 };
            }
            0x800E44D8 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E44EC } else { 0x800E44E8 };
            }
            0x800E44E8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E44EC;
            }
            0x800E44EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 1650 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 1252 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E4580 } else { 0x800E44F8 };
                if b_taken { return; }
            }
            0x800E44F8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4510 } else { 0x800E4500 };
            }
            0x800E4500 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x5F;
                p.pc = 0x800E458C;
                return;
            }
            0x800E4510 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x800E458C;
                return;
            }
            0x800E4520 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E4534 } else { 0x800E4530 };
            }
            0x800E4530 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E4534;
            }
            0x800E4534 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 341 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 568 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E4550 } else { 0x800E4540 };
            }
            0x800E4540 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x50;
                p.pc = 0x800E458C;
                return;
            }
            0x800E4550 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 910 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E4568 } else { 0x800E4558 };
            }
            0x800E4558 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x800E458C;
                return;
            }
            0x800E4568 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4580 } else { 0x800E4570 };
                if b_taken { return; }
            }
            0x800E4570 => {
                p.cycles += 4;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x5F;
                p.pc = 0x800E458C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4580(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E4580 => {
                p.cycles += 3;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[6] = 0u32 | 0x62;
                p.pc = 0x800E458C;
            }
            0x800E458C => {
                p.cycles += 3;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E4598;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156B8C;
                return;
            }
            0x800E4598 => {
                p.cycles += 3;
                p.w32(p.r[18].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x800E45AC;
            }
            0x800E45A4 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.r[2] = p.r[16] & 0xFF;
                p.pc = 0x800E45AC;
            }
            0x800E45AC => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4650 } else { 0x800E45B4 };
            }
            0x800E45B4 => {
                p.cycles += 2;
                p.r[31] = 0x800E45BC;
                p.pc = 0x8015531C;
                return;
            }
            0x800E45BC => {
                p.cycles += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000006), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x800E4688 } else { 0x800E45E0 };
            }
            0x800E45E0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4690 } else { 0x800E45F0 };
            }
            0x800E45F0 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4690 } else { 0x800E4600 };
            }
            0x800E4600 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x000000B4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E461C } else { 0x800E4618 };
            }
            0x800E4618 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E461C;
            }
            0x800E461C => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4688 } else { 0x800E4628 };
            }
            0x800E4628 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E4648 } else { 0x800E4644 };
            }
            0x800E4644 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E4648;
            }
            0x800E4648 => {
                p.cycles += 2;
                p.r[2] = if (p.r[2] as i32) < 56 { 1 } else { 0 };
                p.pc = 0x800E4680;
            }
            0x800E4650 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 121 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4690 } else { 0x800E466C };
            }
            0x800E466C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                p.pc = 0x800E4680;
            }
            0x800E4680 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4690 } else { 0x800E4688 };
            }
            0x800E4688 => {
                p.cycles += 2;
                p.r[31] = 0x800E4690;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800E4D54;
                return;
            }
            0x800E4690 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 32001 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E46C4 } else { 0x800E46AC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e46ac(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E46AC => {
                p.cycles += 2;
                p.r[31] = 0x800E46B4;
                p.pc = 0x8015531C;
                return;
            }
            0x800E46B4 => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                p.pc = 0x800E46C4;
            }
            0x800E46C4 => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E46F4 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x800E4714 } else { 0x800E4708 };
            }
            0x800E4708 => {
                p.cycles += 3;
                p.r[2] = p.r[4].wrapping_add(0x000006DC);
                p.r[16] = p.r[4].wrapping_add(0x00000234);
                p.pc = 0x800E471C;
            }
            0x800E4714 => {
                p.cycles += 2;
                p.r[2] = p.r[4].wrapping_add(0x0000071C);
                p.r[16] = p.r[4].wrapping_add(0x000000D8);
                p.pc = 0x800E471C;
            }
            0x800E471C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000034));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000035C)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000008);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000008), p.r[3] as u16);
                p.r[31] = 0x800E4738;
                p.pc = 0x80156B1C;
                return;
            }
            0x800E4738 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E4754 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.r[20] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[6] as u8);
                p.pc = if b_taken { 0x800E47B4 } else { 0x800E479C };
            }
            0x800E479C => {
                p.cycles += 6;
                p.r[18] = p.r[16].wrapping_add(0x000006DC);
                p.r[17] = p.r[16].wrapping_add(0x0000009C);
                p.r[30] = p.r[16].wrapping_add(0x0000014C);
                p.r[19] = p.r[16].wrapping_add(0x00000234);
                p.r[21] = p.r[16].wrapping_add(0x000000D0);
                p.pc = 0x800E47D0;
            }
            0x800E47B4 => {
                p.cycles += 7;
                p.r[18] = p.r[16].wrapping_add(0x0000071C);
                p.r[17] = p.r[16].wrapping_add(0x0000006C);
                p.r[19] = p.r[16].wrapping_add(0x000000D8);
                p.r[30] = p.r[16].wrapping_add(0x000004FC);
                p.r[21] = p.r[16].wrapping_add(0x00000044);
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[16].wrapping_add(0x00000453), p.r[2] as u8);
                p.pc = 0x800E47D0;
            }
            0x800E47D0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[4] = p.r[18].wrapping_add(0x00000040);
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.w32(p.r[18].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800E47E8;
                p.pc = 0x80156ABC;
                return;
            }
            0x800E47E8 => {
                p.cycles += 5;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[8] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000001), p.r[8] as u8);
                p.r[31] = 0x800E47FC;
                p.pc = 0x800DFDF0;
                return;
            }
            0x800E47FC => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[16] = p.r[23] & 0xFF;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x800E4810;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.pc = 0x800E4CBC;
                return;
            }
            0x800E4810 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x800E48AC } else { 0x800E4818 };
                if b_taken { return; }
            }
            0x800E4818 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E48AC } else { 0x800E4828 };
                if b_taken { return; }
            }
            0x800E4828 => {
                p.cycles += 5;
                p.r[16] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[31] = 0x800E483C;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.pc = 0x8015531C;
                return;
            }
            0x800E483C => {
                p.cycles += 20;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.r[2] = if p.r[22] < 0x00000002 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E48AC } else { 0x800E488C };
                if b_taken { return; }
            }
            0x800E488C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800E489C } else { 0x800E4894 };
                if b_taken { return; }
            }
            0x800E4894 => {
                p.cycles += 2;
                let b_taken = p.r[22] != p.r[2];
                p.pc = if b_taken { 0x800E48AC } else { 0x800E489C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e489c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E489C => {
                p.cycles += 4;
                p.r[8] = 0u32 | 0x1;
                p.w8(p.r[19].wrapping_add(0x00000004), p.r[8] as u8);
                p.r[2] = if p.r[22] < 0x00000002 { 1 } else { 0 };
                p.pc = 0x800E48B4;
            }
            0x800E48AC => {
                p.cycles += 2;
                p.w8(p.r[19].wrapping_add(0x00000004), 0u32 as u8);
                p.r[2] = if p.r[22] < 0x00000002 { 1 } else { 0 };
                p.pc = 0x800E48B4;
            }
            0x800E48B4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x4;
                p.pc = if b_taken { 0x800E48D4 } else { 0x800E48BC };
            }
            0x800E48BC => {
                p.cycles += 2;
                let b_taken = p.r[22] == p.r[2];
                p.pc = if b_taken { 0x800E48D4 } else { 0x800E48C4 };
            }
            0x800E48C4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4974 } else { 0x800E48D4 };
            }
            0x800E48D4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x55550000;
                p.pc = if b_taken { 0x800E48FC } else { 0x800E48E4 };
            }
            0x800E48E4 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) >= 0;
                p.r[3] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E48F0 } else { 0x800E48EC };
            }
            0x800E48EC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E48F0;
            }
            0x800E48F0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x55550000;
                p.pc = if b_taken { 0x800E4928 } else { 0x800E48FC };
            }
            0x800E48FC => {
                p.cycles += 11;
                p.r[2] = p.r[2] | 0x5556;
                p.op_mult(p.r[20], p.r[2]);
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[2] = ((p.r[20] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[18].wrapping_add(0x00000040), p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.pc = 0x800E4960;
            }
            0x800E4928 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 1365 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4954 } else { 0x800E4934 };
            }
            0x800E4934 => {
                p.cycles += 8;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[2] = p.r[20] >> 31;
                p.r[2] = p.r[20].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[3] as u16);
                p.pc = 0x800E4964;
            }
            0x800E4954 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFF800);
                p.pc = 0x800E4960;
            }
            0x800E4960 => {
                p.cycles += 1;
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.pc = 0x800E4964;
            }
            0x800E4964 => {
                p.cycles += 2;
                p.r[31] = 0x800E496C;
                p.r[4] = p.r[19].wrapping_add(0x00000008);
                p.pc = 0x80156B1C;
                return;
            }
            0x800E496C => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[19].wrapping_add(0x00000003), p.r[2] as u8);
                p.pc = 0x800E4974;
            }
            0x800E4974 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E498C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E498C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800E4A00 } else { 0x800E499C };
                if b_taken { return; }
            }
            0x800E499C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E49FC } else { 0x800E49AC };
                if b_taken { return; }
            }
            0x800E49AC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E49CC } else { 0x800E49BC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e49bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E49BC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E49E4 } else { 0x800E49CC };
            }
            0x800E49CC => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800E4A00 } else { 0x800E49D4 };
            }
            0x800E49D4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x800E4A00 } else { 0x800E49E4 };
            }
            0x800E49E4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[4] = p.r[19].wrapping_add(0x00000008);
                p.r[2] = p.r[2].wrapping_add(0xFFFFF800);
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[31] = 0x800E49FC;
                p.pc = 0x80156B1C;
                return;
            }
            0x800E49FC => {
                p.cycles += 1;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = 0x800E4A00;
            }
            0x800E4A00 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4A80 } else { 0x800E4A08 };
            }
            0x800E4A08 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4A80 } else { 0x800E4A18 };
            }
            0x800E4A18 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4A44 } else { 0x800E4A28 };
            }
            0x800E4A28 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E4A60 } else { 0x800E4A38 };
            }
            0x800E4A38 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_add(0x00000200);
                p.pc = 0x800E4A6C;
            }
            0x800E4A44 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4A60 } else { 0x800E4A54 };
            }
            0x800E4A54 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_add(0x00000200);
                p.pc = 0x800E4A6C;
            }
            0x800E4A60 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFE00);
                p.pc = 0x800E4A6C;
            }
            0x800E4A6C => {
                p.cycles += 3;
                p.w16(p.r[19].wrapping_add(0x00000008), p.r[2] as u16);
                p.r[31] = 0x800E4A78;
                p.r[4] = p.r[19].wrapping_add(0x00000008);
                p.pc = 0x80156B1C;
                return;
            }
            0x800E4A78 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[19].wrapping_add(0x00000003), p.r[2] as u8);
                p.pc = 0x800E4A80;
            }
            0x800E4A80 => {
                p.cycles += 18;
                p.r[2] = p.r16(p.r[30].wrapping_add(0x0000007A)) as u32;
                p.r[3] = 0u32 | 0x3;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                p.r[3] = 0xEA0E0000;
                p.r[3] = p.r[3] | 0xA0EB;
                p.op_mult(p.r[2], p.r[3]);
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 5) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = if b_taken { 0x800E4B60 } else { 0x800E4AC8 };
                if b_taken { return; }
            }
            0x800E4AC8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000350)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4B60 } else { 0x800E4AE4 };
                if b_taken { return; }
            }
            0x800E4AE4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E4AF8 } else { 0x800E4AF4 };
            }
            0x800E4AF4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x800E4AF8;
            }
            0x800E4AF8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 1707 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 342 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E4B0C } else { 0x800E4B04 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4b04(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E4B04 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E4B10;
            }
            0x800E4B0C => {
                p.cycles += 1;
                p.r[2] = p.r[2] ^ 0x1;
                p.pc = 0x800E4B10;
            }
            0x800E4B10 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E4B60 } else { 0x800E4B1C };
            }
            0x800E4B1C => {
                p.cycles += 7;
                p.w8(p.r[17].wrapping_add(0x00000012), p.r[2] as u8);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w16(p.r[18].wrapping_add(0x00000002), p.r[2] as u16);
                p.w16(p.r[30].wrapping_add(0x00000020), 0u32 as u16);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E4B48 } else { 0x800E4B38 };
            }
            0x800E4B38 => {
                p.cycles += 4;
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.pc = 0x800E4B5C;
            }
            0x800E4B48 => {
                p.cycles += 5;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                p.pc = 0x800E4B5C;
            }
            0x800E4B5C => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000004), p.r[2] as u16);
                p.pc = 0x800E4B60;
            }
            0x800E4B60 => {
                p.cycles += 6;
                p.r[16] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x800E4B7C } else { 0x800E4B78 };
            }
            0x800E4B78 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x800E4B7C;
            }
            0x800E4B7C => {
                p.cycles += 2;
                p.r[31] = 0x800E4B84;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E4B84 => {
                p.cycles += 18;
                p.r[4] = 0x51EB0000;
                p.r[4] = p.r[4] | 0x851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E4C5C } else { 0x800E4BCC };
            }
            0x800E4BCC => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) >= 0;
                p.r[6] = p.r[20].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E4BD8 } else { 0x800E4BD4 };
            }
            0x800E4BD4 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                p.pc = 0x800E4BD8;
            }
            0x800E4BD8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[6] as i32) < 1024 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E4C08 } else { 0x800E4BE4 };
            }
            0x800E4BE4 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[17] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = if b_taken { 0x800E4C5C } else { 0x800E4BFC };
            }
            0x800E4BFC => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.r[17] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = 0x800E4C5C;
            }
            0x800E4C08 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4C40 } else { 0x800E4C10 };
            }
            0x800E4C10 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[4] = 0x55550000;
                p.r[4] = p.r[4] | 0x5556;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800E4C5C;
            }
            0x800E4C40 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[17] = ((p.r[3] as i32) >> 1) as u32;
                p.pc = 0x800E4C5C;
            }
            0x800E4C5C => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_sub(p.r[17]);
                p.w16(p.r[18].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[31] = 0x800E4C74;
                p.pc = 0x800E4D6C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e4c74(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E4C74 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000034D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E4C88 } else { 0x800E4C84 };
            }
            0x800E4C84 => {
                p.cycles += 1;
                p.w16(p.r[19].wrapping_add(0x00000012), 0u32 as u16);
                p.pc = 0x800E4C88;
            }
            0x800E4C88 => {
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
            0x800E4CBC => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = (p.r[6] as i32) >= 0;
                p.pc = if b_taken { 0x800E4CCC } else { 0x800E4CC8 };
            }
            0x800E4CC8 => {
                p.cycles += 1;
                p.r[6] = 0u32.wrapping_sub(p.r[6]);
                p.pc = 0x800E4CCC;
            }
            0x800E4CCC => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.pc = if b_taken { 0x800E4CE8 } else { 0x800E4CD8 };
            }
            0x800E4CD8 => {
                p.cycles += 4;
                p.r[2] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x800E4D38;
            }
            0x800E4CE8 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] & 0xFF;
                p.pc = if b_taken { 0x800E4D00 } else { 0x800E4CF4 };
            }
            0x800E4CF4 => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0u32 | 0x2;
                p.pc = 0x800E4D38;
            }
            0x800E4D00 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] & 0xFF;
                p.pc = if b_taken { 0x800E4D18 } else { 0x800E4D0C };
            }
            0x800E4D0C => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800E4D38;
            }
            0x800E4D18 => {
                p.cycles += 3;
                p.r[2] = if (p.r[6] as i32) < 1536 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] & 0xFF;
                p.pc = if b_taken { 0x800E4D30 } else { 0x800E4D24 };
            }
            0x800E4D24 => {
                p.cycles += 3;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0u32 | 0x3;
                p.pc = 0x800E4D38;
            }
            0x800E4D30 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0u32 | 0x5;
                p.pc = 0x800E4D38;
            }
            0x800E4D38 => {
                p.cycles += 3;
                p.r[6] = 0u32 | 0x2;
                p.r[31] = 0x800E4D44;
                p.r[7] = 0u32 | 0x2;
                p.pc = 0x800E4D8C;
                return;
            }
            0x800E4D44 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E4D54 => {
                p.cycles += 6;
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x00000006), 0u32 as u16);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E4D6C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0u32 | 0xB4;
                p.pc = if b_taken { 0x800E4D84 } else { 0x800E4D80 };
            }
            0x800E4D80 => {
                p.cycles += 1;
                p.w16(p.r[4].wrapping_add(0x00000006), p.r[2] as u16);
                p.pc = 0x800E4D84;
            }
            0x800E4D84 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

