// Top-level O(1) page-bucketed static PC dispatcher for Twisted Metal 2 (USA).
// Zero runtime instruction fetch or opcode decode.

use crate::psx::Psx;

fn dispatch_lo(p: &mut Psx, page: u32) {
    match page {
        0 => crate::recomp::c_00::dispatch(p),
        1 => crate::recomp::c_01::dispatch(p),
        2 => crate::recomp::c_02::dispatch(p),
        3 => crate::recomp::c_03::dispatch(p),
        4 => crate::recomp::c_04::dispatch(p),
        5 => crate::recomp::c_05::dispatch(p),
        6 => crate::recomp::c_06::dispatch(p),
        7 => crate::recomp::c_07::dispatch(p),
        8 => crate::recomp::c_08::dispatch(p),
        9 => crate::recomp::c_09::dispatch(p),
        10 => crate::recomp::c_10::dispatch(p),
        11 => crate::recomp::c_11::dispatch(p),
        12 => crate::recomp::c_12::dispatch(p),
        13 => crate::recomp::c_13::dispatch(p),
        14 => crate::recomp::c_14::dispatch(p),
        15 => crate::recomp::c_15::dispatch(p),
        16 => crate::recomp::c_16::dispatch(p),
        17 => crate::recomp::c_17::dispatch(p),
        18 => crate::recomp::c_18::dispatch(p),
        19 => crate::recomp::c_19::dispatch(p),
        20 => crate::recomp::c_20::dispatch(p),
        21 => crate::recomp::c_21::dispatch(p),
        22 => crate::recomp::c_22::dispatch(p),
        23 => crate::recomp::c_23::dispatch(p),
        24 => crate::recomp::c_24::dispatch(p),
        25 => crate::recomp::c_25::dispatch(p),
        26 => crate::recomp::c_26::dispatch(p),
        27 => crate::recomp::c_27::dispatch(p),
        28 => crate::recomp::c_28::dispatch(p),
        29 => crate::recomp::c_29::dispatch(p),
        30 => crate::recomp::c_30::dispatch(p),
        31 => crate::recomp::c_31::dispatch(p),
        32 => crate::recomp::c_32::dispatch(p),
        33 => crate::recomp::c_33::dispatch(p),
        34 => crate::recomp::c_34::dispatch(p),
        35 => crate::recomp::c_35::dispatch(p),
        36 => crate::recomp::c_36::dispatch(p),
        37 => crate::recomp::c_37::dispatch(p),
        _ => p.on_uncompiled(),
    }
}

fn dispatch_hi(p: &mut Psx, page: u32) {
    match page {
        38 => crate::recomp::c_38::dispatch(p),
        39 => crate::recomp::c_39::dispatch(p),
        40 => crate::recomp::c_40::dispatch(p),
        41 => crate::recomp::c_41::dispatch(p),
        42 => crate::recomp::c_42::dispatch(p),
        43 => crate::recomp::c_43::dispatch(p),
        44 => crate::recomp::c_44::dispatch(p),
        45 => crate::recomp::c_45::dispatch(p),
        46 => crate::recomp::c_46::dispatch(p),
        47 => crate::recomp::c_47::dispatch(p),
        48 => crate::recomp::c_48::dispatch(p),
        49 => crate::recomp::c_49::dispatch(p),
        50 => crate::recomp::c_50::dispatch(p),
        51 => crate::recomp::c_51::dispatch(p),
        52 => crate::recomp::c_52::dispatch(p),
        53 => crate::recomp::c_53::dispatch(p),
        54 => crate::recomp::c_54::dispatch(p),
        55 => crate::recomp::c_55::dispatch(p),
        56 => crate::recomp::c_56::dispatch(p),
        57 => crate::recomp::c_57::dispatch(p),
        58 => crate::recomp::c_58::dispatch(p),
        59 => crate::recomp::c_59::dispatch(p),
        60 => crate::recomp::c_60::dispatch(p),
        61 => crate::recomp::c_61::dispatch(p),
        62 => crate::recomp::c_62::dispatch(p),
        63 => crate::recomp::c_63::dispatch(p),
        64 => crate::recomp::c_64::dispatch(p),
        65 => crate::recomp::c_65::dispatch(p),
        66 => crate::recomp::c_66::dispatch(p),
        67 => crate::recomp::c_67::dispatch(p),
        68 => crate::recomp::c_68::dispatch(p),
        69 => crate::recomp::c_69::dispatch(p),
        70 => crate::recomp::c_70::dispatch(p),
        71 => crate::recomp::c_71::dispatch(p),
        72 => crate::recomp::c_72::dispatch(p),
        73 => crate::recomp::c_73::dispatch(p),
        74 => crate::recomp::c_74::dispatch(p),
        75 => crate::recomp::c_75::dispatch(p),
        _ => p.on_uncompiled(),
    }
}

pub fn dispatch(p: &mut Psx) {
    let v_pc = (p.pc & 0x1FFF_FFFF) | 0x8000_0000;
    if v_pc < 0x800CC000 {
        if v_pc == 0x8000_00A0 { p.bios_call(0xA0); return; }
        if v_pc == 0x8000_00B0 { p.bios_call(0xB0); return; }
        if v_pc == 0x8000_00C0 { p.bios_call(0xC0); return; }
        if v_pc == 0x8000_0080 { p.bios_exception_return(); return; }
        p.on_uncompiled();
        return;
    }
    p.pc = v_pc;
    let page = (v_pc - 0x800CC000) >> 13;
    if page < 38 {
        dispatch_lo(p, page);
    } else {
        dispatch_hi(p, page);
    }
}
