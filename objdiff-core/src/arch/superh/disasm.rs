use alloc::{format, vec::Vec};

use crate::{diff::display::InstructionPart, obj::ResolvedInstructionRef};

static REG_NAMES: [&str; 16] = [
    "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11", "r12", "r13", "r14",
    "r15",
];

static FR_NAMES: [&str; 16] = [
    "fr0", "fr1", "fr2", "fr3", "fr4", "fr5", "fr6", "fr7", "fr8", "fr9", "fr10", "fr11", "fr12",
    "fr13", "fr14", "fr15",
];

/// Double-precision registers, by the top three bits of a four-bit register field.
static DR_NAMES: [&str; 8] = ["dr0", "dr2", "dr4", "dr6", "dr8", "dr10", "dr12", "dr14"];

/// Vector registers, by a two-bit register field.
static FV_NAMES: [&str; 4] = ["fv0", "fv4", "fv8", "fv12"];

static BANK_REG_NAMES: [&str; 8] =
    ["r0_bank", "r1_bank", "r2_bank", "r3_bank", "r4_bank", "r5_bank", "r6_bank", "r7_bank"];

enum Ops {
    // match_ni_f
    AddImmRn,
    MovImmRn,
    // match_i_f
    AndBImmAtR0Gbr,
    OrBImmAtR0Gbr,
    TstBImmAtR0Gbr,
    XorBImmAtR0Gbr,
    AndImmR0,
    CmpEqImmR0,
    OrImmR0,
    TstImmR0,
    XorImmR0,
    Trapa,

    // match_nd8_f
    MovWAtDispPcRn,
    MovLAtDispPcRn,

    // match_d12_f
    Bra,
    Bsr,

    // match_d_f
    MovBR0AtDispGbr,
    MovWR0AtDispGbr,
    MovLR0AtDispGbr,
    MovBAtDispGbrR0,
    MovWAtDispGbrR0,
    MovLAtDispGbrR0,
    Bf,
    Bfs,
    Bt,
    Bts,

    // match_nmd_f
    MovLRmAtDispRn,
    MovLRDispRmRn,

    // match_ff00
    MovBAtDispRnR0,
    MovWAtDispRnR0,
    MovBR0AtDispRn,
    MovWR0AtDispRn,

    // match_f00f
    AddRmRn,
    AddcRmRn,
    AddvRmRn,
    AndRmRn,
    CmpEqRmRn,
    CmpHsRmRn,
    CmpGeRmRn,
    CmpHiRmRn,
    CmpGtRmRn,
    CmpStrRmRn,
    Div1RmRn,
    Div0sRmRn,
    DmulsLRmRn,
    DmuluLRmRn,
    ExtsBRmRn,
    ExtsWRmRn,
    ExtuBRmRn,
    ExtuWRmRn,
    MovRmRn,
    MulLRmRn,
    MulsRmRn,
    MuluRmRn,
    NegRmRn,
    NegcRmRn,
    NotRmRn,
    OrRmRn,
    SubRmRn,
    SubcRmRn,
    SubvRmRn,
    SwapBRmRn,
    SwapWRmRn,
    TstRmRn,
    XorRmRn,
    XtrctRmRn,
    MovBRmAtRn,
    MovWRmAtRn,
    MovLRmAtRn,
    MovBAtRmRn,
    MovWAtRmRn,
    MovLAtRmRn,
    MacLAtRmIncAtRnInc,
    MacWAtRmIncAtRnInc,
    MovBAtRmIncRn,
    MovWAtRmIncRn,
    MovLAtRmIncRn,
    MovBRmAtDecRn,
    MovWRmAtDecRn,
    MovLRmAtDecRn,
    MovBRmAtR0Rn,
    MovWRmAtR0Rn,
    MovLRmAtR0Rn,
    MovBAtR0RmRn,
    MovWAtR0RmRn,
    MovLAtR0RmRn,

    // match_f0ff
    CmpPlRn,
    CmpPzRn,
    DtRn,
    MovtRn,
    RotlRn,
    RotrRn,
    RotclRn,
    RotcrRn,
    ShalRn,
    SharRn,
    ShllRn,
    ShlrRn,
    Shll2Rn,
    Shlr2Rn,
    Shll8Rn,
    Shlr8Rn,
    Shll16Rn,
    Shlr16Rn,
    StcSrRn,
    StcGbrRn,
    StcVbrRn,
    StsMachRn,
    StsMaclRn,
    StsPrRn,
    TasB,
    StcLSrAtDecrementRn,
    StcLGbrAtDecrementRn,
    StcLVbrAtDecrementRn,
    StsLMachAtDecrementRn,
    StsLMaclAtDecrementRn,
    StsLPrAtDecrementRn,
    LdcRnSr,
    LdcRnGbr,
    LdcRnVbr,
    LdsRnMach,
    LdsRnMacl,
    LdsRnPr,
    JmpAtRn,
    JsrAtRn,
    LdcLAtRnIncSr,
    LdcLAtRnIncGbr,
    LdcLAtRnIncVbr,
    LdsLAtRnIncMach,
    LdsLAtRnIncMacl,
    LdsLAtRnIncPr,
    BrafRn,
    BsrfRn,

    //sh2_disasm
    Clrt,
    Clrmac,
    Div0u,
    Nop,
    Rte,
    Rts,
    Sett,
    Sleep,

    // MOVA, an SH-1 instruction
    MovaAtDispPcR0,

