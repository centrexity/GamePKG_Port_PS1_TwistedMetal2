// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80100F7C {
        if v_pc >= 0x80100014 && v_pc <= 0x801002E8 { f_80100014(p); return; }
        if v_pc >= 0x80100318 && v_pc <= 0x80100628 { f_80100318(p); return; }
        if v_pc >= 0x80100630 && v_pc <= 0x80100940 { f_80100630(p); return; }
        if v_pc >= 0x80100948 && v_pc <= 0x80100C5C { f_80100948(p); return; }
        if v_pc >= 0x80100C64 && v_pc <= 0x80100F74 { f_80100c64(p); return; }
    } else {
        if v_pc >= 0x80100F7C && v_pc <= 0x8010127C { f_80100f7c(p); return; }
        if v_pc >= 0x8010129C && v_pc <= 0x8010157C { f_8010129c(p); return; }
        if v_pc >= 0x8010159C && v_pc <= 0x801018A0 { f_8010159c(p); return; }
        if v_pc >= 0x801018A8 && v_pc <= 0x80101B70 { f_801018a8(p); return; }
        if v_pc >= 0x80101B88 && v_pc <= 0x80101E8C { f_80101b88(p); return; }
        if v_pc >= 0x80101E9C && v_pc <= 0x80101F8C { f_80101e9c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80100014(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80100014 => {
                cyc += 8;
                p.r[2] = 0x00000001;
                p.w8(p.r[17], p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100034 => {
                cyc += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[16].wrapping_add(0x0000073C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000740), 0u32);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000053E)) as u32;
                p.r[3] = 0x80160000;
                p.r[3] = 0x80162900;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x00000744), p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000724), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000726), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000728), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000748), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000074C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000750), 0u32);
                p.w16(p.r[16].wrapping_add(0x0000072C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000072E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000730), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x00000754), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000758), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000075C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000760), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000764), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000768), 0u32);
                p.r[2] = p.ram[0x58A40] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x0000076C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A40] >> 16;
                                p.w16(p.r[16].wrapping_add(0x0000076E), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x00000770), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] >> 16;
                                p.w16(p.r[16].wrapping_add(0x00000772), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x00000774), p.r[2] as u16);
                p.r[2] = 0x80160000;
                cur_pc = 0x801000F4;
            }
            0x801000F4 => {
                cyc += 77;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000290A)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000776), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x00000778), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] >> 16;
                                p.w16(p.r[16].wrapping_add(0x0000077A), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A44] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x0000077C), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A45];
                                p.w32(p.r[16].wrapping_add(0x00000780), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A46];
                                p.w32(p.r[16].wrapping_add(0x00000784), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A47];
                                p.w32(p.r[16].wrapping_add(0x00000788), p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.w16(p.r[16].wrapping_add(0x000007AC), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A40] >> 16;
                                p.w16(p.r[16].wrapping_add(0x000007AE), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x000007B0), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A41] >> 16;
                                p.w16(p.r[16].wrapping_add(0x000007B2), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x000007B4), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A42] >> 16;
                                p.w16(p.r[16].wrapping_add(0x000007B6), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x000007B8), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A43] >> 16;
                                p.w16(p.r[16].wrapping_add(0x000007BA), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A44] & 0xFFFF;
                                p.w16(p.r[16].wrapping_add(0x000007BC), p.r[2] as u16);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A45];
                                p.w32(p.r[16].wrapping_add(0x000007C0), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A46];
                                p.w32(p.r[16].wrapping_add(0x000007C4), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58A47];
                p.r[4] = p.r[16].wrapping_add(0x0000006C);
                p.w32(p.r[16].wrapping_add(0x000007C8), p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000448), 0u32 as u8);
                p.r[31] = 0x80100228;
                p.cycles = cyc; p.pc = 0x800FDC20; return;
            }
            0x80100228 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80100234;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800DF84C; return;
            }
            0x80100234 => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x000000D8);
                p.r[2] = 0x00000001;
                p.w32(p.r[16].wrapping_add(0x0000059C), p.r[2]);
                p.r[31] = 0x80100248;
                p.r[17] = p.r[16].wrapping_add(0x000004FC);
                p.cycles = cyc; p.pc = 0x800E4D54; return;
            }
            0x80100248 => {
                cyc += 2;
                p.r[31] = 0x80100250;
                p.cycles = cyc; p.pc = 0x8011D94C; return;
            }
            0x80100250 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x8010025C;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x800FFECC; return;
            }
            0x8010025C => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x80100268;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800FE15C; return;
            }
            0x80100268 => {
                cyc += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000054E)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x8010027C;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800FE478; return;
            }
            0x8010027C => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80100288;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800FDFC4; return;
            }
            0x80100288 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x80100294;
                p.r[4] = p.r[16].wrapping_add(0x000005E4);
                p.cycles = cyc; p.pc = 0x800FF638; return;
            }
            0x80100294 => {
                cyc += 21;
                p.r[2] = 0x00000140;
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = 0x000000A0;
                p.w16(p.r[16].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = 0x00000258;
                p.w16(p.r[16].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[2] = 0x000003E8;
                p.w16(p.r[16].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[2] = 0x000007D0;
                p.w16(p.r[16].wrapping_add(0x0000001E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000536)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x000005A0), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801002E8 => {
                cyc += 12;
                p.w8(p.r[4], 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000009), 0u32 as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100318(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80100318 => {
                cyc += 32;
                p.w16(p.r[4].wrapping_add(0x0000001A), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000001C), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000001E), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000022), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000024), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000026), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000028), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x00000030), 0u32 as u16);
                p.w16(p.r[4].wrapping_add(0x0000002A), 0u32 as u16);
                p.w8(p.r[4], 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000009), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000A), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000B), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000C), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000000D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000018), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000002E), 0u32 as u16);
                p.w8(p.r[4].wrapping_add(0x00000010), 0u32 as u8);
                p.w32(p.r[4].wrapping_add(0x00000050), 0u32);
                p.w8(p.r[4].wrapping_add(0x00000012), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000013), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000015), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000014), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000016), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000017), 0u32 as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100398 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r32(p.r[28].wrapping_add(0x000000F8));
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[7];
                p.r[2] = p.r[4].wrapping_add(0x00000001);
                p.r[4] = p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x801003D0;
                p.r[17] = p.r[17].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x801003D0 => {
                cyc += 9;
                p.r[4] = p.r[16];
                p.r[16] = p.r[17] << 3;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000420), p.r[2] as u16);
                p.r[31] = 0x801003F4;
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801003F4 => {
                cyc += 33;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000422), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x0000042C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w32(p.r[1].wrapping_add(0x00000430), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000424), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000428), p.r[19] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x0000042A), p.r[19] as u16);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w16(p.r[1].wrapping_add(0x00000426), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100478 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000000F8));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100488 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000080;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEE78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801004B4;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801004B4 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                cur_pc = if b_taken { 0x80100528 } else { 0x801004D4 };
            }
            0x801004D4 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801004D4 } else { 0x80100520 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100520 => {
                cyc += 2;
                cur_pc = 0x80100554;
            }
            0x80100528 => {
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
                cur_pc = if b_taken { 0x80100528 } else { 0x80100554 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100554 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100590 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000038;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEE88;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801005BC;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801005BC => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                if b_taken { p.cycles = cyc; p.pc = 0x80100630; return; }
                cur_pc = 0x801005DC;
            }
            0x801005DC => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801005DC } else { 0x80100628 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100628 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8010065C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100630(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80100630 => {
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
                cur_pc = if b_taken { 0x80100630 } else { 0x8010065C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010065C => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100698 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000008D;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEE9C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801006C4;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801006C4 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                cur_pc = if b_taken { 0x80100738 } else { 0x801006E4 };
            }
            0x801006E4 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801006E4 } else { 0x80100730 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100730 => {
                cyc += 2;
                cur_pc = 0x80100764;
            }
            0x80100738 => {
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
                cur_pc = if b_taken { 0x80100738 } else { 0x80100764 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100764 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801007A0 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x000000CE;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEEAC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801007CC;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801007CC => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                cur_pc = if b_taken { 0x80100840 } else { 0x801007EC };
            }
            0x801007EC => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801007EC } else { 0x80100838 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100838 => {
                cyc += 2;
                cur_pc = 0x8010086C;
            }
            0x80100840 => {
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
                cur_pc = if b_taken { 0x80100840 } else { 0x8010086C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010086C => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801008A8 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000043;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEEC0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x801008D4;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801008D4 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                if b_taken { p.cycles = cyc; p.pc = 0x80100948; return; }
                cur_pc = 0x801008F4;
            }
            0x801008F4 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801008F4 } else { 0x80100940 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100940 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80100974; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100948(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80100948 => {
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
                cur_pc = if b_taken { 0x80100948 } else { 0x80100974 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100974 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801009B0 => {
                cyc += 12;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x000000C8;
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.r[2] = 0x00000002;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEED4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000FC), p.r[2]);
                p.r[31] = 0x801009E0;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801009E0 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                cur_pc = if b_taken { 0x80100A54 } else { 0x80100A00 };
            }
            0x80100A00 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80100A00 } else { 0x80100A4C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100A4C => {
                cyc += 2;
                cur_pc = 0x80100A80;
            }
            0x80100A54 => {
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
                cur_pc = if b_taken { 0x80100A54 } else { 0x80100A80 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100A80 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100ABC => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000001A;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEEE8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100AE8;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80100AE8 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                cur_pc = if b_taken { 0x80100B5C } else { 0x80100B08 };
            }
            0x80100B08 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80100B08 } else { 0x80100B54 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100B54 => {
                cyc += 2;
                cur_pc = 0x80100B88;
            }
            0x80100B5C => {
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
                cur_pc = if b_taken { 0x80100B5C } else { 0x80100B88 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100B88 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100BC4 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000008;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEEFC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100BF0;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80100BF0 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                if b_taken { p.cycles = cyc; p.pc = 0x80100C64; return; }
                cur_pc = 0x80100C10;
            }
            0x80100C10 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80100C10 } else { 0x80100C5C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100C5C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80100C90; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100c64(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80100C64 => {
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
                cur_pc = if b_taken { 0x80100C64 } else { 0x80100C90 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100C90 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100CCC => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000032;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEF0C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100CF8;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80100CF8 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                cur_pc = if b_taken { 0x80100D6C } else { 0x80100D18 };
            }
            0x80100D18 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80100D18 } else { 0x80100D64 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100D64 => {
                cyc += 2;
                cur_pc = 0x80100D98;
            }
            0x80100D6C => {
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
                cur_pc = if b_taken { 0x80100D6C } else { 0x80100D98 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100D98 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100DD4 => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000002E;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEF20;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100E00;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80100E00 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                cur_pc = if b_taken { 0x80100E74 } else { 0x80100E20 };
            }
            0x80100E20 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80100E20 } else { 0x80100E6C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100E6C => {
                cyc += 2;
                cur_pc = 0x80100EA0;
            }
            0x80100E74 => {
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
                cur_pc = if b_taken { 0x80100E74 } else { 0x80100EA0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100EA0 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100EDC => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000000A;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEF30;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000000F8), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x000000FC), 0u32);
                p.r[31] = 0x80100F08;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80100F08 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B0418;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001890);
                if b_taken { p.cycles = cyc; p.pc = 0x80100F7C; return; }
                cur_pc = 0x80100F28;
            }
            0x80100F28 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80100F28 } else { 0x80100F74 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100F74 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80100FA8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80100f7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80100F7C => {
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
                cur_pc = if b_taken { 0x80100F7C } else { 0x80100FA8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80100FA8 => {
                cyc += 15;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80100FE4 => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000013;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEF44;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x8010100C;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8010100C => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x80101080 } else { 0x8010102C };
            }
            0x8010102C => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8010102C } else { 0x80101078 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101078 => {
                cyc += 2;
                cur_pc = 0x801010AC;
            }
            0x80101080 => {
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
                cur_pc = if b_taken { 0x80101080 } else { 0x801010AC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801010AC => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801010CC => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000000C;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEF54;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x801010F4;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801010F4 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x80101168 } else { 0x80101114 };
            }
            0x80101114 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80101114 } else { 0x80101160 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101160 => {
                cyc += 2;
                cur_pc = 0x80101194;
            }
            0x80101168 => {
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
                cur_pc = if b_taken { 0x80101168 } else { 0x80101194 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101194 => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801011B4 => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000023;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEF68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x801011DC;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801011DC => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x80101250 } else { 0x801011FC };
            }
            0x801011FC => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801011FC } else { 0x80101248 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101248 => {
                cyc += 2;
                cur_pc = 0x8010127C;
            }
            0x80101250 => {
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
                cur_pc = if b_taken { 0x80101250 } else { 0x8010127C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010127C => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010129c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010129C => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000017;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEF78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x801012C4;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801012C4 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x80101338 } else { 0x801012E4 };
            }
            0x801012E4 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801012E4 } else { 0x80101330 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101330 => {
                cyc += 2;
                cur_pc = 0x80101364;
            }
            0x80101338 => {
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
                cur_pc = if b_taken { 0x80101338 } else { 0x80101364 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101364 => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101384 => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000016;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEF8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x801013AC;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x801013AC => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x80101420 } else { 0x801013CC };
            }
            0x801013CC => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801013CC } else { 0x80101418 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101418 => {
                cyc += 2;
                cur_pc = 0x8010144C;
            }
            0x80101420 => {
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
                cur_pc = if b_taken { 0x80101420 } else { 0x8010144C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010144C => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010146C => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000019;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEFA0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x80101494;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80101494 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x80101508 } else { 0x801014B4 };
            }
            0x801014B4 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x801014B4 } else { 0x80101500 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101500 => {
                cyc += 2;
                cur_pc = 0x80101534;
            }
            0x80101508 => {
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
                cur_pc = if b_taken { 0x80101508 } else { 0x80101534 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101534 => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101554 => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000018;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEFB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x8010157C;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8010157C => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                p.cycles = cyc; p.pc = if b_taken { 0x801015F0 } else { 0x8010159C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010159c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8010159C => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8010159C } else { 0x801015E8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801015E8 => {
                cyc += 2;
                cur_pc = 0x8010161C;
            }
            0x801015F0 => {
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
                cur_pc = if b_taken { 0x801015F0 } else { 0x8010161C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8010161C => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010163C => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000007;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEFC8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x80101664;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80101664 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x801016D8 } else { 0x80101684 };
            }
            0x80101684 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80101684 } else { 0x801016D0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801016D0 => {
                cyc += 2;
                cur_pc = 0x80101704;
            }
            0x801016D8 => {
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
                cur_pc = if b_taken { 0x801016D8 } else { 0x80101704 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101704 => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101724 => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000002;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEFD8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x8010174C;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8010174C => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x801017C0 } else { 0x8010176C };
            }
            0x8010176C => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8010176C } else { 0x801017B8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801017B8 => {
                cyc += 2;
                cur_pc = 0x801017EC;
            }
            0x801017C0 => {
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
                cur_pc = if b_taken { 0x801017C0 } else { 0x801017EC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801017EC => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8010180C => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000002;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEFEC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x80101834;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80101834 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                if b_taken { p.cycles = cyc; p.pc = 0x801018A8; return; }
                cur_pc = 0x80101854;
            }
            0x80101854 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80101854 } else { 0x801018A0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801018A0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801018D4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801018a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801018A8 => {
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
                cur_pc = if b_taken { 0x801018A8 } else { 0x801018D4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801018D4 => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801018F4 => {
                cyc += 10;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000000E;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEFFC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000100), p.r[2]);
                p.r[31] = 0x8010191C;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8010191C => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801A9848;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00001790);
                cur_pc = if b_taken { 0x80101990 } else { 0x8010193C };
            }
            0x8010193C => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x8010193C } else { 0x80101988 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101988 => {
                cyc += 2;
                cur_pc = 0x801019BC;
            }
            0x80101990 => {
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
                cur_pc = if b_taken { 0x80101990 } else { 0x801019BC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801019BC => {
                cyc += 8;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.op_swr(p.r[7], p.r[2]);
                let j_tgt = p.r[31];
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801019DC => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x801019E0;
            }
            0x801019E0 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00002B46), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801019E0 } else { 0x801019FC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801019FC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101A04 => {
                cyc += 6;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B2B55;
                p.r[2] = ((p.ram[0x6CAD5] >> 8) as i8 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x80101AA8 } else { 0x80101A1C };
            }
            0x80101A1C => {
                cyc += 4;
                p.r[11] = p.r[3].wrapping_add(0xFFFFFFD5);
                p.r[10] = p.r[3];
                p.r[9] = p.r[10].wrapping_add(0xFFFFFFD3);
                p.r[8] = p.r[9];
                cur_pc = 0x80101A2C;
            }
            0x80101A2C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[8]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[4];
                p.r[3] = p.r[7] << 1;
                cur_pc = if b_taken { 0x80101A94 } else { 0x80101A44 };
            }
            0x80101A44 => {
                cyc += 5;
                p.r[2] = (p.r8(p.r[9].wrapping_add(0x0000002D)) as i8 as i32) as u32;
                                p.r[2] = if (p.r[7] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[7];
                cur_pc = if b_taken { 0x80101A84 } else { 0x80101A58 };
            }
            0x80101A58 => {
                cyc += 2;
                p.r[5] = p.r[3].wrapping_add(p.r[9]);
                p.r[3] = p.r[3].wrapping_add(p.r[11]);
                cur_pc = 0x80101A60;
            }
            0x80101A60 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.w16(p.r[5], p.r[2] as u16);
                p.r[2] = (p.r8(p.r[9].wrapping_add(0x0000002D)) as i8 as i32) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80101A60 } else { 0x80101A84 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101A84 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[10]) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[10], p.r[2] as u8);
                cur_pc = 0x80101A94;
            }
            0x80101A94 => {
                cyc += 5;
                p.r[2] = (p.r8(p.r[10]) as i8 as i32) as u32;
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x80101A2C } else { 0x80101AA8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101AA8 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101AB4 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80101AC4;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x80101AC4 => {
                cyc += 37;
                p.r[2] = 0x0000000A;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000006;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, p.r[2] as u16);
                p.r[2] = 0x0000000A;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x00000015;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x00000018;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x0000001C;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000027;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x00000032;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000037;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x00000040;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101B58 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000004F;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80101B70;
                p.cycles = cyc; p.pc = 0x80101AB4; return;
            }
            0x80101B70 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF010;
                p.r[31] = 0x80101B88;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80101b88(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80101B88 => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x80101BFC } else { 0x80101BA8 };
            }
            0x80101BA8 => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80101BA8 } else { 0x80101BF4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101BF4 => {
                cyc += 2;
                cur_pc = 0x80101C28;
            }
            0x80101BFC => {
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
                cur_pc = if b_taken { 0x80101BFC } else { 0x80101C28 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101C28 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101C38 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80101C48;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x80101C48 => {
                cyc += 37;
                p.r[2] = 0x0000000A;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000005;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x0000000C;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x00000011;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x00000013;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000015;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x00000017;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000019;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101CDC => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000021;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80101CF4;
                p.cycles = cyc; p.pc = 0x80101C38; return;
            }
            0x80101CF4 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF020;
                p.r[31] = 0x80101D0C;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80101D0C => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x80101D80 } else { 0x80101D2C };
            }
            0x80101D2C => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80101D2C } else { 0x80101D78 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101D78 => {
                cyc += 2;
                cur_pc = 0x80101DAC;
            }
            0x80101D80 => {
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
                cur_pc = if b_taken { 0x80101D80 } else { 0x80101DAC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101DAC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101DBC => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80101DCC;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x80101DCC => {
                cyc += 48;
                p.r[2] = 0x0000000F;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000041;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, p.r[2] as u16);
                p.r[2] = 0x0000003F;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x0000003D;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x0000003B;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x00000039;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x00000036;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000034;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x00000033;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000031;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x00000028;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[2] = 0x00000024;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACF, 0, p.r[2] as u16);
                p.r[2] = 0x0000001F;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACF, 16, p.r[2] as u16);
                p.r[2] = 0x00000013;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CAD0, 0, p.r[2] as u16);
                p.r[2] = 0x0000000E;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CAD0, 16, p.r[2] as u16);
                p.r[2] = 0x00000008;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CAD1, 0, p.r[2] as u16);
                cur_pc = 0x80101E8C;
            }
            0x80101E8C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80101e9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80101E9C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x0000004F;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000104), p.r[2]);
                p.r[31] = 0x80101EB4;
                p.cycles = cyc; p.pc = 0x80101DBC; return;
            }
            0x80101EB4 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF034;
                p.r[31] = 0x80101ECC;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80101ECC => {
                cyc += 8;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x60356];
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801B1DE8;
                p.r[2] = p.r[6] | p.r[7];
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6].wrapping_add(0x00000D20);
                cur_pc = if b_taken { 0x80101F40 } else { 0x80101EEC };
            }
            0x80101EEC => {
                cyc += 19;
                p.r[2] = p.op_lwl(p.r[6].wrapping_add(0x00000003), p.r[2]);
                p.r[2] = p.op_lwr(p.r[6], p.r[2]);
                p.r[3] = p.op_lwl(p.r[6].wrapping_add(0x00000007), p.r[3]);
                p.r[3] = p.op_lwr(p.r[6].wrapping_add(0x00000004), p.r[3]);
                p.r[4] = p.op_lwl(p.r[6].wrapping_add(0x0000000B), p.r[4]);
                p.r[4] = p.op_lwr(p.r[6].wrapping_add(0x00000008), p.r[4]);
                p.r[5] = p.op_lwl(p.r[6].wrapping_add(0x0000000F), p.r[5]);
                p.r[5] = p.op_lwr(p.r[6].wrapping_add(0x0000000C), p.r[5]);
                p.op_swl(p.r[7].wrapping_add(0x00000003), p.r[2]);
                p.op_swr(p.r[7], p.r[2]);
                p.op_swl(p.r[7].wrapping_add(0x00000007), p.r[3]);
                p.op_swr(p.r[7].wrapping_add(0x00000004), p.r[3]);
                p.op_swl(p.r[7].wrapping_add(0x0000000B), p.r[4]);
                p.op_swr(p.r[7].wrapping_add(0x00000008), p.r[4]);
                p.op_swl(p.r[7].wrapping_add(0x0000000F), p.r[5]);
                p.op_swr(p.r[7].wrapping_add(0x0000000C), p.r[5]);
                p.r[6] = p.r[6].wrapping_add(0x00000010);
                let b_taken = p.r[6] != p.r[8];
                p.r[7] = p.r[7].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80101EEC } else { 0x80101F38 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101F38 => {
                cyc += 2;
                cur_pc = 0x80101F6C;
            }
            0x80101F40 => {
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
                cur_pc = if b_taken { 0x80101F40 } else { 0x80101F6C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80101F6C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80101F7C => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80101F8C;
                p.cycles = cyc; p.pc = 0x801019DC; return;
            }
            0x80101F8C => {
                cyc += 40;
                p.r[2] = 0x0000000B;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAD5, 8, p.r[2] as u8);
                p.r[2] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 0, p.r[2] as u16);
                p.r[2] = 0x00000004;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACA, 16, p.r[2] as u16);
                p.r[2] = 0x00000006;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 0, p.r[2] as u16);
                p.r[2] = 0x00000009;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACB, 16, p.r[2] as u16);
                p.r[2] = 0x0000000B;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 0, p.r[2] as u16);
                p.r[2] = 0x0000000E;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACC, 16, p.r[2] as u16);
                p.r[2] = 0x00000025;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 0, p.r[2] as u16);
                p.r[2] = 0x0000002C;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACD, 16, p.r[2] as u16);
                p.r[2] = 0x00000037;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 0, p.r[2] as u16);
                p.r[2] = 0x00000039;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACE, 16, p.r[2] as u16);
                p.r[2] = 0x00000052;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CACF, 0, p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

