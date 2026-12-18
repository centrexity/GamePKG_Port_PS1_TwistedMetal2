// Top-level static PC dispatcher for Twisted Metal 2 (USA) (SCUS_943.06).
// Zero runtime instruction fetch or opcode decode.

use crate::psx::Psx;

fn dispatch_q0(p: &mut Psx, v_pc: u32) {
    if v_pc < 0x800DEF08 {
        if v_pc < 0x800D6000 {
            if v_pc >= 0x800CDC54 && v_pc <= 0x800D1BC8 { crate::recomp::c_00::dispatch(p); return; }
            if v_pc >= 0x800D1BF0 && v_pc <= 0x800D27EC { crate::recomp::c_01::dispatch(p); return; }
            if v_pc >= 0x800D27F4 && v_pc <= 0x800D3678 { crate::recomp::c_02::dispatch(p); return; }
            if v_pc >= 0x800D3684 && v_pc <= 0x800D49C8 { crate::recomp::c_03::dispatch(p); return; }
            if v_pc >= 0x800D49E4 && v_pc <= 0x800D5FE8 { crate::recomp::c_04::dispatch(p); return; }
        } else {
            if v_pc >= 0x800D6000 && v_pc <= 0x800D75C8 { crate::recomp::c_05::dispatch(p); return; }
            if v_pc >= 0x800D75DC && v_pc <= 0x800D8D58 { crate::recomp::c_06::dispatch(p); return; }
            if v_pc >= 0x800D8E18 && v_pc <= 0x800DAD30 { crate::recomp::c_07::dispatch(p); return; }
            if v_pc >= 0x800DAD3C && v_pc <= 0x800DC440 { crate::recomp::c_08::dispatch(p); return; }
            if v_pc >= 0x800DC45C && v_pc <= 0x800DDA14 { crate::recomp::c_09::dispatch(p); return; }
            if v_pc >= 0x800DDA1C && v_pc <= 0x800DEF00 { crate::recomp::c_10::dispatch(p); return; }
        }
    } else {
        if v_pc < 0x800E77D4 {
            if v_pc >= 0x800DEF08 && v_pc <= 0x800E03EC { crate::recomp::c_11::dispatch(p); return; }
            if v_pc >= 0x800E03F0 && v_pc <= 0x800E1BEC { crate::recomp::c_12::dispatch(p); return; }
            if v_pc >= 0x800E1C0C && v_pc <= 0x800E352C { crate::recomp::c_13::dispatch(p); return; }
            if v_pc >= 0x800E3534 && v_pc <= 0x800E4D84 { crate::recomp::c_14::dispatch(p); return; }
            if v_pc >= 0x800E4D8C && v_pc <= 0x800E6228 { crate::recomp::c_15::dispatch(p); return; }
            if v_pc >= 0x800E622C && v_pc <= 0x800E77CC { crate::recomp::c_16::dispatch(p); return; }
        } else {
            if v_pc >= 0x800E77D4 && v_pc <= 0x800E9064 { crate::recomp::c_17::dispatch(p); return; }
            if v_pc >= 0x800E9080 && v_pc <= 0x800EA604 { crate::recomp::c_18::dispatch(p); return; }
            if v_pc >= 0x800EA614 && v_pc <= 0x800EBB14 { crate::recomp::c_19::dispatch(p); return; }
            if v_pc >= 0x800EBB1C && v_pc <= 0x800ED19C { crate::recomp::c_20::dispatch(p); return; }
            if v_pc >= 0x800ED1AC && v_pc <= 0x800EE9DC { crate::recomp::c_21::dispatch(p); return; }
            if v_pc >= 0x800EE9E0 && v_pc <= 0x800F043C { crate::recomp::c_22::dispatch(p); return; }
        }
    }
    p.on_uncompiled();
}