    // SH-3 and SH-4 additions
    Ldtlb,
    Clrs,
    Sets,
    PrefAtRn,
    OcbiAtRn,
    OcbpAtRn,
    OcbwbAtRn,
    MovcaLR0AtRn,
    ShadRmRn,
    ShldRmRn,
    LdcRmSsr,
    LdcRmSpc,
    LdcRmSgr,
    LdcRmDbr,
    LdcRmRnBank,
    LdcLAtRmIncSsr,
    LdcLAtRmIncSpc,
    LdcLAtRmIncSgr,
    LdcLAtRmIncDbr,
    LdcLAtRmIncRnBank,
    StcSsrRn,
    StcSpcRn,
    StcSgrRn,
    StcDbrRn,
    StcRmBankRn,
    StcLSsrAtDecrementRn,
    StcLSpcAtDecrementRn,
    StcLSgrAtDecrementRn,
    StcLDbrAtDecrementRn,
    StcLRmBankAtDecrementRn,
    LdsRmFpscr,
    LdsRmFpul,
    LdsLAtRmIncFpscr,
    LdsLAtRmIncFpul,
    StsFpscrRn,
    StsFpulRn,
    StsLFpscrAtDecrementRn,
    StsLFpulAtDecrementRn,

    // SH-4 floating-point unit
    FaddFrmFrn,
    FsubFrmFrn,
    FmulFrmFrn,
    FdivFrmFrn,
    FcmpEqFrmFrn,
    FcmpGtFrmFrn,
    FmacFr0FrmFrn,
    FmovFrmFrn,
    FmovAtRmFrn,
    FmovAtRmIncFrn,
    FmovAtR0RmFrn,
    FmovFrmAtRn,
    FmovFrmAtDecrementRn,
    FmovFrmAtR0Rn,
    FstsFpulFrn,
    FldsFrmFpul,
    FloatFpulFrn,
    FtrcFrmFpul,
    FnegFrn,
    FabsFrn,
    FsqrtFrn,
    FsrraFrn,
    Fldi0Frn,
    Fldi1Frn,
    FcnvsdFpulDrn,
    FcnvdsDrmFpul,
    FiprFvmFvn,
    FscaFpulDrn,
    FtrvXmtrxFvn,
    Fschg,
    Frchg,
}

/// The displacement shown for mov.l @(disp,PC),Rn and mova @(disp,PC),R0, whose longword is at
/// (PC & !3) + 4 + disp * 4.
fn pc_relative_longword_offset(v_addr: u32, op: u16) -> u32 {
    let offset = (op as u32 & 0xff) * 4 + 4;
    if (offset + v_addr) & 3 == 2 { offset - 2 } else { offset }
}

