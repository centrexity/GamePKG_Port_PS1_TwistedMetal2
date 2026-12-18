// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80109F78 {
        if v_pc >= 0x80109260 && v_pc <= 0x8010948C { f_80109260(p); return; }
        if v_pc >= 0x801094A0 && v_pc <= 0x801095E4 { f_801094a0(p); return; }
        if v_pc >= 0x801095EC && v_pc <= 0x80109740 { f_801095ec(p); return; }
        if v_pc >= 0x80109748 && v_pc <= 0x8010994C { f_80109748(p); return; }
        if v_pc >= 0x80109954 && v_pc <= 0x80109B90 { f_80109954(p); return; }
        if v_pc >= 0x80109BA8 && v_pc <= 0x80109CE0 { f_80109ba8(p); return; }
        if v_pc >= 0x80109CF0 && v_pc <= 0x80109E44 { f_80109cf0(p); return; }
        if v_pc >= 0x80109E48 && v_pc <= 0x80109F60 { f_80109e48(p); return; }
    } else {
        if v_pc >= 0x80109F78 && v_pc <= 0x8010A0B4 { f_80109f78(p); return; }
        if v_pc >= 0x8010A0BC && v_pc <= 0x8010A178 { f_8010a0bc(p); return; }
        if v_pc >= 0x8010A180 && v_pc <= 0x8010A268 { f_8010a180(p); return; }
        if v_pc >= 0x8010A278 && v_pc <= 0x8010A3DC { f_8010a278(p); return; }
        if v_pc >= 0x8010A3E0 && v_pc <= 0x8010A498 { f_8010a3e0(p); return; }
        if v_pc >= 0x8010A4A0 && v_pc <= 0x8010A5B4 { f_8010a4a0(p); return; }
        if v_pc >= 0x8010A5CC && v_pc <= 0x8010A740 { f_8010a5cc(p); return; }
        if v_pc >= 0x8010A748 && v_pc <= 0x8010A988 { f_8010a748(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80109260(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80109260 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = if (p.r[17] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109420 } else { 0x80109288 };
            }
            0x80109288 => {
                p.cycles += 2;
                p.pc = 0x80109248;
                return;
            }
            0x80109290 => {
                p.cycles += 2;
                p.r[31] = 0x80109298;
                p.pc = 0x8014952C;
                return;
            }
            0x80109298 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x00000564), p.r[4]);
                p.r[31] = 0x801092A8;
                p.pc = 0x80149444;
                return;
            }
            0x801092A8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000564));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80109420;
            }
            0x801092C0 => {
                p.cycles += 2;
                p.r[31] = 0x801092C8;
                p.pc = 0x8014952C;
                return;
            }
            0x801092C8 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000568), p.r[2]);
                p.r[31] = 0x801092D4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80149444;
                return;
            }
            0x801092D4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000568));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[2].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x80109420;
            }
            0x801092F0 => {
                p.cycles += 2;
                p.r[31] = 0x801092F8;
                p.pc = 0x8014952C;
                return;
            }
            0x801092F8 => {
                p.cycles += 4;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E70), p.r[2]);
                p.r[31] = 0x80109308;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80149444;
                return;
            }
            0x80109308 => {
                p.cycles += 48;
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[18]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = 0u32 | 0x8A2;
                p.w32(p.r[3].wrapping_add(0x00000118), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                p.r[3] = 0u32 | 0x1;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                                p.w32(p.r[2].wrapping_add(0x000000B4), p.r[3]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                                p.w16(p.r[2].wrapping_add(0x000000B8), 0u32 as u16);
                p.r[2] = 0x80180000;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00004E70));
                                p.w16(p.r[2].wrapping_add(0x000000BA), 0u32 as u16);
                p.r[3] = 0x80180000;
                p.r[3] = p.r32(p.r[3].wrapping_add(0x00004E70));
                p.r[2] = 0u32 | 0x50;
                p.w16(p.r[3].wrapping_add(0x000000BC), p.r[2] as u16);
                p.r[3] = 0u32 | 0x28;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFD8);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E3C), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E40), p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E44), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E48), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E4C), p.r[2]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E50), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E54), p.r[2]);
                p.pc = 0x801093C8;
            }
            0x801093C8 => {
                p.cycles += 12;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E58), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E5C), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E60), p.r[3]);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E64), 0u32);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00004E68), 0u32);
                p.pc = 0x80109420;
            }
            0x801093F8 => {
                p.cycles += 2;
                p.r[31] = 0x80109400;
                p.pc = 0x8014952C;
                return;
            }
            0x80109400 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[28].wrapping_add(0x0000056C), p.r[4]);
                p.r[31] = 0x80109410;
                p.pc = 0x80149444;
                return;
            }
            0x80109410 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000056C));
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[3].wrapping_add(0x0000011C), p.r[18]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.pc = 0x80109420;
            }
            0x80109420 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109440 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0x00004B1C);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80109450;
            }
            0x80109450 => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004B04), 0u32 as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00004B05), 0u32 as u8);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010948C } else { 0x80109484 };
            }
            0x80109484 => {
                p.cycles += 2;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[5].wrapping_add(0x00000000), 0u32);
                p.pc = 0x8010948C;
            }
            0x8010948C => {
                p.cycles += 5;
                p.r[5] = p.r[5].wrapping_add(0x0000001C);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000001C);
                p.pc = if b_taken { 0x80109450 } else { 0x801094A0 };
                if !b_taken { return; }
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801094a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801094A0 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004AA8);
                p.pc = 0x801094AC;
            }
            0x801094AC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801094C8 } else { 0x801094BC };
            }
            0x801094BC => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x801094C8;
            }
            0x801094C8 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 23 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801094AC } else { 0x801094D8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801094D8 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000F30);
                p.pc = 0x801094E4;
            }
            0x801094E4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109500 } else { 0x801094F4 };
            }
            0x801094F4 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80109500;
            }
            0x80109500 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x801094E4 } else { 0x80109510 };
                if p.cycles >= p.next_event { return; }
            }
            0x80109510 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109518 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.r[6] = p.r[6] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                let b_taken = p.r[6] == 0u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.pc = if b_taken { 0x80109574 } else { 0x80109548 };
            }
            0x80109548 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[17] = p.r[16].wrapping_add(0x000006DC);
                p.r[20] = p.r[16].wrapping_add(0x0000009C);
                p.r[19] = p.r[2].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80109568;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x80109568 => {
                p.cycles += 3;
                p.r[18] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.pc = 0x80109598;
            }
            0x80109574 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[17] = p.r[16].wrapping_add(0x0000071C);
                p.r[20] = p.r[16].wrapping_add(0x0000006C);
                p.r[19] = p.r[2].wrapping_add(0x00000032);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80109594;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x80109594 => {
                p.cycles += 1;
                p.r[18] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.pc = 0x80109598;
            }
            0x80109598 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2].wrapping_add(0x00000018);
                p.r[31] = 0x801095C4;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x800EF340;
                return;
            }
            0x801095C4 => {
                p.cycles += 2;
                p.r[31] = 0x801095CC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D1C18;
                return;
            }
            0x801095CC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x801095E4 } else { 0x801095D4 };
            }
            0x801095D4 => {
                p.cycles += 2;
                p.r[31] = 0x801095DC;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D3550;
                return;
            }
            0x801095DC => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801095F0;
                return;
            }
            0x801095E4 => {
                p.cycles += 2;
                p.r[31] = 0x801095EC;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801095ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801095EC => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x801095F0;
            }
            0x801095F0 => {
                p.cycles += 8;
                p.r[4] = p.r[21] << 24;
                p.r[4] = ((p.r[4] as i32) >> 24) as u32;
                p.r[5] = p.r[19] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = p.r[18] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x80109610;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x801096F4;
                return;
            }
            0x80109610 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80109620 } else { 0x8010961C };
            }
            0x8010961C => {
                p.cycles += 1;
                p.w8(p.r[20].wrapping_add(0x00000009), p.r[2] as u8);
                p.pc = 0x80109620;
            }
            0x80109620 => {
                p.cycles += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109648 => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80109650;
            }
            0x80109650 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004B0C)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010967C } else { 0x80109668 };
            }
            0x80109668 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x0000001C);
                p.pc = if b_taken { 0x80109650 } else { 0x80109678 };
                if p.cycles >= p.next_event { return; }
            }
            0x80109678 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8010967C;
            }
            0x8010967C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109684 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32 | 0x13;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80109690;
            }
            0x80109690 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00004B04)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[6];
                p.pc = if b_taken { 0x801096D8 } else { 0x801096A8 };
            }
            0x801096A8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00004B05)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x801096D8 } else { 0x801096C0 };
            }
            0x801096C0 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004B08)) as i16 as i32) as u32;
                                let b_taken = p.r[2] == p.r[4];
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x801096EC } else { 0x801096D8 };
            }
            0x801096D8 => {
                p.cycles += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x0000001C);
                p.pc = if b_taken { 0x80109690 } else { 0x801096E8 };
                if p.cycles >= p.next_event { return; }
            }
            0x801096E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x801096EC;
            }
            0x801096EC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801096F4 => {
                p.cycles += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[7].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.r[4] = p.r[4] << 24;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = ((p.r[4] as i32) >> 24) as u32;
                p.r[2] = 0u32 | 0x3;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                let b_taken = p.r[16] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.pc = if b_taken { 0x8010983C } else { 0x80109734 };
                if b_taken { return; }
            }
            0x80109734 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x65;
                let b_taken = p.r[16] != p.r[2];
                p.pc = if b_taken { 0x80109A5C } else { 0x80109740 };
                if b_taken { return; }
            }
            0x80109740 => {
                p.cycles += 2;
                p.r[31] = 0x80109748;
                p.pc = 0x80109648;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109748(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80109748 => {
                p.cycles += 3;
                p.r[19] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[19] as i32) < 0;
                p.r[2] = p.r[19] << 3;
                p.pc = if b_taken { 0x80109A64 } else { 0x80109754 };
                if b_taken { return; }
            }
            0x80109754 => {
                p.cycles += 25;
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
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00004B10);
                p.r[17] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x801097B8;
                p.pc = 0x80109E84;
                return;
            }
            0x801097B8 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x80109804 } else { 0x801097C4 };
            }
            0x801097C4 => {
                p.cycles += 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004AA8);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00004B1C), p.r[3]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004B1C));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x80109804;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x80109804 => {
                p.cycles += 14;
                p.r[2] = 0u32 | 0xF;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B06), p.r[2] as u8);
                p.r[2] = 0u32 | 0x12C;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x14;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B04), p.r[2] as u8);
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x80109A70;
                return;
            }
            0x8010983C => {
                p.cycles += 2;
                p.r[31] = 0x80109844;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80109684;
                return;
            }
            0x80109844 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010994C } else { 0x8010984C };
            }
            0x8010984C => {
                p.cycles += 14;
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
                p.pc = 0x80129AF8;
                return;
            }
            0x80109884 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801098A0 } else { 0x80109890 };
            }
            0x80109890 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004B10);
                p.r[31] = 0x801098A0;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.pc = 0x800D4504;
                return;
            }
            0x801098A0 => {
                p.cycles += 2;
                p.r[31] = 0x801098A8;
                p.pc = 0x80129AF8;
                return;
            }
            0x801098A8 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x801098C4 } else { 0x801098B4 };
            }
            0x801098B4 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004B10);
                p.r[31] = 0x801098C4;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.pc = 0x800D5584;
                return;
            }
            0x801098C4 => {
                p.cycles += 2;
                p.r[31] = 0x801098CC;
                p.pc = 0x80129AF8;
                return;
            }
            0x801098CC => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[16];
                p.pc = if b_taken { 0x801098E4 } else { 0x801098D4 };
            }
            0x801098D4 => {
                p.cycles += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004B10);
                p.r[31] = 0x801098E4;
                p.r[4] = p.r[17].wrapping_add(p.r[4]);
                p.pc = 0x800D6698;
                return;
            }
            0x801098E4 => {
                p.cycles += 9;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00004B0A)) as i16 as i32) as u32;
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004B10);
                p.r[16] = p.r[17].wrapping_add(p.r[16]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80109908;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8010B5C4;
                return;
            }
            0x80109908 => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004B18));
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x000000F0);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w32(p.r[1].wrapping_add(0x00004B18), p.r[2]);
                p.r[31] = 0x80109930;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111888;
                return;
            }
            0x80109930 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00004B1C));
                                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x80109A70;
                return;
            }
            0x8010994C => {
                p.cycles += 2;
                p.r[31] = 0x80109954;
                p.pc = 0x80109648;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109954(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80109954 => {
                p.cycles += 3;
                p.r[19] = p.r[2].wrapping_add(0u32);
                let b_taken = (p.r[19] as i32) < 0;
                p.r[2] = p.r[19] << 3;
                p.pc = if b_taken { 0x80109A64 } else { 0x80109960 };
            }
            0x80109960 => {
                p.cycles += 25;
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
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00004B10);
                p.r[17] = p.r[16].wrapping_add(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[3]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.w32(p.r[17].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x801099C4;
                p.pc = 0x80109EC4;
                return;
            }
            0x801099C4 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[2] = if p.r[4] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x80109A6C } else { 0x801099D4 };
            }
            0x801099D4 => {
                p.cycles += 16;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000F30);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00004B1C), p.r[3]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004B1C));
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x80109A14;
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            0x80109A14 => {
                p.cycles += 18;
                p.r[2] = 0u32 | 0x7FFF;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), p.r[2] as u16);
                p.r[2] = 0u32 | 0x19;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B06), p.r[2] as u8);
                p.r[2] = 0u32 | 0x13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B04), p.r[2] as u8);
                p.r[2] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00004B05), p.r[2] as u8);
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x80109A70;
            }
            0x80109A5C => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w16(p.r[1].wrapping_add(0x00004AF0), 0u32 as u16);
                p.pc = 0x80109A64;
            }
            0x80109A64 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80109A74;
            }
            0x80109A6C => {
                p.cycles += 1;
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x80109A70;
            }
            0x80109A70 => {
                p.cycles += 1;
                p.r[2] = p.r[2] & 0xFF;
                p.pc = 0x80109A74;
            }
            0x80109A74 => {
                p.cycles += 10;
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
            0x80109A9C => {
                p.cycles += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[2] = p.r[4] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00004B04);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[5] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = 0u32 | 0x14;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80109B0C } else { 0x80109AEC };
            }
            0x80109AEC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 260 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109B0C } else { 0x80109B08 };
            }
            0x80109B08 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80109B0C;
            }
            0x80109B0C => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x13;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80109B44 } else { 0x80109B24 };
            }
            0x80109B24 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 32727 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109B44 } else { 0x80109B40 };
            }
            0x80109B40 => {
                p.cycles += 1;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80109B44;
            }
            0x80109B44 => {
                p.cycles += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[7] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[18] = p.r[16].wrapping_add(0x0000000C);
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[7] = p.r[7] << 24;
                p.r[31] = 0x80109B70;
                p.r[7] = ((p.r[7] as i32) >> 24) as u32;
                p.pc = 0x800D6FD8;
                return;
            }
            0x80109B70 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE2);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[3]);
                let b_taken = p.r[17] == 0u32;
                p.r[2] = 0u32 | 0x8;
                p.pc = if b_taken { 0x80109D3C } else { 0x80109B88 };
                if b_taken { return; }
            }
            0x80109B88 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.pc = if b_taken { 0x80109D3C } else { 0x80109B90 };
                if b_taken { return; }
            }
            0x80109B90 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x14;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80109C08 } else { 0x80109BA8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109ba8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80109BA8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80109BC4;
                p.pc = 0x8011160C;
                return;
            }
            0x80109BC4 => {
                p.cycles += 12;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = 0x80160000;
                p.r[2] = p.r[2].wrapping_add(0x0000292C);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.r[7] = 0u32 | 0xF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80109BF4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.pc = 0x800DC65C;
                return;
            }
            0x80109BF4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109C08 } else { 0x80109C04 };
            }
            0x80109C04 => {
                p.cycles += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80109C08;
            }
            0x80109C08 => {
                p.cycles += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x13;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80109D38 } else { 0x80109C20 };
                if b_taken { return; }
            }
            0x80109C20 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[17] = p.r[16].wrapping_add(0x0000000C);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80109C40;
                p.pc = 0x801116E0;
                return;
            }
            0x80109C40 => {
                p.cycles += 2;
                p.r[31] = 0x80109C48;
                p.pc = 0x80129AF8;
                return;
            }
            0x80109C48 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x2;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80109C5C } else { 0x80109C54 };
            }
            0x80109C54 => {
                p.cycles += 2;
                p.r[31] = 0x80109C5C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D4504;
                return;
            }
            0x80109C5C => {
                p.cycles += 2;
                p.r[31] = 0x80109C64;
                p.pc = 0x80129AF8;
                return;
            }
            0x80109C64 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x1;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80109C78 } else { 0x80109C70 };
            }
            0x80109C70 => {
                p.cycles += 2;
                p.r[31] = 0x80109C78;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D5584;
                return;
            }
            0x80109C78 => {
                p.cycles += 2;
                p.r[31] = 0x80109C80;
                p.pc = 0x80129AF8;
                return;
            }
            0x80109C80 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x80109C94 } else { 0x80109C8C };
            }
            0x80109C8C => {
                p.cycles += 2;
                p.r[31] = 0x80109C94;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800D6698;
                return;
            }
            0x80109C94 => {
                p.cycles += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x1;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x80109CAC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x8010B5C4;
                return;
            }
            0x80109CAC => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[17] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80109CC8;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80109CC8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x000007CE)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109D20 } else { 0x80109CD8 };
                if b_taken { return; }
            }
            0x80109CD8 => {
                p.cycles += 2;
                p.r[31] = 0x80109CE0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x80109CE0 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.w8(p.r[2].wrapping_add(0x000007CE), 0u32 as u8);
                p.r[31] = 0x80109CF0;
                p.pc = 0x8011CEE8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109cf0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80109CF0 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[2].wrapping_add(0x000007EA)) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[2].wrapping_add(0x000007EA), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007EA)) as u32;
                p.r[31] = 0x80109D0C;
                p.pc = 0x8011CEE8;
                return;
            }
            0x80109D0C => {
                p.cycles += 5;
                p.r[3] = p.r16(p.r[2].wrapping_add(0x000007DC)) as u32;
                                p.r[3] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[2].wrapping_add(0x000007DC), p.r[3] as u16);
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000007DC)) as u32;
                p.pc = 0x80109D20;
            }
            0x80109D20 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109D34 } else { 0x80109D30 };
            }
            0x80109D30 => {
                p.cycles += 1;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.pc = 0x80109D34;
            }
            0x80109D34 => {
                p.cycles += 1;
                p.w8(p.r[16].wrapping_add(0x00000001), 0u32 as u8);
                p.pc = 0x80109D38;
            }
            0x80109D38 => {
                p.cycles += 1;
                p.w16(p.r[16].wrapping_add(0x00000008), 0u32 as u16);
                p.pc = 0x80109D3C;
            }
            0x80109D3C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109D58 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.r[16].wrapping_add(0x00004B1C);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[16].wrapping_add(0xFFFFFFF0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.pc = 0x80109D8C;
            }
            0x80109D8C => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[19].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80109DFC } else { 0x80109D9C };
            }
            0x80109D9C => {
                p.cycles += 8;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00004B0E)) as i16 as i32) as u32;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[2] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109DD4 } else { 0x80109DBC };
            }
            0x80109DBC => {
                p.cycles += 2;
                p.r[31] = 0x80109DC4;
                p.r[6] = 0u32 | 0x5A;
                p.pc = 0x80156C70;
                return;
            }
            0x80109DC4 => {
                p.cycles += 4;
                p.w32(p.r[18].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                                p.w32(p.r[3].wrapping_add(0x000000B0), p.r[2]);
                p.pc = 0x80109DD4;
            }
            0x80109DD4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.w16(p.r[1].wrapping_add(0x00004B0C), p.r[2] as u16);
                p.r[31] = 0x80109DF4;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80109A9C;
                return;
            }
            0x80109DF4 => {
                p.cycles += 2;
                p.r[16] = p.r[16].wrapping_add(0x0000001C);
                p.pc = 0x80109E48;
                return;
            }
            0x80109DFC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x80109E44 } else { 0x80109E0C };
            }
            0x80109E0C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80109E44 } else { 0x80109E14 };
            }
            0x80109E14 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0u32 | 0x13;
                p.pc = if b_taken { 0x80109E44 } else { 0x80109E24 };
            }
            0x80109E24 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00004B04)) as i8 as i32) as u32;
                                let b_taken = p.r[3] == p.r[2];
                p.pc = if b_taken { 0x80109E44 } else { 0x80109E3C };
            }
            0x80109E3C => {
                p.cycles += 2;
                p.w32(p.r[4].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80109E44;
            }
            0x80109E44 => {
                p.cycles += 1;
                p.r[16] = p.r[16].wrapping_add(0x0000001C);
                p.pc = 0x80109E48;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109e48(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80109E48 => {
                p.cycles += 6;
                p.r[19] = p.r[19].wrapping_add(0x0000001C);
                p.r[18] = p.r[18].wrapping_add(0x0000001C);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[20] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000001C);
                p.pc = if b_taken { 0x80109D8C } else { 0x80109E60 };
                if b_taken { return; }
            }
            0x80109E60 => {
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
            0x80109E84 => {
                p.cycles += 3;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004AA8);
                p.pc = 0x80109E90;
            }
            0x80109E90 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80109EBC } else { 0x80109EA8 };
            }
            0x80109EA8 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 23 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80109E90 } else { 0x80109EB8 };
                if p.cycles >= p.next_event { return; }
            }
            0x80109EB8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80109EBC;
            }
            0x80109EBC => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109EC4 => {
                p.cycles += 3;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x00000F30);
                p.pc = 0x80109ED0;
            }
            0x80109ED0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80109EF8 } else { 0x80109EE0 };
            }
            0x80109EE0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x80109F0C } else { 0x80109EF8 };
            }
            0x80109EF8 => {
                p.cycles += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80109ED0 } else { 0x80109F08 };
                if p.cycles >= p.next_event { return; }
            }
            0x80109F08 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80109F0C;
            }
            0x80109F0C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109F14 => {
                p.cycles += 3;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004860);
                p.pc = 0x80109F20;
            }
            0x80109F20 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80109F4C } else { 0x80109F38 };
            }
            0x80109F38 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80109F20 } else { 0x80109F48 };
                if p.cycles >= p.next_event { return; }
            }
            0x80109F48 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80109F4C;
            }
            0x80109F4C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109F54 => {
                p.cycles += 3;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004A68);
                p.pc = 0x80109F60;
            }
            0x80109F60 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000000));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x80109F8C } else { 0x80109F78 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80109f78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80109F78 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x80109F60 } else { 0x80109F88 };
                if b_taken { return; }
            }
            0x80109F88 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80109F8C;
            }
            0x80109F8C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80109F94 => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.r[30] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.pc = if b_taken { 0x8010A004 } else { 0x80109FD8 };
            }
            0x80109FD8 => {
                p.cycles += 2;
                p.r[31] = 0x80109FE0;
                p.pc = 0x8011EDC4;
                return;
            }
            0x80109FE0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A014 } else { 0x80109FEC };
            }
            0x80109FEC => {
                p.cycles += 2;
                p.r[31] = 0x80109FF4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x80109FF4 => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.w32(p.r[23].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8010A278;
                return;
            }
            0x8010A004 => {
                p.cycles += 2;
                p.r[31] = 0x8010A00C;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A00C => {
                p.cycles += 2;
                p.pc = 0x8010A01C;
            }
            0x8010A014 => {
                p.cycles += 2;
                p.r[31] = 0x8010A01C;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A01C => {
                p.cycles += 2;
                p.r[31] = 0x8010A024;
                p.r[19] = p.r[2].wrapping_add(0x000000A8);
                p.pc = 0x8011D0E0;
                return;
            }
            0x8010A024 => {
                p.cycles += 4;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[23].wrapping_add(0x00000000), 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010A154 } else { 0x8010A034 };
                if b_taken { return; }
            }
            0x8010A034 => {
                p.cycles += 2;
                p.r[31] = 0x8010A03C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A03C => {
                p.cycles += 4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[18] = p.r[16].wrapping_add(0x000000A8);
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x8010A144 } else { 0x8010A04C };
                if b_taken { return; }
            }
            0x8010A04C => {
                p.cycles += 2;
                p.r[31] = 0x8010A054;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010A054 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010A144 } else { 0x8010A064 };
                if b_taken { return; }
            }
            0x8010A064 => {
                p.cycles += 18;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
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
                p.pc = if b_taken { 0x8010A0BC } else { 0x8010A0AC };
                if b_taken { return; }
            }
            0x8010A0AC => {
                p.cycles += 2;
                p.r[31] = 0x8010A0B4;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A0B4 => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.pc = 0x8010A0C8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a0bc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010A0BC => {
                p.cycles += 2;
                p.r[31] = 0x8010A0C4;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A0C4 => {
                p.cycles += 1;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.pc = 0x8010A0C8;
            }
            0x8010A0C8 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8010A0D4;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80153FE4;
                return;
            }
            0x8010A0D4 => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[4] as i32) < 12 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A144 } else { 0x8010A0E8 };
            }
            0x8010A0E8 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010A0F8 } else { 0x8010A0F4 };
            }
            0x8010A0F4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010A0F8;
            }
            0x8010A0F8 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010A104 } else { 0x8010A100 };
            }
            0x8010A100 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010A104;
            }
            0x8010A104 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 8001 { 1 } else { 0 };
                p.pc = if b_taken { 0x8010A144 } else { 0x8010A110 };
            }
            0x8010A110 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A144 } else { 0x8010A118 };
            }
            0x8010A118 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A144 } else { 0x8010A12C };
            }
            0x8010A12C => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[4] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8010A13C } else { 0x8010A134 };
            }
            0x8010A134 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A144 } else { 0x8010A13C };
            }
            0x8010A13C => {
                p.cycles += 2;
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[23].wrapping_add(0x00000000), p.r[18]);
                p.pc = 0x8010A144;
            }
            0x8010A144 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A034 } else { 0x8010A154 };
                if b_taken { return; }
            }
            0x8010A154 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) > 0;
                p.pc = if b_taken { 0x8010A278 } else { 0x8010A15C };
                if b_taken { return; }
            }
            0x8010A15C => {
                p.cycles += 2;
                p.r[31] = 0x8010A164;
                p.pc = 0x8011CEDC;
                return;
            }
            0x8010A164 => {
                p.cycles += 4;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[23].wrapping_add(0x00000000), 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010A278 } else { 0x8010A174 };
                if b_taken { return; }
            }
            0x8010A174 => {
                p.cycles += 1;
                p.r[16] = p.r[30] & 0xFF;
                p.pc = 0x8010A178;
            }
            0x8010A178 => {
                p.cycles += 2;
                p.r[31] = 0x8010A180;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a180(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010A180 => {
                p.cycles += 4;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.r[18] = p.r[4].wrapping_add(0x000000A8);
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x8010A268 } else { 0x8010A190 };
            }
            0x8010A190 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8010A1A0 } else { 0x8010A198 };
            }
            0x8010A198 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[21];
                p.pc = if b_taken { 0x8010A268 } else { 0x8010A1A0 };
            }
            0x8010A1A0 => {
                p.cycles += 17;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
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
                p.pc = if b_taken { 0x8010A1F4 } else { 0x8010A1E4 };
            }
            0x8010A1E4 => {
                p.cycles += 2;
                p.r[31] = 0x8010A1EC;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A1EC => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.pc = 0x8010A200;
            }
            0x8010A1F4 => {
                p.cycles += 2;
                p.r[31] = 0x8010A1FC;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A1FC => {
                p.cycles += 1;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.pc = 0x8010A200;
            }
            0x8010A200 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8010A20C;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80153FE4;
                return;
            }
            0x8010A20C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[4] as i32) < 12 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A268 } else { 0x8010A220 };
            }
            0x8010A220 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010A230 } else { 0x8010A22C };
            }
            0x8010A22C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010A230;
            }
            0x8010A230 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010A23C } else { 0x8010A238 };
            }
            0x8010A238 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010A23C;
            }
            0x8010A23C => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 8001 { 1 } else { 0 };
                p.pc = if b_taken { 0x8010A268 } else { 0x8010A248 };
            }
            0x8010A248 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A268 } else { 0x8010A250 };
            }
            0x8010A250 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[4] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8010A260 } else { 0x8010A258 };
            }
            0x8010A258 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A268 } else { 0x8010A260 };
            }
            0x8010A260 => {
                p.cycles += 2;
                p.r[20] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[23].wrapping_add(0x00000000), p.r[18]);
                p.pc = 0x8010A268;
            }
            0x8010A268 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A178 } else { 0x8010A278 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a278(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010A278 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x8010A2AC => {
                p.cycles += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.r[30] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.pc = if b_taken { 0x8010A31C } else { 0x8010A2F0 };
            }
            0x8010A2F0 => {
                p.cycles += 2;
                p.r[31] = 0x8010A2F8;
                p.pc = 0x8011EDC4;
                return;
            }
            0x8010A2F8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A32C } else { 0x8010A304 };
            }
            0x8010A304 => {
                p.cycles += 2;
                p.r[31] = 0x8010A30C;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A30C => {
                p.cycles += 4;
                p.r[2] = p.r[2].wrapping_add(0x000000A8);
                p.w32(p.r[23].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x8010A578;
                return;
            }
            0x8010A31C => {
                p.cycles += 2;
                p.r[31] = 0x8010A324;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A324 => {
                p.cycles += 2;
                p.pc = 0x8010A334;
            }
            0x8010A32C => {
                p.cycles += 2;
                p.r[31] = 0x8010A334;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A334 => {
                p.cycles += 2;
                p.r[31] = 0x8010A33C;
                p.r[19] = p.r[2].wrapping_add(0x000000A8);
                p.pc = 0x8011D0E0;
                return;
            }
            0x8010A33C => {
                p.cycles += 4;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[23].wrapping_add(0x00000000), 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010A458 } else { 0x8010A34C };
                if b_taken { return; }
            }
            0x8010A34C => {
                p.cycles += 2;
                p.r[31] = 0x8010A354;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A354 => {
                p.cycles += 4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[18] = p.r[16].wrapping_add(0x000000A8);
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x8010A448 } else { 0x8010A364 };
                if b_taken { return; }
            }
            0x8010A364 => {
                p.cycles += 2;
                p.r[31] = 0x8010A36C;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010A36C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000005A0));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x8010A448 } else { 0x8010A37C };
                if b_taken { return; }
            }
            0x8010A37C => {
                p.cycles += 18;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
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
                p.pc = if b_taken { 0x8010A3D4 } else { 0x8010A3C4 };
            }
            0x8010A3C4 => {
                p.cycles += 2;
                p.r[31] = 0x8010A3CC;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A3CC => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.pc = 0x8010A3E0;
                return;
            }
            0x8010A3D4 => {
                p.cycles += 2;
                p.r[31] = 0x8010A3DC;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A3DC => {
                p.cycles += 1;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.pc = 0x8010A3E0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a3e0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010A3E0 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8010A3EC;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80153FE4;
                return;
            }
            0x8010A3EC => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[3] as i32) < -11 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A448 } else { 0x8010A400 };
            }
            0x8010A400 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010A410 } else { 0x8010A40C };
            }
            0x8010A40C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010A410;
            }
            0x8010A410 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010A41C } else { 0x8010A418 };
            }
            0x8010A418 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010A41C;
            }
            0x8010A41C => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 8001 { 1 } else { 0 };
                p.pc = if b_taken { 0x8010A448 } else { 0x8010A428 };
            }
            0x8010A428 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A448 } else { 0x8010A430 };
            }
            0x8010A430 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[3] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8010A440 } else { 0x8010A438 };
            }
            0x8010A438 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A448 } else { 0x8010A440 };
            }
            0x8010A440 => {
                p.cycles += 2;
                p.r[20] = p.r[3].wrapping_add(0u32);
                p.w32(p.r[23].wrapping_add(0x00000000), p.r[18]);
                p.pc = 0x8010A448;
            }
            0x8010A448 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A34C } else { 0x8010A458 };
                if b_taken { return; }
            }
            0x8010A458 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) > 0;
                p.pc = if b_taken { 0x8010A578 } else { 0x8010A460 };
                if b_taken { return; }
            }
            0x8010A460 => {
                p.cycles += 2;
                p.r[31] = 0x8010A468;
                p.pc = 0x8011CEDC;
                return;
            }
            0x8010A468 => {
                p.cycles += 4;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.w32(p.r[23].wrapping_add(0x00000000), 0u32);
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[17] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010A578 } else { 0x8010A478 };
                if b_taken { return; }
            }
            0x8010A478 => {
                p.cycles += 1;
                p.r[16] = p.r[30] & 0xFF;
                p.pc = 0x8010A47C;
            }
            0x8010A47C => {
                p.cycles += 2;
                p.r[31] = 0x8010A484;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A484 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.r[18] = p.r[4].wrapping_add(0x000000A8);
                p.pc = if b_taken { 0x8010A498 } else { 0x8010A490 };
            }
            0x8010A490 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[21];
                p.pc = if b_taken { 0x8010A568 } else { 0x8010A498 };
                if b_taken { return; }
            }
            0x8010A498 => {
                p.cycles += 2;
                let b_taken = p.r[18] == 0u32;
                p.pc = if b_taken { 0x8010A568 } else { 0x8010A4A0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a4a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010A4A0 => {
                p.cycles += 17;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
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
                p.pc = if b_taken { 0x8010A4F4 } else { 0x8010A4E4 };
            }
            0x8010A4E4 => {
                p.cycles += 2;
                p.r[31] = 0x8010A4EC;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A4EC => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.pc = 0x8010A500;
            }
            0x8010A4F4 => {
                p.cycles += 2;
                p.r[31] = 0x8010A4FC;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A4FC => {
                p.cycles += 1;
                p.r[4] = p.r[2].wrapping_add(0x00000080);
                p.pc = 0x8010A500;
            }
            0x8010A500 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x8010A50C;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80153FE4;
                return;
            }
            0x8010A50C => {
                p.cycles += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[3] as i32) < -11 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A568 } else { 0x8010A520 };
            }
            0x8010A520 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010A530 } else { 0x8010A52C };
            }
            0x8010A52C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010A530;
            }
            0x8010A530 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010A53C } else { 0x8010A538 };
            }
            0x8010A538 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010A53C;
            }
            0x8010A53C => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 8001 { 1 } else { 0 };
                p.pc = if b_taken { 0x8010A568 } else { 0x8010A548 };
            }
            0x8010A548 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A568 } else { 0x8010A550 };
            }
            0x8010A550 => {
                p.cycles += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[2] = if (p.r[3] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                p.pc = if b_taken { 0x8010A560 } else { 0x8010A558 };
            }
            0x8010A558 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010A568 } else { 0x8010A560 };
            }
            0x8010A560 => {
                p.cycles += 2;
                p.r[20] = p.r[3].wrapping_add(0u32);
                p.w32(p.r[23].wrapping_add(0x00000000), p.r[18]);
                p.pc = 0x8010A568;
            }
            0x8010A568 => {
                p.cycles += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010A47C } else { 0x8010A578 };
                if b_taken { return; }
            }
            0x8010A578 => {
                p.cycles += 13;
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
                p.pc = j_tgt;
                return;
            }
            0x8010A5AC => {
                p.cycles += 2;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010A5B4;
            }
            0x8010A5B4 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004774)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = p.r[3] << 16;
                p.pc = if b_taken { 0x8010A5D4 } else { 0x8010A5CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a5cc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010A5CC => {
                p.cycles += 2;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8010A5E8;
            }
            0x8010A5D4 => {
                p.cycles += 4;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x8010A5B4 } else { 0x8010A5E4 };
                if b_taken { return; }
            }
            0x8010A5E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x8010A5E8;
            }
            0x8010A5E8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010A5F0 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8010A638 } else { 0x8010A61C };
            }
            0x8010A61C => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010A630;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x8010A630 => {
                p.cycles += 2;
                p.pc = 0x8010A64C;
            }
            0x8010A638 => {
                p.cycles += 5;
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010A64C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x8010A64C => {
                p.cycles += 2;
                p.r[31] = 0x8010A654;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010A5AC;
                return;
            }
            0x8010A654 => {
                p.cycles += 5;
                p.r[19] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[19] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = p.r[2] << 5;
                p.pc = if b_taken { 0x8010A670 } else { 0x8010A668 };
            }
            0x8010A668 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010A77C;
                return;
            }
            0x8010A670 => {
                p.cycles += 37;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w32(p.r[1].wrapping_add(0x00004790), p.r[17]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[4] = 0x80180000;
                p.r[4] = p.r[4].wrapping_add(0x00004778);
                p.r[3] = p.r[5].wrapping_add(p.r[4]);
                p.w32(p.r[3].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0u32 | 0x32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00004774), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.r[16] = p.r[5].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x00000000), p.r[2]);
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
                p.r[4] = 0u32 | 0x2F;
                p.pc = if b_taken { 0x8010A710 } else { 0x8010A704 };
            }
            0x8010A704 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010A754;
                return;
            }
            0x8010A710 => {
                p.cycles += 2;
                p.r[31] = 0x8010A718;
                p.pc = 0x800D1C18;
                return;
            }
            0x8010A718 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010A730 } else { 0x8010A720 };
            }
            0x8010A720 => {
                p.cycles += 2;
                p.r[31] = 0x8010A728;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x8010A728 => {
                p.cycles += 2;
                p.pc = 0x8010A738;
            }
            0x8010A730 => {
                p.cycles += 2;
                p.r[31] = 0x8010A738;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x8010A738 => {
                p.cycles += 2;
                p.r[31] = 0x8010A740;
                p.pc = 0x800D3590;
                return;
            }
            0x8010A740 => {
                p.cycles += 2;
                p.r[31] = 0x8010A748;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010a748(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010A748 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x2F;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010A754;
            }
            0x8010A754 => {
                p.cycles += 2;
                p.r[31] = 0x8010A75C;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x8010A75C => {
                p.cycles += 8;
                p.r[2] = p.r[19] << 16;
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00004776), 0u32 as u16);
                p.r[2] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x8010A77C;
            }
            0x8010A77C => {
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
            0x8010A7A0 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF80);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[22]);
                p.r[22] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[19]);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000040), 0u32);
                p.pc = 0x8010A7D8;
            }
            0x8010A7D8 => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00004774)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x8010AD94 } else { 0x8010A7F0 };
                if b_taken { return; }
            }
            0x8010A7F0 => {
                p.cycles += 17;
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
                p.pc = if b_taken { 0x8010A838 } else { 0x8010A834 };
            }
            0x8010A834 => {
                p.cycles += 1;
                p.r[22] = p.r[22].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8010A838;
            }
            0x8010A838 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x00004790));
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010A854;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x8010A854 => {
                p.cycles += 32;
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
                p.r[30] = 0u32.wrapping_add(0u32);
                p.r[4] = p.r[4].wrapping_add(0x000000A8);
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w16(p.r[1].wrapping_add(0x00004776), p.r[2] as u16);
                p.r[2] = p.r[21] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[4]);
                p.pc = if b_taken { 0x8010A8D8 } else { 0x8010A8D4 };
            }
            0x8010A8D4 => {
                p.cycles += 1;
                p.r[21] = 0u32 | 0xF;
                p.pc = 0x8010A8D8;
            }
            0x8010A8D8 => {
                p.cycles += 3;
                p.r[2] = p.r[21] & 0xFF;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010AD94 } else { 0x8010A8E4 };
                if b_taken { return; }
            }
            0x8010A8E4 => {
                p.cycles += 1;
                p.r[23] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8010A8E8;
            }
            0x8010A8E8 => {
                p.cycles += 15;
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
                p.pc = if b_taken { 0x8010A940 } else { 0x8010A924 };
            }
            0x8010A924 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r32(p.r[8].wrapping_add(0x00000008));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x8010A940 } else { 0x8010A93C };
            }
            0x8010A93C => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x8010A940;
            }
            0x8010A940 => {
                p.cycles += 2;
                p.r[31] = 0x8010A948;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x80111FB0;
                return;
            }
            0x8010A948 => {
                p.cycles += 2;
                p.r[31] = 0x8010A950;
                p.pc = 0x80138888;
                return;
            }
            0x8010A950 => {
                p.cycles += 14;
                p.r[3] = 0x51EB0000;
                p.r[3] = p.r[3] | 0x851F;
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
                p.pc = if b_taken { 0x8010A998 } else { 0x8010A988 };
                if b_taken { return; }
            }
            0x8010A988 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x8010A994;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80112094;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