fn dispatch_q1(p: &mut Psx, v_pc: u32) {
    if v_pc < 0x80104C00 {
        if v_pc < 0x800F850C {
            if v_pc >= 0x800F0448 && v_pc <= 0x800F1C80 { crate::recomp::c_23::dispatch(p); return; }
            if v_pc >= 0x800F1C90 && v_pc <= 0x800F3830 { crate::recomp::c_24::dispatch(p); return; }
            if v_pc >= 0x800F3838 && v_pc <= 0x800F4BE4 { crate::recomp::c_25::dispatch(p); return; }
            if v_pc >= 0x800F4BE8 && v_pc <= 0x800F6464 { crate::recomp::c_26::dispatch(p); return; }
            if v_pc >= 0x800F6480 && v_pc <= 0x800F8500 { crate::recomp::c_27::dispatch(p); return; }
        } else {
            if v_pc >= 0x800F850C && v_pc <= 0x800FAD20 { crate::recomp::c_28::dispatch(p); return; }
            if v_pc >= 0x800FAD5C && v_pc <= 0x800FD044 { crate::recomp::c_29::dispatch(p); return; }
            if v_pc >= 0x800FD050 && v_pc <= 0x800FEA20 { crate::recomp::c_30::dispatch(p); return; }
            if v_pc >= 0x800FEA68 && v_pc <= 0x8010100C { crate::recomp::c_31::dispatch(p); return; }
            if v_pc >= 0x8010102C && v_pc <= 0x80103490 { crate::recomp::c_32::dispatch(p); return; }
            if v_pc >= 0x801034A0 && v_pc <= 0x80104BDC { crate::recomp::c_33::dispatch(p); return; }
        }
    } else {
        if v_pc < 0x8010CDC0 {
            if v_pc >= 0x80104C00 && v_pc <= 0x801063A8 { crate::recomp::c_34::dispatch(p); return; }
            if v_pc >= 0x801063B0 && v_pc <= 0x8010795C { crate::recomp::c_35::dispatch(p); return; }
            if v_pc >= 0x80107964 && v_pc <= 0x80109250 { crate::recomp::c_36::dispatch(p); return; }
            if v_pc >= 0x80109260 && v_pc <= 0x8010A988 { crate::recomp::c_37::dispatch(p); return; }
            if v_pc >= 0x8010A994 && v_pc <= 0x8010BC00 { crate::recomp::c_38::dispatch(p); return; }
            if v_pc >= 0x8010BC18 && v_pc <= 0x8010CDA4 { crate::recomp::c_39::dispatch(p); return; }
        } else {
            if v_pc >= 0x8010CDC0 && v_pc <= 0x8010E744 { crate::recomp::c_40::dispatch(p); return; }
            if v_pc >= 0x8010E794 && v_pc <= 0x80110084 { crate::recomp::c_41::dispatch(p); return; }
            if v_pc >= 0x80110088 && v_pc <= 0x801118F8 { crate::recomp::c_42::dispatch(p); return; }
            if v_pc >= 0x80111904 && v_pc <= 0x80113590 { crate::recomp::c_43::dispatch(p); return; }
            if v_pc >= 0x801135B0 && v_pc <= 0x801151D0 { crate::recomp::c_44::dispatch(p); return; }
            if v_pc >= 0x801151E0 && v_pc <= 0x80116F00 { crate::recomp::c_45::dispatch(p); return; }
        }
    }
    p.on_uncompiled();
}

fn dispatch_q2(p: &mut Psx, v_pc: u32) {
    if v_pc < 0x801287F4 {
        if v_pc < 0x8011ECD4 {
            if v_pc >= 0x80116F08 && v_pc <= 0x80118E0C { crate::recomp::c_46::dispatch(p); return; }
            if v_pc >= 0x80118E30 && v_pc <= 0x8011A314 { crate::recomp::c_47::dispatch(p); return; }
            if v_pc >= 0x8011A324 && v_pc <= 0x8011BBB0 { crate::recomp::c_48::dispatch(p); return; }
            if v_pc >= 0x8011BBB4 && v_pc <= 0x8011D344 { crate::recomp::c_49::dispatch(p); return; }
            if v_pc >= 0x8011D350 && v_pc <= 0x8011ECC4 { crate::recomp::c_50::dispatch(p); return; }
        } else {
            if v_pc >= 0x8011ECD4 && v_pc <= 0x80120E9C { crate::recomp::c_51::dispatch(p); return; }
            if v_pc >= 0x80120EA4 && v_pc <= 0x801228FC { crate::recomp::c_52::dispatch(p); return; }
            if v_pc >= 0x80122904 && v_pc <= 0x801240AC { crate::recomp::c_53::dispatch(p); return; }
            if v_pc >= 0x801240B8 && v_pc <= 0x801256C8 { crate::recomp::c_54::dispatch(p); return; }
            if v_pc >= 0x801256D4 && v_pc <= 0x8012742C { crate::recomp::c_55::dispatch(p); return; }
            if v_pc >= 0x80127434 && v_pc <= 0x801287E8 { crate::recomp::c_56::dispatch(p); return; }
        }
    } else {
        if v_pc < 0x80131E30 {
            if v_pc >= 0x801287F4 && v_pc <= 0x80129AC4 { crate::recomp::c_57::dispatch(p); return; }
            if v_pc >= 0x80129ACC && v_pc <= 0x8012B870 { crate::recomp::c_58::dispatch(p); return; }
            if v_pc >= 0x8012B87C && v_pc <= 0x8012CD30 { crate::recomp::c_59::dispatch(p); return; }
            if v_pc >= 0x8012CD3C && v_pc <= 0x8012E7FC { crate::recomp::c_60::dispatch(p); return; }
            if v_pc >= 0x8012E804 && v_pc <= 0x8013023C { crate::recomp::c_61::dispatch(p); return; }
            if v_pc >= 0x80130254 && v_pc <= 0x80131E24 { crate::recomp::c_62::dispatch(p); return; }
        } else {
            if v_pc >= 0x80131E30 && v_pc <= 0x80133998 { crate::recomp::c_63::dispatch(p); return; }
            if v_pc >= 0x801339B0 && v_pc <= 0x80135594 { crate::recomp::c_64::dispatch(p); return; }
            if v_pc >= 0x801355B0 && v_pc <= 0x80136F0C { crate::recomp::c_65::dispatch(p); return; }
            if v_pc >= 0x80136F28 && v_pc <= 0x80138B40 { crate::recomp::c_66::dispatch(p); return; }
            if v_pc >= 0x80138B58 && v_pc <= 0x8013A314 { crate::recomp::c_67::dispatch(p); return; }
            if v_pc >= 0x8013A32C && v_pc <= 0x8013BD3C { crate::recomp::c_68::dispatch(p); return; }
        }
    }
    p.on_uncompiled();
}