/// An operand of an instruction decoded by `push_instruction`.
enum Operand {
    /// A register: `rn`, `frn`, `fpul`, ...
    Reg(&'static str),
    /// `@rn`
    AtReg(&'static str),
    /// `@rn+`
    AtRegInc(&'static str),
    /// `@-rn`
    AtDecReg(&'static str),
    /// `@(r0, rn)`
    AtR0Reg(&'static str),
}

/// Pushes an instruction whose operands are registers, every one an argument for diffing.
fn push_instruction(
    parts: &mut Vec<InstructionPart>,
    mnemonic: &'static str,
    op: Ops,
    operands: &[Operand],
) {
    parts.push(InstructionPart::opcode(mnemonic, op as u16));
    for (index, operand) in operands.iter().enumerate() {
        if index > 0 {
            parts.push(InstructionPart::separator());
        }
        match *operand {
            Operand::Reg(reg) => parts.push(InstructionPart::opaque(reg)),
            Operand::AtReg(reg) => {
                parts.push(InstructionPart::basic("@"));
                parts.push(InstructionPart::opaque(reg));
            }
            Operand::AtRegInc(reg) => {
                parts.push(InstructionPart::basic("@"));
                parts.push(InstructionPart::opaque(reg));
                parts.push(InstructionPart::basic("+"));
            }
            Operand::AtDecReg(reg) => {
                parts.push(InstructionPart::basic("@-"));
                parts.push(InstructionPart::opaque(reg));
            }
            Operand::AtR0Reg(reg) => {
                parts.push(InstructionPart::basic("@("));
                parts.push(InstructionPart::opaque("r0"));
                parts.push(InstructionPart::separator());
                parts.push(InstructionPart::opaque(reg));
                parts.push(InstructionPart::basic(")"));
            }
        }
    }
}
fn match_ni_f(
    _v_addr: u32,
    op: u16,
    _mode: bool,
    parts: &mut Vec<InstructionPart>,
    _resolved: &ResolvedInstructionRef,
    _branch_dest: &mut Option<u64>,
) {
    match op & 0xf000 {
        0x7000 => {
            // ADD #imm,Rn
            let reg = REG_NAMES[((op >> 8) & 0xf) as usize];
            parts.push(InstructionPart::opcode("add", Ops::AddImmRn as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg));
        }
        0xe000 => {
            // MOV #imm,Rn
            let reg = REG_NAMES[((op >> 8) & 0xf) as usize];
            parts.push(InstructionPart::opcode("mov", Ops::MovImmRn as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg));
        }
        _ => {
            parts.push(InstructionPart::basic(".word 0x"));
            parts.push(InstructionPart::basic(format!("{op:04X}")));
            parts.push(InstructionPart::basic(" /* unknown instruction */"));
        }
    }
}

fn match_i_f(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    match op & 0xff00 {
        0xcd00 => {
            // AND.B #imm,@(R0,GBR)
            parts.push(InstructionPart::opcode("and.b", Ops::AndBImmAtR0Gbr as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
        }
        0xcf00 => {
            // OR.B #imm,@(R0,GBR)
            parts.push(InstructionPart::opcode("or.b", Ops::OrBImmAtR0Gbr as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
        }
        0xcc00 => {
            // TST.B #imm,@(R0,GBR)
            parts.push(InstructionPart::opcode("tst.b", Ops::TstBImmAtR0Gbr as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
        }
        0xce00 => {
            // XOR.B #imm,@(R0,GBR)
            parts.push(InstructionPart::opcode("xor.b", Ops::XorBImmAtR0Gbr as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
        }
        0xc900 => {
            // AND #imm, R0
            parts.push(InstructionPart::opcode("and", Ops::AndImmR0 as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0x8800 => {
            parts.push(InstructionPart::opcode("cmp/eq", Ops::CmpEqImmR0 as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0xcb00 => {
            parts.push(InstructionPart::opcode("or", Ops::OrImmR0 as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0xc800 => {
            parts.push(InstructionPart::opcode("tst", Ops::TstImmR0 as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0xca00 => {
            parts.push(InstructionPart::opcode("xor", Ops::XorImmR0 as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0xc300 => {
            parts.push(InstructionPart::opcode("trapa", Ops::Trapa as u16));
            parts.push(InstructionPart::basic("#"));
            parts.push(InstructionPart::unsigned(op & 0xff));
        }
        _ => match_ni_f(v_addr, op, mode, parts, resolved, branch_dest),
    }
}

fn match_nd8_f(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    match op & 0xf000 {
        0x9000 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWAtDispPcRn as u16));
            parts.push(InstructionPart::basic("@("));
            if resolved.relocation.is_some() {
                parts.push(InstructionPart::reloc());
            } else {
                parts.push(InstructionPart::unsigned((op & 0xff) * 2 + 4));
            }
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("pc"));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(format!("r{}", (op >> 8) & 0xf)));
        }
        0xd000 => {
            let target_a = pc_relative_longword_offset(v_addr, op);
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLAtDispPcRn as u16));
            parts.push(InstructionPart::basic("@("));
            if resolved.relocation.is_some() {
                parts.push(InstructionPart::reloc());
            } else {
                parts.push(InstructionPart::unsigned(target_a));
            }
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("pc"));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(format!("r{}", (op >> 8) & 0xf)));
        }
        _ => match_i_f(v_addr, op, mode, parts, resolved, branch_dest),
    }
}

fn match_d12_f(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    match op & 0xf000 {
        0xa000 => {
            if (op & 0x800) == 0x800 {
                let addr = ((op as u32 & 0xfff) + 0xfffff000)
                    .wrapping_mul(2)
                    .wrapping_add(v_addr)
                    .wrapping_add(4);
                *branch_dest = Some(addr as u64);
                if resolved.relocation.is_some() {
                    // Use the label
                    parts.push(InstructionPart::opcode("bra", Ops::Bra as u16));
                    parts.push(InstructionPart::reloc());
                } else {
                    // use an address
                    parts.push(InstructionPart::opcode("bra", Ops::Bra as u16));
                    parts.push(InstructionPart::unsigned(addr));
                }
            } else {
                let addr = (op as u32 & 0xfff) * 2 + v_addr + 4;
                *branch_dest = Some(addr as u64);

                if resolved.relocation.is_some() {
                    // Use the label
                    parts.push(InstructionPart::opcode("bra", Ops::Bra as u16));
                    parts.push(InstructionPart::reloc());
                } else {
                    // use an address
                    parts.push(InstructionPart::opcode("bra", Ops::Bra as u16));
                    parts.push(InstructionPart::unsigned(addr));
                }
            }
        }
        0xb000 => {
            if (op & 0x800) == 0x800 {
                let addr =
                    ((op as u32 & 0xfff) + 0xfffff000).wrapping_mul(2).wrapping_add(v_addr) + 4;
                *branch_dest = Some(addr as u64);
                if resolved.relocation.is_some() {
                    // Use the label
                    parts.push(InstructionPart::opcode("bsr", Ops::Bsr as u16));
                    parts.push(InstructionPart::reloc());
                } else {
                    // use an address
                    parts.push(InstructionPart::opcode("bsr", Ops::Bsr as u16));
                    parts.push(InstructionPart::unsigned(addr));
                }
            } else {
                let addr = (op as u32 & 0xfff) * 2 + v_addr + 4;
                *branch_dest = Some(addr as u64);
                if resolved.relocation.is_some() {
                    // Use the label
                    parts.push(InstructionPart::opcode("bsr", Ops::Bsr as u16));
                    parts.push(InstructionPart::reloc());
                } else {
                    // use an address
                    parts.push(InstructionPart::opcode("bsr", Ops::Bsr as u16));
                    parts.push(InstructionPart::unsigned(addr));
                }
            }
        }
        _ => match_nd8_f(v_addr, op, mode, parts, resolved, branch_dest),
    }
}

fn match_d_f(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    match op & 0xff00 {
        0xc000 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBR0AtDispGbr as u16));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
        }
        0xc100 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWR0AtDispGbr as u16));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::unsigned((op & 0xff) * 2));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
        }
        0xc200 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLR0AtDispGbr as u16));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::unsigned((op & 0xff) * 4));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
        }
        0xc400 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBAtDispGbrR0 as u16));
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::unsigned(op & 0xff));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0xc500 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWAtDispGbrR0 as u16));
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::unsigned((op & 0xff) * 2));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0xc600 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLAtDispGbrR0 as u16));
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::unsigned((op & 0xff) * 4));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0x8b00 => {
            let addr: u32 = if (op & 0x80) == 0x80 {
                (((op as u32 & 0xff).wrapping_add(0xffffff00)).wrapping_mul(2))
                    .wrapping_add(v_addr)
                    .wrapping_add(4)
            } else {
                ((op as u32 & 0xff) * 2).wrapping_add(v_addr).wrapping_add(4)
            };
            *branch_dest = Some(addr as u64);
            parts.push(InstructionPart::opcode("bf", Ops::Bf as u16));
            if resolved.relocation.is_some() {
                parts.push(InstructionPart::reloc());
            } else {
                parts.push(InstructionPart::unsigned(addr));
            }
        }
        0x8f00 => {
            let addr = if (op & 0x80) == 0x80 {
                (((op as u32 & 0xff).wrapping_add(0xffffff00)).wrapping_mul(2))
                    .wrapping_add(v_addr)
                    .wrapping_add(4)
            } else {
                ((op as u32 & 0xff) * 2).wrapping_add(v_addr).wrapping_add(4)
            };
            *branch_dest = Some(addr as u64);
            parts.push(InstructionPart::opcode("bf.s", Ops::Bfs as u16));
            if resolved.relocation.is_some() {
                parts.push(InstructionPart::reloc());
            } else {
                parts.push(InstructionPart::unsigned(addr));
            }
        }
        0x8900 => {
            let addr = if (op & 0x80) == 0x80 {
                (((op as u32 & 0xff).wrapping_add(0xffffff00)).wrapping_mul(2))
                    .wrapping_add(v_addr)
                    .wrapping_add(4)
            } else {
                ((op as u32 & 0xff) * 2).wrapping_add(v_addr).wrapping_add(4)
            };
            *branch_dest = Some(addr as u64);
            parts.push(InstructionPart::opcode("bt", Ops::Bt as u16));
            if resolved.relocation.is_some() {
                parts.push(InstructionPart::reloc());
            } else {
                parts.push(InstructionPart::unsigned(addr));
            }
        }
        0x8d00 => {
            let addr = if (op & 0x80) == 0x80 {
                (((op as u32 & 0xff).wrapping_add(0xffffff00)).wrapping_mul(2))
                    .wrapping_add(v_addr)
                    .wrapping_add(4)
            } else {
                ((op as u32 & 0xff) * 2).wrapping_add(v_addr).wrapping_add(4)
            };
            *branch_dest = Some(addr as u64);
            parts.push(InstructionPart::opcode("bt.s", Ops::Bts as u16));
            if resolved.relocation.is_some() {
                parts.push(InstructionPart::reloc());
            } else {
                parts.push(InstructionPart::unsigned(addr));
            }
        }
        0xc700 => {
            // MOVA @(disp,PC),R0
            parts.push(InstructionPart::opcode("mova", Ops::MovaAtDispPcR0 as u16));
            parts.push(InstructionPart::basic("@("));
            if resolved.relocation.is_some() {
                parts.push(InstructionPart::reloc());
            } else {
                parts.push(InstructionPart::unsigned(pc_relative_longword_offset(v_addr, op)));
            }
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("pc"));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        _ => match_d12_f(v_addr, op, mode, parts, resolved, branch_dest),
    }
}

fn match_nmd_f(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    let reg_m = REG_NAMES[((op >> 4) & 0xf) as usize];
    let reg_n = REG_NAMES[((op >> 8) & 0xf) as usize];
    match op & 0xf000 {
        0x1000 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLRmAtDispRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::unsigned((op & 0xf) * 4));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
            parts.push(InstructionPart::basic(")"));
        }
        0x5000 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLRDispRmRn as u16));
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::unsigned((op & 0xf) * 4));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        _ => match_d_f(v_addr, op, mode, parts, resolved, branch_dest),
    }
}
fn match_ff00(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    match op & 0xff00 {
        0x8400 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBAtDispRnR0 as u16));
            parts.push(InstructionPart::basic("@("));
            if (op & 0x100) == 0x100 {
                parts.push(InstructionPart::unsigned((op & 0xf) * 2));
            } else {
                parts.push(InstructionPart::unsigned(op & 0xf));
            }
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(REG_NAMES[((op >> 4) & 0xf) as usize]));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0x8500 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWAtDispRnR0 as u16));
            parts.push(InstructionPart::basic("@("));
            if (op & 0x100) == 0x100 {
                parts.push(InstructionPart::unsigned((op & 0xf) * 2));
            } else {
                parts.push(InstructionPart::unsigned(op & 0xf));
            }
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(REG_NAMES[((op >> 4) & 0xf) as usize]));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("r0"));
        }
        0x8000 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBR0AtDispRn as u16));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            if (op & 0x100) == 0x100 {
                parts.push(InstructionPart::unsigned((op & 0xf) * 2));
            } else {
                parts.push(InstructionPart::unsigned(op & 0xf));
            }
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(REG_NAMES[((op >> 4) & 0xf) as usize]));
            parts.push(InstructionPart::basic(")"));
        }
        0x8100 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWR0AtDispRn as u16));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            if (op & 0x100) == 0x100 {
                parts.push(InstructionPart::unsigned((op & 0xf) * 2));
            } else {
                parts.push(InstructionPart::unsigned(op & 0xf));
            }
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(REG_NAMES[((op >> 4) & 0xf) as usize]));
            parts.push(InstructionPart::basic(")"));
        }
        _ => match_nmd_f(v_addr, op, mode, parts, resolved, branch_dest),
    }
}