fn dispatch_q3(p: &mut Psx, v_pc: u32) {
    if v_pc < 0x8014FD60 {
        if v_pc < 0x8014597C {
            if v_pc >= 0x8013BD68 && v_pc <= 0x8013D970 { crate::recomp::c_69::dispatch(p); return; }
            if v_pc >= 0x8013D988 && v_pc <= 0x8013FEB4 { crate::recomp::c_70::dispatch(p); return; }
            if v_pc >= 0x8013FEBC && v_pc <= 0x80141DE4 { crate::recomp::c_71::dispatch(p); return; }
            if v_pc >= 0x80141DF4 && v_pc <= 0x80143C98 { crate::recomp::c_72::dispatch(p); return; }
            if v_pc >= 0x80143CA4 && v_pc <= 0x80145974 { crate::recomp::c_73::dispatch(p); return; }
        } else {
            if v_pc >= 0x8014597C && v_pc <= 0x801475E4 { crate::recomp::c_74::dispatch(p); return; }
            if v_pc >= 0x8014760C && v_pc <= 0x80148BD4 { crate::recomp::c_75::dispatch(p); return; }
            if v_pc >= 0x80148BEC && v_pc <= 0x8014A7B8 { crate::recomp::c_76::dispatch(p); return; }
            if v_pc >= 0x8014A7CC && v_pc <= 0x8014C440 { crate::recomp::c_77::dispatch(p); return; }
            if v_pc >= 0x8014C464 && v_pc <= 0x8014E10C { crate::recomp::c_78::dispatch(p); return; }
            if v_pc >= 0x8014E130 && v_pc <= 0x8014FD5C { crate::recomp::c_79::dispatch(p); return; }
        }
    } else {
        if v_pc < 0x80159274 {
            if v_pc >= 0x8014FD60 && v_pc <= 0x80151854 { crate::recomp::c_80::dispatch(p); return; }
            if v_pc >= 0x80151864 && v_pc <= 0x801531D0 { crate::recomp::c_81::dispatch(p); return; }
            if v_pc >= 0x80153210 && v_pc <= 0x80155554 { crate::recomp::c_82::dispatch(p); return; }
            if v_pc >= 0x8015558C && v_pc <= 0x801572C0 { crate::recomp::c_83::dispatch(p); return; }
            if v_pc >= 0x801572C8 && v_pc <= 0x80159268 { crate::recomp::c_84::dispatch(p); return; }
        } else {
            if v_pc >= 0x80159274 && v_pc <= 0x8015B5B0 { crate::recomp::c_85::dispatch(p); return; }
            if v_pc >= 0x8015B5B4 && v_pc <= 0x8015D69C { crate::recomp::c_86::dispatch(p); return; }
            if v_pc >= 0x8015D6AC && v_pc <= 0x8015EC44 { crate::recomp::c_87::dispatch(p); return; }
            if v_pc >= 0x8015EC58 && v_pc <= 0x8016063C { crate::recomp::c_88::dispatch(p); return; }
            if v_pc >= 0x80160650 && v_pc <= 0x80162010 { crate::recomp::c_89::dispatch(p); return; }
            if v_pc >= 0x80162018 && v_pc <= 0x801625B0 { crate::recomp::c_90::dispatch(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn dispatch(p: &mut Psx) {
    let v_pc = (p.pc & 0x1FFF_FFFF) | 0x8000_0000;
    if v_pc == 0x8000_00A0 {
        p.bios_call(0xA0);
        return;
    }
    if v_pc == 0x8000_00B0 {
        p.bios_call(0xB0);
        return;
    }
    if v_pc == 0x8000_00C0 {
        p.bios_call(0xC0);
        return;
    }
    if v_pc == 0x8000_0080 {
        p.bios_exception_return();
        return;
    }
    p.pc = v_pc;
    if v_pc >= 0x800CDC54 && v_pc <= 0x800F043C { dispatch_q0(p, v_pc); return; }
    if v_pc >= 0x800F0448 && v_pc <= 0x80116F00 { dispatch_q1(p, v_pc); return; }
    if v_pc >= 0x80116F08 && v_pc <= 0x8013BD3C { dispatch_q2(p, v_pc); return; }
    if v_pc >= 0x8013BD68 && v_pc <= 0x801625B0 { dispatch_q3(p, v_pc); return; }
    p.on_uncompiled();
}