fn match_f00f(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    use Operand::{AtDecReg, AtR0Reg, AtReg, AtRegInc, Reg};
    let reg_m = REG_NAMES[((op >> 4) & 0xf) as usize];
    let reg_n = REG_NAMES[((op >> 8) & 0xf) as usize];
    let fr_m = FR_NAMES[((op >> 4) & 0xf) as usize];
    let fr_n = FR_NAMES[((op >> 8) & 0xf) as usize];

    match op & 0xf00f {
        0x300c => {
            parts.push(InstructionPart::opcode("add", Ops::AddRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x300e => {
            parts.push(InstructionPart::opcode("addc", Ops::AddcRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x300f => {
            parts.push(InstructionPart::opcode("addv", Ops::AddvRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2009 => {
            parts.push(InstructionPart::opcode("and", Ops::AndRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x3000 => {
            parts.push(InstructionPart::opcode("cmp/eq", Ops::CmpEqRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x3002 => {
            parts.push(InstructionPart::opcode("cmp/hs", Ops::CmpHsRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x3003 => {
            parts.push(InstructionPart::opcode("cmp/ge", Ops::CmpGeRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x3006 => {
            parts.push(InstructionPart::opcode("cmp/hi", Ops::CmpHiRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x3007 => {
            parts.push(InstructionPart::opcode("cmp/gt", Ops::CmpGtRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x200c => {
            parts.push(InstructionPart::opcode("cmp/str", Ops::CmpStrRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x3004 => {
            parts.push(InstructionPart::opcode("div1", Ops::Div1RmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2007 => {
            parts.push(InstructionPart::opcode("div0s", Ops::Div0sRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x300d => {
            parts.push(InstructionPart::opcode("dmuls.l", Ops::DmulsLRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x3005 => {
            parts.push(InstructionPart::opcode("dmulu.l", Ops::DmuluLRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x600e => {
            parts.push(InstructionPart::opcode("exts.b", Ops::ExtsBRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x600f => {
            parts.push(InstructionPart::opcode("exts.w", Ops::ExtsWRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x600c => {
            parts.push(InstructionPart::opcode("extu.b", Ops::ExtuBRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x600d => {
            parts.push(InstructionPart::opcode("extu.w", Ops::ExtuWRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6003 => {
            parts.push(InstructionPart::opcode("mov", Ops::MovRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x0007 => {
            parts.push(InstructionPart::opcode("mul.l", Ops::MulLRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x200f => {
            parts.push(InstructionPart::opcode("muls", Ops::MulsRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x200e => {
            parts.push(InstructionPart::opcode("mulu", Ops::MuluRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x600b => {
            parts.push(InstructionPart::opcode("neg", Ops::NegRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x600a => {
            parts.push(InstructionPart::opcode("negc", Ops::NegcRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6007 => {
            parts.push(InstructionPart::opcode("not", Ops::NotRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x200b => {
            parts.push(InstructionPart::opcode("or", Ops::OrRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x3008 => {
            parts.push(InstructionPart::opcode("sub", Ops::SubRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x300a => {
            parts.push(InstructionPart::opcode("subc", Ops::SubcRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x300b => {
            parts.push(InstructionPart::opcode("subv", Ops::SubvRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6008 => {
            parts.push(InstructionPart::opcode("swap.b", Ops::SwapBRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6009 => {
            parts.push(InstructionPart::opcode("swap.w", Ops::SwapWRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2008 => {
            parts.push(InstructionPart::opcode("tst", Ops::TstRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x200a => {
            parts.push(InstructionPart::opcode("xor", Ops::XorRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x200d => {
            parts.push(InstructionPart::opcode("xtrct", Ops::XtrctRmRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2000 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBRmAtRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2001 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWRmAtRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2002 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLRmAtRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6000 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBAtRmRn as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6001 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWAtRmRn as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6002 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLAtRmRn as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x000f => {
            parts.push(InstructionPart::opcode("mac.l", Ops::MacLAtRmIncAtRnInc as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_n));
            parts.push(InstructionPart::basic("+"));
        }
        0x400f => {
            parts.push(InstructionPart::opcode("mac.w", Ops::MacWAtRmIncAtRnInc as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_n));
            parts.push(InstructionPart::basic("+"));
        }
        0x6004 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBAtRmIncRn as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6005 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWAtRmIncRn as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x6006 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLAtRmIncRn as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2004 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBRmAtDecRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2005 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWRmAtDecRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x2006 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLRmAtDecRn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x0004 => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBRmAtR0Rn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
            parts.push(InstructionPart::basic(")"));
        }
        0x0005 => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWRmAtR0Rn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
            parts.push(InstructionPart::basic(")"));
        }
        0x0006 => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLRmAtR0Rn as u16));
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
            parts.push(InstructionPart::basic(")"));
        }
        0x000c => {
            parts.push(InstructionPart::opcode("mov.b", Ops::MovBAtR0RmRn as u16));
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x000d => {
            parts.push(InstructionPart::opcode("mov.w", Ops::MovWAtR0RmRn as u16));
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x000e => {
            parts.push(InstructionPart::opcode("mov.l", Ops::MovLAtR0RmRn as u16));
            parts.push(InstructionPart::basic("@("));
            parts.push(InstructionPart::opaque("r0"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_m));
            parts.push(InstructionPart::basic(")"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg_n));
        }
        0x400c => push_instruction(parts, "shad", Ops::ShadRmRn, &[Reg(reg_m), Reg(reg_n)]),
        0x400d => push_instruction(parts, "shld", Ops::ShldRmRn, &[Reg(reg_m), Reg(reg_n)]),
        0xf000 => push_instruction(parts, "fadd", Ops::FaddFrmFrn, &[Reg(fr_m), Reg(fr_n)]),
        0xf001 => push_instruction(parts, "fsub", Ops::FsubFrmFrn, &[Reg(fr_m), Reg(fr_n)]),
        0xf002 => push_instruction(parts, "fmul", Ops::FmulFrmFrn, &[Reg(fr_m), Reg(fr_n)]),
        0xf003 => push_instruction(parts, "fdiv", Ops::FdivFrmFrn, &[Reg(fr_m), Reg(fr_n)]),
        0xf004 => push_instruction(parts, "fcmp/eq", Ops::FcmpEqFrmFrn, &[Reg(fr_m), Reg(fr_n)]),
        0xf005 => push_instruction(parts, "fcmp/gt", Ops::FcmpGtFrmFrn, &[Reg(fr_m), Reg(fr_n)]),
        // The fmov forms move a pair of registers when FPSCR.SZ is set: shown as when it is clear.
        0xf006 => push_instruction(parts, "fmov", Ops::FmovAtR0RmFrn, &[AtR0Reg(reg_m), Reg(fr_n)]),
        0xf007 => push_instruction(parts, "fmov", Ops::FmovFrmAtR0Rn, &[Reg(fr_m), AtR0Reg(reg_n)]),
        0xf008 => push_instruction(parts, "fmov", Ops::FmovAtRmFrn, &[AtReg(reg_m), Reg(fr_n)]),
        0xf009 => {
            push_instruction(parts, "fmov", Ops::FmovAtRmIncFrn, &[AtRegInc(reg_m), Reg(fr_n)])
        }
        0xf00a => push_instruction(parts, "fmov", Ops::FmovFrmAtRn, &[Reg(fr_m), AtReg(reg_n)]),
        0xf00b => push_instruction(parts, "fmov", Ops::FmovFrmAtDecrementRn, &[
            Reg(fr_m),
            AtDecReg(reg_n),
        ]),
        0xf00c => push_instruction(parts, "fmov", Ops::FmovFrmFrn, &[Reg(fr_m), Reg(fr_n)]),
        0xf00e => {
            push_instruction(parts, "fmac", Ops::FmacFr0FrmFrn, &[Reg("fr0"), Reg(fr_m), Reg(fr_n)])
        }
        _ => match_ff00(v_addr, op, mode, parts, resolved, branch_dest),
    }
}

fn match_f0ff(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    use Operand::{AtDecReg, AtReg, AtRegInc, Reg};
    let reg = REG_NAMES[((op >> 8) & 0xf) as usize];
    let fr = FR_NAMES[((op >> 8) & 0xf) as usize];
    match op & 0xf0ff {
        0x4015 => {
            // CMP/PL Rn
            parts.push(InstructionPart::opcode("cmp/pl", Ops::CmpPlRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4011 => {
            // CMP/PZ Rn
            parts.push(InstructionPart::opcode("cmp/pz", Ops::CmpPzRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4010 => {
            // DT Rn
            parts.push(InstructionPart::opcode("dt", Ops::DtRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x0029 => {
            // MOVT Rn
            parts.push(InstructionPart::opcode("movt", Ops::MovtRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4004 => {
            // ROTL Rn
            parts.push(InstructionPart::opcode("rotl", Ops::RotlRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4005 => {
            // ROTR Rn
            parts.push(InstructionPart::opcode("rotr", Ops::RotrRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4024 => {
            // ROTCL Rn
            parts.push(InstructionPart::opcode("rotcl", Ops::RotclRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4025 => {
            // ROTCR Rn
            parts.push(InstructionPart::opcode("rotcr", Ops::RotcrRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4020 => {
            // SHAL Rn
            parts.push(InstructionPart::opcode("shal", Ops::ShalRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4021 => {
            // SHAR Rn
            parts.push(InstructionPart::opcode("shar", Ops::SharRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4000 => {
            // SHLL Rn
            parts.push(InstructionPart::opcode("shll", Ops::ShllRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4001 => {
            // SHLR Rn
            parts.push(InstructionPart::opcode("shlr", Ops::ShlrRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4008 => {
            // SHLL2 Rn
            parts.push(InstructionPart::opcode("shll2", Ops::Shll2Rn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4009 => {
            // SHLR2 Rn
            parts.push(InstructionPart::opcode("shlr2", Ops::Shlr2Rn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4018 => {
            // SHLL8 Rn
            parts.push(InstructionPart::opcode("shll8", Ops::Shll8Rn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4019 => {
            // SHLR8 Rn
            parts.push(InstructionPart::opcode("shlr8", Ops::Shlr8Rn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4028 => {
            // SHLL16 Rn
            parts.push(InstructionPart::opcode("shll16", Ops::Shll16Rn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4029 => {
            // SHLR16 Rn
            parts.push(InstructionPart::opcode("shlr16", Ops::Shlr16Rn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x0002 => {
            // STC SR,Rn
            parts.push(InstructionPart::opcode("stc", Ops::StcSrRn as u16));
            parts.push(InstructionPart::opaque("sr"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg));
        }
        0x0012 => {
            // STC GBR,Rn
            parts.push(InstructionPart::opcode("stc", Ops::StcGbrRn as u16));
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg));
        }
        0x0022 => {
            // STC VBR,Rn
            parts.push(InstructionPart::opcode("stc", Ops::StcVbrRn as u16));
            parts.push(InstructionPart::opaque("vbr"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg));
        }
        0x000a => {
            // STS MACH,Rn
            parts.push(InstructionPart::opcode("sts", Ops::StsMachRn as u16));
            parts.push(InstructionPart::opaque("mach"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg));
        }
        0x001a => {
            // STS MACL,Rn
            parts.push(InstructionPart::opcode("sts", Ops::StsMaclRn as u16));
            parts.push(InstructionPart::opaque("macl"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg));
        }
        0x002a => {
            // STS PR,Rn
            parts.push(InstructionPart::opcode("sts", Ops::StsPrRn as u16));
            parts.push(InstructionPart::opaque("pr"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque(reg));
        }
        0x401b => {
            // TAS.B @Rn
            parts.push(InstructionPart::opcode("tas.b", Ops::TasB as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4003 => {
            parts.push(InstructionPart::opcode("stc.l", Ops::StcLSrAtDecrementRn as u16));
            parts.push(InstructionPart::opaque("sr"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4013 => {
            parts.push(InstructionPart::opcode("stc.l", Ops::StcLGbrAtDecrementRn as u16));
            parts.push(InstructionPart::opaque("gbr"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4023 => {
            parts.push(InstructionPart::opcode("stc.l", Ops::StcLVbrAtDecrementRn as u16));
            parts.push(InstructionPart::opaque("vbr"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4002 => {
            parts.push(InstructionPart::opcode("sts.l", Ops::StsLMachAtDecrementRn as u16));
            parts.push(InstructionPart::opaque("mach"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4012 => {
            parts.push(InstructionPart::opcode("sts.l", Ops::StsLMaclAtDecrementRn as u16));
            parts.push(InstructionPart::opaque("macl"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4022 => {
            parts.push(InstructionPart::opcode("sts.l", Ops::StsLPrAtDecrementRn as u16));
            parts.push(InstructionPart::opaque("pr"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::basic("@-"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x400e => {
            parts.push(InstructionPart::opcode("ldc", Ops::LdcRnSr as u16));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("sr"));
        }
        0x401e => {
            parts.push(InstructionPart::opcode("ldc", Ops::LdcRnGbr as u16));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
        }
        0x402e => {
            parts.push(InstructionPart::opcode("ldc", Ops::LdcRnVbr as u16));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("vbr"));
        }
        0x400a => {
            parts.push(InstructionPart::opcode("lds", Ops::LdsRnMach as u16));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("mach"));
        }
        0x401a => {
            parts.push(InstructionPart::opcode("lds", Ops::LdsRnMacl as u16));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("macl"));
        }
        0x402a => {
            parts.push(InstructionPart::opcode("lds", Ops::LdsRnPr as u16));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("pr"));
        }
        0x402b => {
            parts.push(InstructionPart::opcode("jmp", Ops::JmpAtRn as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x400b => {
            parts.push(InstructionPart::opcode("jsr", Ops::JsrAtRn as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
        }
        0x4007 => {
            parts.push(InstructionPart::opcode("ldc.l", Ops::LdcLAtRnIncSr as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("sr"));
        }
        0x4017 => {
            parts.push(InstructionPart::opcode("ldc.l", Ops::LdcLAtRnIncGbr as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("gbr"));
        }
        0x4027 => {
            parts.push(InstructionPart::opcode("ldc.l", Ops::LdcLAtRnIncVbr as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("vbr"));
        }
        0x4006 => {
            parts.push(InstructionPart::opcode("lds.l", Ops::LdsLAtRnIncMach as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("mach"));
        }
        0x4016 => {
            parts.push(InstructionPart::opcode("lds.l", Ops::LdsLAtRnIncMacl as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("macl"));
        }
        0x4026 => {
            parts.push(InstructionPart::opcode("lds.l", Ops::LdsLAtRnIncPr as u16));
            parts.push(InstructionPart::basic("@"));
            parts.push(InstructionPart::opaque(reg));
            parts.push(InstructionPart::basic("+"));
            parts.push(InstructionPart::separator());
            parts.push(InstructionPart::opaque("pr"));
        }
        0x0023 => {
            parts.push(InstructionPart::opcode("braf", Ops::BrafRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        0x0003 => {
            parts.push(InstructionPart::opcode("bsrf", Ops::BsrfRn as u16));
            parts.push(InstructionPart::opaque(reg));
        }
        // SH-4 cache instructions
        0x0083 => push_instruction(parts, "pref", Ops::PrefAtRn, &[AtReg(reg)]),
        0x0093 => push_instruction(parts, "ocbi", Ops::OcbiAtRn, &[AtReg(reg)]),
        0x00a3 => push_instruction(parts, "ocbp", Ops::OcbpAtRn, &[AtReg(reg)]),
        0x00b3 => push_instruction(parts, "ocbwb", Ops::OcbwbAtRn, &[AtReg(reg)]),
        0x00c3 => push_instruction(parts, "movca.l", Ops::MovcaLR0AtRn, &[Reg("r0"), AtReg(reg)]),
        // SH-3 and SH-4 control registers
        0x0032 => push_instruction(parts, "stc", Ops::StcSsrRn, &[Reg("ssr"), Reg(reg)]),
        0x0042 => push_instruction(parts, "stc", Ops::StcSpcRn, &[Reg("spc"), Reg(reg)]),
        0x003a => push_instruction(parts, "stc", Ops::StcSgrRn, &[Reg("sgr"), Reg(reg)]),
        0x00fa => push_instruction(parts, "stc", Ops::StcDbrRn, &[Reg("dbr"), Reg(reg)]),
        0x4033 => push_instruction(parts, "stc.l", Ops::StcLSsrAtDecrementRn, &[
            Reg("ssr"),
            AtDecReg(reg),
        ]),
        0x4043 => push_instruction(parts, "stc.l", Ops::StcLSpcAtDecrementRn, &[
            Reg("spc"),
            AtDecReg(reg),
        ]),
        0x4032 => push_instruction(parts, "stc.l", Ops::StcLSgrAtDecrementRn, &[
            Reg("sgr"),
            AtDecReg(reg),
        ]),
        0x40f2 => push_instruction(parts, "stc.l", Ops::StcLDbrAtDecrementRn, &[
            Reg("dbr"),
            AtDecReg(reg),
        ]),
        0x403e => push_instruction(parts, "ldc", Ops::LdcRmSsr, &[Reg(reg), Reg("ssr")]),
        0x404e => push_instruction(parts, "ldc", Ops::LdcRmSpc, &[Reg(reg), Reg("spc")]),
        0x403a => push_instruction(parts, "ldc", Ops::LdcRmSgr, &[Reg(reg), Reg("sgr")]),
        0x40fa => push_instruction(parts, "ldc", Ops::LdcRmDbr, &[Reg(reg), Reg("dbr")]),
        0x4037 => {
            push_instruction(parts, "ldc.l", Ops::LdcLAtRmIncSsr, &[AtRegInc(reg), Reg("ssr")])
        }
        0x4047 => {
            push_instruction(parts, "ldc.l", Ops::LdcLAtRmIncSpc, &[AtRegInc(reg), Reg("spc")])
        }
        0x4036 => {
            push_instruction(parts, "ldc.l", Ops::LdcLAtRmIncSgr, &[AtRegInc(reg), Reg("sgr")])
        }
        0x40f6 => {
            push_instruction(parts, "ldc.l", Ops::LdcLAtRmIncDbr, &[AtRegInc(reg), Reg("dbr")])
        }
        // SH-4 floating-point system registers
        0x406a => push_instruction(parts, "lds", Ops::LdsRmFpscr, &[Reg(reg), Reg("fpscr")]),
        0x405a => push_instruction(parts, "lds", Ops::LdsRmFpul, &[Reg(reg), Reg("fpul")]),
        0x4066 => {
            push_instruction(parts, "lds.l", Ops::LdsLAtRmIncFpscr, &[AtRegInc(reg), Reg("fpscr")])
        }
        0x4056 => {
            push_instruction(parts, "lds.l", Ops::LdsLAtRmIncFpul, &[AtRegInc(reg), Reg("fpul")])
        }
        0x006a => push_instruction(parts, "sts", Ops::StsFpscrRn, &[Reg("fpscr"), Reg(reg)]),
        0x005a => push_instruction(parts, "sts", Ops::StsFpulRn, &[Reg("fpul"), Reg(reg)]),
        0x4062 => push_instruction(parts, "sts.l", Ops::StsLFpscrAtDecrementRn, &[
            Reg("fpscr"),
            AtDecReg(reg),
        ]),
        0x4052 => push_instruction(parts, "sts.l", Ops::StsLFpulAtDecrementRn, &[
            Reg("fpul"),
            AtDecReg(reg),
        ]),
        // SH-4 floating-point instructions with one register
        0xf00d => push_instruction(parts, "fsts", Ops::FstsFpulFrn, &[Reg("fpul"), Reg(fr)]),
        0xf01d => push_instruction(parts, "flds", Ops::FldsFrmFpul, &[Reg(fr), Reg("fpul")]),
        0xf02d => push_instruction(parts, "float", Ops::FloatFpulFrn, &[Reg("fpul"), Reg(fr)]),
        0xf03d => push_instruction(parts, "ftrc", Ops::FtrcFrmFpul, &[Reg(fr), Reg("fpul")]),
        0xf04d => push_instruction(parts, "fneg", Ops::FnegFrn, &[Reg(fr)]),
        0xf05d => push_instruction(parts, "fabs", Ops::FabsFrn, &[Reg(fr)]),
        0xf06d => push_instruction(parts, "fsqrt", Ops::FsqrtFrn, &[Reg(fr)]),
        0xf07d => push_instruction(parts, "fsrra", Ops::FsrraFrn, &[Reg(fr)]),
        0xf08d => push_instruction(parts, "fldi0", Ops::Fldi0Frn, &[Reg(fr)]),
        0xf09d => push_instruction(parts, "fldi1", Ops::Fldi1Frn, &[Reg(fr)]),
        0xf0ed => {
            // FIPR FVm,FVn: 1111nnmm11101101
            let fv_m = FV_NAMES[((op >> 8) & 0x3) as usize];
            let fv_n = FV_NAMES[((op >> 10) & 0x3) as usize];
            push_instruction(parts, "fipr", Ops::FiprFvmFvn, &[Reg(fv_m), Reg(fv_n)])
        }
        _ => {
            match_f00f(v_addr, op, mode, parts, resolved, branch_dest);
        }
    }
}

/// SH-3 and SH-4 instructions with a banked register, 0nnn in bits 4-7.
fn match_f08f(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    use Operand::{AtDecReg, AtRegInc, Reg};
    let reg = REG_NAMES[((op >> 8) & 0xf) as usize];
    let bank = BANK_REG_NAMES[((op >> 4) & 0x7) as usize];
    match op & 0xf08f {
        0x0082 => push_instruction(parts, "stc", Ops::StcRmBankRn, &[Reg(bank), Reg(reg)]),
        0x4083 => push_instruction(parts, "stc.l", Ops::StcLRmBankAtDecrementRn, &[
            Reg(bank),
            AtDecReg(reg),
        ]),
        0x408e => push_instruction(parts, "ldc", Ops::LdcRmRnBank, &[Reg(reg), Reg(bank)]),
        0x4087 => {
            push_instruction(parts, "ldc.l", Ops::LdcLAtRmIncRnBank, &[AtRegInc(reg), Reg(bank)])
        }
        _ => match_f1ff(v_addr, op, mode, parts, resolved, branch_dest),
    }
}

/// SH-4 floating-point instructions with a double-precision or vector register field.
fn match_f1ff(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    use Operand::Reg;
    // nnn0 in bits 8-11
    let dr = DR_NAMES[((op >> 9) & 0x7) as usize];
    match op & 0xf1ff {
        0xf0ad => push_instruction(parts, "fcnvsd", Ops::FcnvsdFpulDrn, &[Reg("fpul"), Reg(dr)]),
        0xf0bd => push_instruction(parts, "fcnvds", Ops::FcnvdsDrmFpul, &[Reg(dr), Reg("fpul")]),
        0xf0fd => push_instruction(parts, "fsca", Ops::FscaFpulDrn, &[Reg("fpul"), Reg(dr)]),
        _ if op & 0xf3ff == 0xf1fd => {
            // FTRV XMTRX,FVn: 1111nn0111111101
            let fv = FV_NAMES[((op >> 10) & 0x3) as usize];
            push_instruction(parts, "ftrv", Ops::FtrvXmtrxFvn, &[Reg("xmtrx"), Reg(fv)])
        }
        _ => match_f0ff(v_addr, op, mode, parts, resolved, branch_dest),
    }
}

pub fn sh2_disasm(
    v_addr: u32,
    op: u16,
    mode: bool,
    parts: &mut Vec<InstructionPart>,
    resolved: &ResolvedInstructionRef,
    branch_dest: &mut Option<u64>,
) {
    match op {
        0x0008 => parts.push(InstructionPart::opcode("clrt", Ops::Clrt as u16)),
        0x0028 => parts.push(InstructionPart::opcode("clrmac", Ops::Clrmac as u16)),
        0x0019 => parts.push(InstructionPart::opcode("div0u", Ops::Div0u as u16)),
        0x0009 => parts.push(InstructionPart::opcode("nop", Ops::Nop as u16)),
        0x002b => parts.push(InstructionPart::opcode("rte", Ops::Rte as u16)),
        0x000b => parts.push(InstructionPart::opcode("rts", Ops::Rts as u16)),
        0x0018 => parts.push(InstructionPart::opcode("sett", Ops::Sett as u16)),
        0x001b => parts.push(InstructionPart::opcode("sleep", Ops::Sleep as u16)),
        0x0038 => parts.push(InstructionPart::opcode("ldtlb", Ops::Ldtlb as u16)),
        0x0048 => parts.push(InstructionPart::opcode("clrs", Ops::Clrs as u16)),
        0x0058 => parts.push(InstructionPart::opcode("sets", Ops::Sets as u16)),
        0xf3fd => parts.push(InstructionPart::opcode("fschg", Ops::Fschg as u16)),
        0xfbfd => parts.push(InstructionPart::opcode("frchg", Ops::Frchg as u16)),
        _ => {
            match_f08f(v_addr, op, mode, parts, resolved, branch_dest);
        }
    }
}
