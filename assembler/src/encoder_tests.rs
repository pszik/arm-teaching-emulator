#![cfg(test)]
// This file is part of arm-teaching-emulator.
//
// arm-teaching-emulator is free software: you can redistribute it and/or modify it under the terms
// of the GNU General Public License as published by the Free Software Foundation,
// either version 3 of the License, or (at your option) any later version.
//
// arm-teaching-emulator is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY;
// without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR
// PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with arm-teaching-emulator.
// If not, see <https://www.gnu.org/licenses/>.

//! Whole-instruction encoder tests.
//!
//! Each row is an [`Instr`] value and the 32-bit word it must encode to. The expected words were
//! produced by assembling the instruction shown in the trailing comment with GNU `as`
//! (`arm-none-eabi-as -march=armv4t`, UAL syntax), not computed by hand, so the table is an
//! independent check on the encoder.
//!
//! Tests that document known encoder gaps are `#[ignore]`d with the reason; run them with
//! `cargo test -p assembler -- --ignored` to see the current state.

use super::*;
use rstest::*;

// ---------------------------------------------------------------------------------------------
// Short names so each table row stays on one line.
// ---------------------------------------------------------------------------------------------

use common::Reg::*;

const SP: Reg = Reg::sp;
const LR: Reg = Reg::lr;
const PC: Reg = Reg::pc;

const ADD: DataAluOp = DataAluOp::add;
const SUB: DataAluOp = DataAluOp::sub;
const RSB: DataAluOp = DataAluOp::rsb;
const AND: DataAluOp = DataAluOp::and;
const ORR: DataAluOp = DataAluOp::orr;
const EOR: DataAluOp = DataAluOp::eor;
const BIC: DataAluOp = DataAluOp::bic;
const MOV: DataMovOp = DataMovOp::mov;
const MVN: DataMovOp = DataMovOp::mvn;
const CMP: DataCmpOp = DataCmpOp::cmp;
const CMN: DataCmpOp = DataCmpOp::cmn;
const TST: DataCmpOp = DataCmpOp::tst;
const TEQ: DataCmpOp = DataCmpOp::teq;
const LDR: MemOp = MemOp::ldr;
const STR: MemOp = MemOp::str;
const LDRB: MemOp = MemOp::ldrb;
const STRB: MemOp = MemOp::strb;
const LDM: BlockOp = BlockOp::ldm;
const STM: BlockOp = BlockOp::stm;
const FD: BlockMode = BlockMode::fd;
const ED: BlockMode = BlockMode::ed;
const FA: BlockMode = BlockMode::fa;
const EA: BlockMode = BlockMode::ea;
const EQ: CondCode = CondCode::eq;
const NE: CondCode = CondCode::ne;
const CS: CondCode = CondCode::cs;
const CC: CondCode = CondCode::cc;
const MI: CondCode = CondCode::mi;
const PL: CondCode = CondCode::pl;
const VS: CondCode = CondCode::vs;
const VC: CondCode = CondCode::vc;
const HI: CondCode = CondCode::hi;
const LS: CondCode = CondCode::ls;
const GE: CondCode = CondCode::ge;
const LT: CondCode = CondCode::lt;
const GT: CondCode = CondCode::gt;
const LE: CondCode = CondCode::le;
const AL: CondCode = CondCode::al;
const HS: CondCode = CondCode::hs;
const LO: CondCode = CondCode::lo;

fn al(op: Op) -> Instr {
    Instr { cc: AL, op }
}
/// Replaces the condition on an instruction built with one of the helpers below.
fn cond(c: CondCode, instr: Instr) -> Instr {
    Instr { cc: c, ..instr }
}

// Operands.
fn reg(r: Reg) -> Operand {
    Operand::Reg(r)
}
fn imm(n: u32) -> Operand {
    Operand::Imm(n, false)
}
fn lsl(r: Reg, n: u8) -> Operand {
    Operand::RegShift(r, Shift::lsl(ShiftSize::Imm(n)))
}
fn lsr(r: Reg, n: u8) -> Operand {
    Operand::RegShift(r, Shift::lsr(ShiftSize::Imm(n)))
}
fn asr(r: Reg, n: u8) -> Operand {
    Operand::RegShift(r, Shift::asr(ShiftSize::Imm(n)))
}
fn ror(r: Reg, n: u8) -> Operand {
    Operand::RegShift(r, Shift::ror(ShiftSize::Imm(n)))
}
fn rrx(r: Reg) -> Operand {
    Operand::RegShift(r, Shift::rrx)
}
fn lsl_reg(r: Reg, rs: Reg) -> Operand {
    Operand::RegShift(r, Shift::lsl(ShiftSize::Reg(rs)))
}
fn lsr_reg(r: Reg, rs: Reg) -> Operand {
    Operand::RegShift(r, Shift::lsr(ShiftSize::Reg(rs)))
}
fn asr_reg(r: Reg, rs: Reg) -> Operand {
    Operand::RegShift(r, Shift::asr(ShiftSize::Reg(rs)))
}
fn ror_reg(r: Reg, rs: Reg) -> Operand {
    Operand::RegShift(r, Shift::ror(ShiftSize::Reg(rs)))
}

// Instructions (all unconditional; wrap with `cond` to change that).
fn alu(op: DataAluOp, s: bool, rd: Reg, rn: Reg, op2: Operand) -> Instr {
    al(Op::DataAlu { op, s, rd, rn, op2 })
}
fn mov(op: DataMovOp, s: bool, rd: Reg, op2: Operand) -> Instr {
    al(Op::DataMov { op, s, rd, op2 })
}
fn cmp(op: DataCmpOp, rn: Reg, op2: Operand) -> Instr {
    al(Op::DataCmp { op, rn, op2 })
}
fn mul(s: bool, rd: Reg, rm: Reg, rs: Reg) -> Instr {
    al(Op::Mul { s, rd, rm, rs })
}
fn mla(s: bool, rd: Reg, rm: Reg, rs: Reg, rn: Reg) -> Instr {
    al(Op::Mla { s, rd, rm, rs, rn })
}
fn mem(op: MemOp, rd: Reg, addr: Address) -> Instr {
    al(Op::Mem { op, rd, addr })
}
/// `[rn, #+/-n]`
fn off(rn: Reg, n: u32, add: bool) -> Address {
    off_op(rn, imm(n), add)
}
/// `[rn, #+/-n]!`
fn pre(rn: Reg, n: u32, add: bool) -> Address {
    pre_op(rn, imm(n), add)
}
/// `[rn], #+/-n`
fn post(rn: Reg, n: u32, add: bool) -> Address {
    post_op(rn, imm(n), add)
}
fn off_op(rn: Reg, offset: Operand, add: bool) -> Address {
    Address::Imm { rn, offset, add }
}
fn pre_op(rn: Reg, offset: Operand, add: bool) -> Address {
    Address::PreIndex { rn, offset, add }
}
fn post_op(rn: Reg, offset: Operand, add: bool) -> Address {
    Address::PostIndex { rn, offset, add }
}
fn block(op: BlockOp, mode: BlockMode, rn: Reg, list: &[Reg], write_back: bool) -> Instr {
    al(Op::Block {
        op,
        mode,
        rn,
        reg_list: list.to_vec(),
        write_back,
    })
}
/// `offset` is in bytes, relative to the instruction's address + 8.
fn branch(link: bool, offset: i32) -> Instr {
    al(Op::Branch {
        link,
        target: BranchTarget::Offset(offset),
    })
}
fn swi(value: u32) -> Instr {
    al(Op::Swi { value })
}

fn assert_encodes(instr: Instr, expected: u32) {
    let got = instr
        .encode()
        .unwrap_or_else(|e| panic!("{instr:?} failed to encode: {e}"));
    assert_eq!(
        format!("{expected:#010x}"),
        format!("{got:#010x}"),
        "wrong encoding for {instr:?}"
    );
}

fn assert_rejected(instr: Instr) {
    assert!(
        instr.encode().is_err(),
        "{instr:?} should not encode but gave {:#010x}",
        instr.encode().unwrap()
    );
}

// ---------------------------------------------------------------------------------------------
// Data processing: ALU ops, MOV/MVN, compare ops, register and unrotated immediate operands
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::add_reg(alu(ADD, false, r0, r1, reg(r2)), 0xE0810002)] // add r0, r1, r2
#[case::adds_imm(alu(ADD, true, r3, r4, imm(5)), 0xE2943005)] // adds r3, r4, #5
#[case::sub_reg(alu(SUB, false, r0, r1, reg(r2)), 0xE0410002)] // sub r0, r1, r2
#[case::subs_imm(alu(SUB, true, r3, r4, imm(5)), 0xE2543005)] // subs r3, r4, #5
#[case::rsb_reg(alu(RSB, false, r0, r1, reg(r2)), 0xE0610002)] // rsb r0, r1, r2
#[case::rsbs_imm(alu(RSB, true, r3, r4, imm(5)), 0xE2743005)] // rsbs r3, r4, #5
#[case::and_reg(alu(AND, false, r0, r1, reg(r2)), 0xE0010002)] // and r0, r1, r2
#[case::ands_imm(alu(AND, true, r3, r4, imm(5)), 0xE2143005)] // ands r3, r4, #5
#[case::orr_reg(alu(ORR, false, r0, r1, reg(r2)), 0xE1810002)] // orr r0, r1, r2
#[case::orrs_imm(alu(ORR, true, r3, r4, imm(5)), 0xE3943005)] // orrs r3, r4, #5
#[case::eor_reg(alu(EOR, false, r0, r1, reg(r2)), 0xE0210002)] // eor r0, r1, r2
#[case::eors_imm(alu(EOR, true, r3, r4, imm(5)), 0xE2343005)] // eors r3, r4, #5
#[case::bic_reg(alu(BIC, false, r0, r1, reg(r2)), 0xE1C10002)] // bic r0, r1, r2
#[case::bics_imm(alu(BIC, true, r3, r4, imm(5)), 0xE3D43005)] // bics r3, r4, #5
#[case::add_high_regs(alu(ADD, false, r12, SP, reg(LR)), 0xE08DC00E)] // add r12, sp, lr
#[case::sub_imm_max_unrotated(alu(SUB, false, r0, r1, imm(255)), 0xE24100FF)] // sub r0, r1, #255
#[case::mov_reg(mov(MOV, false, r0, reg(r1)), 0xE1A00001)] // mov r0, r1
#[case::movs_reg(mov(MOV, true, r0, reg(r1)), 0xE1B00001)] // movs r0, r1
#[case::mov_imm_zero(mov(MOV, false, r0, imm(0)), 0xE3A00000)] // mov r0, #0
#[case::mov_imm_255(mov(MOV, false, r0, imm(255)), 0xE3A000FF)] // mov r0, #255
#[case::mvn_imm(mov(MVN, false, r0, imm(0)), 0xE3E00000)] // mvn r0, #0
#[case::mvns_reg(mov(MVN, true, r2, reg(r3)), 0xE1F02003)] // mvns r2, r3
#[case::nop_idiom(mov(MOV, false, r0, reg(r0)), 0xE1A00000)] // mov r0, r0
#[case::return_from_subroutine(mov(MOV, false, PC, reg(LR)), 0xE1A0F00E)] // mov pc, lr
#[case::return_from_exception(mov(MOV, true, PC, reg(LR)), 0xE1B0F00E)] // movs pc, lr
#[case::cmp_reg(cmp(CMP, r0, reg(r1)), 0xE1500001)] // cmp r0, r1
#[case::cmp_imm(cmp(CMP, r0, imm(0)), 0xE3500000)] // cmp r0, #0
#[case::cmn_imm(cmp(CMN, r1, imm(1)), 0xE3710001)] // cmn r1, #1
#[case::tst_reg(cmp(TST, r2, reg(r3)), 0xE1120003)] // tst r2, r3
#[case::teq_imm(cmp(TEQ, r4, imm(255)), 0xE33400FF)] // teq r4, #255
#[case::cmp_sp(cmp(CMP, SP, imm(0)), 0xE35D0000)] // cmp sp, #0
fn data_processing(#[case] instr: Instr, #[case] expected: u32) {
    assert_encodes(instr, expected);
}

// ---------------------------------------------------------------------------------------------
// Shifted-register second operands: every shift type, boundary amounts, register-specified shifts
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::mov_lsl_0(mov(MOV, false, r0, lsl(r1, 0)), 0xE1A00001)] // mov r0, r1, lsl #0
#[case::mov_lsl_1(mov(MOV, false, r0, lsl(r1, 1)), 0xE1A00081)] // mov r0, r1, lsl #1
#[case::mov_lsl_31(mov(MOV, false, r0, lsl(r1, 31)), 0xE1A00F81)] // mov r0, r1, lsl #31
#[case::mov_lsr_1(mov(MOV, false, r0, lsr(r1, 1)), 0xE1A000A1)] // mov r0, r1, lsr #1
#[case::mov_lsr_31(mov(MOV, false, r0, lsr(r1, 31)), 0xE1A00FA1)] // mov r0, r1, lsr #31
#[case::mov_lsr_32(mov(MOV, false, r0, lsr(r1, 32)), 0xE1A00021)] // mov r0, r1, lsr #32
#[case::mov_asr_1(mov(MOV, false, r0, asr(r1, 1)), 0xE1A000C1)] // mov r0, r1, asr #1
#[case::mov_asr_31(mov(MOV, false, r0, asr(r1, 31)), 0xE1A00FC1)] // mov r0, r1, asr #31
#[case::mov_asr_32(mov(MOV, false, r0, asr(r1, 32)), 0xE1A00041)] // mov r0, r1, asr #32
#[case::mov_ror_1(mov(MOV, false, r0, ror(r1, 1)), 0xE1A000E1)] // mov r0, r1, ror #1
#[case::mov_ror_31(mov(MOV, false, r0, ror(r1, 31)), 0xE1A00FE1)] // mov r0, r1, ror #31
#[case::mov_rrx(mov(MOV, false, r0, rrx(r1)), 0xE1A00061)] // mov r0, r1, rrx
#[case::mov_lsl_by_reg(mov(MOV, false, r0, lsl_reg(r1, r2)), 0xE1A00211)] // mov r0, r1, lsl r2
#[case::mov_lsr_by_reg(mov(MOV, false, r0, lsr_reg(r1, r2)), 0xE1A00231)] // mov r0, r1, lsr r2
#[case::mov_asr_by_reg(mov(MOV, false, r0, asr_reg(r1, r2)), 0xE1A00251)] // mov r0, r1, asr r2
#[case::mov_ror_by_reg(mov(MOV, false, r0, ror_reg(r1, r2)), 0xE1A00271)] // mov r0, r1, ror r2
#[case::add_lsl_3(alu(ADD, false, r0, r1, lsl(r2, 3)), 0xE0810182)] // add r0, r1, r2, lsl #3
#[case::sub_lsr_by_reg(alu(SUB, false, r0, r1, lsr_reg(r2, r3)), 0xE0410332)] // sub r0, r1, r2, lsr r3
#[case::adds_asr_by_reg_high(alu(ADD, true, r10, r11, asr_reg(r12, r9)), 0xE09BA95C)] // adds r10, r11, r12, asr r9
#[case::cmp_ror_2(cmp(CMP, r0, ror(r1, 2)), 0xE1500161)] // cmp r0, r1, ror #2
fn shifted_operands(#[case] instr: Instr, #[case] expected: u32) {
    assert_encodes(instr, expected);
}

// ---------------------------------------------------------------------------------------------
// Condition codes: every code (and the hs/lo aliases) on one instruction, plus S after a condition
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::add_eq(cond(EQ, alu(ADD, false, r0, r1, reg(r2))), 0x00810002)] // addeq r0, r1, r2
#[case::add_ne(cond(NE, alu(ADD, false, r0, r1, reg(r2))), 0x10810002)] // addne r0, r1, r2
#[case::add_cs(cond(CS, alu(ADD, false, r0, r1, reg(r2))), 0x20810002)] // addcs r0, r1, r2
#[case::add_cc(cond(CC, alu(ADD, false, r0, r1, reg(r2))), 0x30810002)] // addcc r0, r1, r2
#[case::add_mi(cond(MI, alu(ADD, false, r0, r1, reg(r2))), 0x40810002)] // addmi r0, r1, r2
#[case::add_pl(cond(PL, alu(ADD, false, r0, r1, reg(r2))), 0x50810002)] // addpl r0, r1, r2
#[case::add_vs(cond(VS, alu(ADD, false, r0, r1, reg(r2))), 0x60810002)] // addvs r0, r1, r2
#[case::add_vc(cond(VC, alu(ADD, false, r0, r1, reg(r2))), 0x70810002)] // addvc r0, r1, r2
#[case::add_hi(cond(HI, alu(ADD, false, r0, r1, reg(r2))), 0x80810002)] // addhi r0, r1, r2
#[case::add_ls(cond(LS, alu(ADD, false, r0, r1, reg(r2))), 0x90810002)] // addls r0, r1, r2
#[case::add_ge(cond(GE, alu(ADD, false, r0, r1, reg(r2))), 0xA0810002)] // addge r0, r1, r2
#[case::add_lt(cond(LT, alu(ADD, false, r0, r1, reg(r2))), 0xB0810002)] // addlt r0, r1, r2
#[case::add_gt(cond(GT, alu(ADD, false, r0, r1, reg(r2))), 0xC0810002)] // addgt r0, r1, r2
#[case::add_le(cond(LE, alu(ADD, false, r0, r1, reg(r2))), 0xD0810002)] // addle r0, r1, r2
#[case::add_al(cond(AL, alu(ADD, false, r0, r1, reg(r2))), 0xE0810002)] // addal r0, r1, r2
#[case::add_hs_alias(cond(HS, alu(ADD, false, r0, r1, reg(r2))), 0x20810002)] // addhs r0, r1, r2
#[case::add_lo_alias(cond(LO, alu(ADD, false, r0, r1, reg(r2))), 0x30810002)] // addlo r0, r1, r2
#[case::movs_ne(cond(NE, mov(MOV, true, r0, reg(r1))), 0x11B00001)] // movsne r0, r1
fn condition_codes(#[case] instr: Instr, #[case] expected: u32) {
    assert_encodes(instr, expected);
}

// ---------------------------------------------------------------------------------------------
// MUL and MLA
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::mul(mul(false, r0, r1, r2), 0xE0000291)] // mul r0, r1, r2
#[case::muls(mul(true, r3, r4, r5), 0xE0130594)] // muls r3, r4, r5
#[case::mul_high_regs(mul(false, r12, r10, r11), 0xE00C0B9A)] // mul r12, r10, r11
#[case::mla(mla(false, r0, r1, r2, r3), 0xE0203291)] // mla r0, r1, r2, r3
#[case::mlas(mla(true, r4, r5, r6, r7), 0xE0347695)] // mlas r4, r5, r6, r7
#[case::mul_ne(cond(NE, mul(false, r0, r1, r2)), 0x10000291)] // mulne r0, r1, r2
fn multiply(#[case] instr: Instr, #[case] expected: u32) {
    assert_encodes(instr, expected);
}

// ---------------------------------------------------------------------------------------------
// Single data transfer: offsets, pre/post-index, write-back, register and scaled-register offsets
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::ldr_base_only(mem(LDR, r0, off(r1, 0, true)), 0xE5910000)] // ldr r0, [r1]
#[case::str_base_only(mem(STR, r0, off(r1, 0, true)), 0xE5810000)] // str r0, [r1]
#[case::ldrb_base_only(mem(LDRB, r0, off(r1, 0, true)), 0xE5D10000)] // ldrb r0, [r1]
#[case::strb_base_only(mem(STRB, r0, off(r1, 0, true)), 0xE5C10000)] // strb r0, [r1]
#[case::ldr_imm_plus(mem(LDR, r0, off(r1, 4, true)), 0xE5910004)] // ldr r0, [r1, #4]
#[case::ldr_imm_minus(mem(LDR, r0, off(r1, 4, false)), 0xE5110004)] // ldr r0, [r1, #-4]
#[case::ldr_imm_max(mem(LDR, r0, off(r1, 4095, true)), 0xE5910FFF)] // ldr r0, [r1, #4095]
#[case::ldr_imm_min(mem(LDR, r0, off(r1, 4095, false)), 0xE5110FFF)] // ldr r0, [r1, #-4095]
#[case::str_imm(mem(STR, r2, off(r3, 8, true)), 0xE5832008)] // str r2, [r3, #8]
#[case::ldrb_imm(mem(LDRB, r0, off(r1, 1, true)), 0xE5D10001)] // ldrb r0, [r1, #1]
#[case::strb_imm_minus(mem(STRB, r0, off(r1, 1, false)), 0xE5410001)] // strb r0, [r1, #-1]
#[case::ldr_pre_wb(mem(LDR, r0, pre(r1, 4, true)), 0xE5B10004)] // ldr r0, [r1, #4]!
#[case::ldr_pre_wb_minus(mem(LDR, r0, pre(r1, 4, false)), 0xE5310004)] // ldr r0, [r1, #-4]!
#[case::str_pre_wb(mem(STR, r0, pre(r1, 4, true)), 0xE5A10004)] // str r0, [r1, #4]!
#[case::ldr_post(mem(LDR, r0, post(r1, 4, true)), 0xE4910004)] // ldr r0, [r1], #4
#[case::ldr_post_minus(mem(LDR, r0, post(r1, 4, false)), 0xE4110004)] // ldr r0, [r1], #-4
#[case::strb_post(mem(STRB, r0, post(r1, 1, true)), 0xE4C10001)] // strb r0, [r1], #1
#[case::ldr_reg_offset(mem(LDR, r0, off_op(r1, reg(r2), true)), 0xE7910002)] // ldr r0, [r1, r2]
#[case::ldr_reg_offset_minus(mem(LDR, r0, off_op(r1, reg(r2), false)), 0xE7110002)] // ldr r0, [r1, -r2]
#[case::ldr_reg_offset_as_lsl0(mem(LDR, r0, off_op(r1, lsl(r2, 0), true)), 0xE7910002)] // ldr r0, [r1, r2]
#[case::str_reg_offset_pre_wb(mem(STR, r0, pre_op(r1, reg(r2), true)), 0xE7A10002)] // str r0, [r1, r2]!
#[case::ldr_reg_post(mem(LDR, r0, post_op(r1, reg(r2), true)), 0xE6910002)] // ldr r0, [r1], r2
#[case::ldr_reg_post_minus(mem(LDR, r0, post_op(r1, reg(r2), false)), 0xE6110002)] // ldr r0, [r1], -r2
#[case::ldr_scaled_lsl2(mem(LDR, r0, off_op(r1, lsl(r2, 2), true)), 0xE7910102)] // ldr r0, [r1, r2, lsl #2]
#[case::ldr_scaled_lsr4(mem(LDR, r0, off_op(r1, lsr(r2, 4), true)), 0xE7910222)] // ldr r0, [r1, r2, lsr #4]
#[case::ldr_scaled_asr1_minus(mem(LDR, r0, off_op(r1, asr(r2, 1), false)), 0xE71100C2)] // ldr r0, [r1, -r2, asr #1]
#[case::ldr_scaled_ror3(mem(LDR, r0, off_op(r1, ror(r2, 3), true)), 0xE79101E2)] // ldr r0, [r1, r2, ror #3]
#[case::ldr_scaled_rrx(mem(LDR, r0, off_op(r1, rrx(r2), true)), 0xE7910062)] // ldr r0, [r1, r2, rrx]
#[case::ldr_scaled_lsr32(mem(LDR, r0, off_op(r1, lsr(r2, 32), true)), 0xE7910022)] // ldr r0, [r1, r2, lsr #32]
#[case::ldr_scaled_post(mem(LDR, r0, post_op(r1, lsl(r2, 2), true)), 0xE6910102)] // ldr r0, [r1], r2, lsl #2
#[case::ldr_sp_offset(mem(LDR, r0, off(SP, 8, true)), 0xE59D0008)] // ldr r0, [sp, #8]
#[case::ldr_pc_relative(mem(LDR, r0, off(PC, 8, false)), 0xE51F0008)] // ldr r0, [pc, #-8]
#[case::ldr_eq(cond(EQ, mem(LDR, r0, off(r1, 0, true))), 0x05910000)] // ldreq r0, [r1]
#[case::strb_ne(cond(NE, mem(STRB, r0, off(r1, 1, true))), 0x15C10001)] // strbne r0, [r1, #1]
#[case::ldr_high_regs(mem(LDR, r12, off_op(r10, reg(r11), true)), 0xE79AC00B)] // ldr r12, [r10, r11]
fn single_data_transfer(#[case] instr: Instr, #[case] expected: u32) {
    assert_encodes(instr, expected);
}

// ---------------------------------------------------------------------------------------------
// Block data transfer: all eight stack modes with and without write-back, register-list forms
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::ldmfd_wb(block(LDM, FD, r1, &[r2, r3, r4], true), 0xE8B1001C)] // ldmfd r1!, {r2, r3, r4}
#[case::ldmfd_no_wb(block(LDM, FD, r1, &[r2, r3, r4], false), 0xE891001C)] // ldmfd r1, {r2, r3, r4}
#[case::ldmed_wb(block(LDM, ED, r1, &[r2, r3, r4], true), 0xE9B1001C)] // ldmed r1!, {r2, r3, r4}
#[case::ldmed_no_wb(block(LDM, ED, r1, &[r2, r3, r4], false), 0xE991001C)] // ldmed r1, {r2, r3, r4}
#[case::ldmfa_wb(block(LDM, FA, r1, &[r2, r3, r4], true), 0xE831001C)] // ldmfa r1!, {r2, r3, r4}
#[case::ldmfa_no_wb(block(LDM, FA, r1, &[r2, r3, r4], false), 0xE811001C)] // ldmfa r1, {r2, r3, r4}
#[case::ldmea_wb(block(LDM, EA, r1, &[r2, r3, r4], true), 0xE931001C)] // ldmea r1!, {r2, r3, r4}
#[case::ldmea_no_wb(block(LDM, EA, r1, &[r2, r3, r4], false), 0xE911001C)] // ldmea r1, {r2, r3, r4}
#[case::stmfd_wb(block(STM, FD, r1, &[r2, r3, r4], true), 0xE921001C)] // stmfd r1!, {r2, r3, r4}
#[case::stmfd_no_wb(block(STM, FD, r1, &[r2, r3, r4], false), 0xE901001C)] // stmfd r1, {r2, r3, r4}
#[case::stmed_wb(block(STM, ED, r1, &[r2, r3, r4], true), 0xE821001C)] // stmed r1!, {r2, r3, r4}
#[case::stmed_no_wb(block(STM, ED, r1, &[r2, r3, r4], false), 0xE801001C)] // stmed r1, {r2, r3, r4}
#[case::stmfa_wb(block(STM, FA, r1, &[r2, r3, r4], true), 0xE9A1001C)] // stmfa r1!, {r2, r3, r4}
#[case::stmfa_no_wb(block(STM, FA, r1, &[r2, r3, r4], false), 0xE981001C)] // stmfa r1, {r2, r3, r4}
#[case::stmea_wb(block(STM, EA, r1, &[r2, r3, r4], true), 0xE8A1001C)] // stmea r1!, {r2, r3, r4}
#[case::stmea_no_wb(block(STM, EA, r1, &[r2, r3, r4], false), 0xE881001C)] // stmea r1, {r2, r3, r4}
#[case::push_idiom(block(STM, FD, SP, &[r0, r1, r2, r3, LR], true), 0xE92D400F)] // stmfd sp!, {r0-r3, lr}
#[case::pop_and_return_idiom(block(LDM, FD, SP, &[r0, r1, r2, r3, PC], true), 0xE8BD800F)] // ldmfd sp!, {r0-r3, pc}
#[case::single_register(block(STM, FD, SP, &[r0], true), 0xE92D0001)] // stmfd sp!, {r0}
#[case::all_registers_no_wb(block(STM, FD, SP, &[r0, r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11, r12, SP, LR, PC], false), 0xE90DFFFF)] // stmfd sp, {r0-r15}
#[case::unsorted_list_same_as_sorted(block(LDM, FD, SP, &[r3, r1], true), 0xE8BD000A)] // ldmfd sp!, {r1, r3}
#[case::conditional(cond(EQ, block(LDM, FD, SP, &[r0, r1], true)), 0x08BD0003)] // ldmfdeq sp!, {r0, r1}
fn block_data_transfer(#[case] instr: Instr, #[case] expected: u32) {
    assert_encodes(instr, expected);
}

// ---------------------------------------------------------------------------------------------
// B and BL: offsets are bytes relative to (instruction address + 8), as stored by the assembler
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::b_forward_zero(branch(false, 0), 0xEA000000)] // b . + 8 + (0)
#[case::b_forward_one_word(branch(false, 4), 0xEA000001)] // b . + 8 + (4)
#[case::b_back_one_word(branch(false, -4), 0xEAFFFFFF)] // b . + 8 + (-4)
#[case::b_to_self(branch(false, -8), 0xEAFFFFFE)] // b . + 8 + (-8)
#[case::b_forward_100(branch(false, 100), 0xEA000019)] // b . + 8 + (100)
#[case::b_back_100(branch(false, -100), 0xEAFFFFE7)] // b . + 8 + (-100)
#[case::b_max_forward(branch(false, 33554428), 0xEA7FFFFF)] // b . + 8 + (33554428)
#[case::b_max_backward(branch(false, -33554432), 0xEA800000)] // b . + 8 + (-33554432)
#[case::bl_forward_zero(branch(true, 0), 0xEB000000)] // bl . + 8 + (0)
#[case::bl_back_to_self(branch(true, -8), 0xEBFFFFFE)] // bl . + 8 + (-8)
#[case::bl_forward_100(branch(true, 100), 0xEB000019)] // bl . + 8 + (100)
#[case::beq_back_3_words(cond(EQ, branch(false, -12)), 0x0AFFFFFD)] // beq . + 8 + (-12)
#[case::bne_back_3_words(cond(NE, branch(false, -12)), 0x1AFFFFFD)] // bne . + 8 + (-12)
#[case::bge_back_3_words(cond(GE, branch(false, -12)), 0xAAFFFFFD)] // bge . + 8 + (-12)
#[case::blt_back_3_words(cond(LT, branch(false, -12)), 0xBAFFFFFD)] // blt . + 8 + (-12)
#[case::bgt_back_3_words(cond(GT, branch(false, -12)), 0xCAFFFFFD)] // bgt . + 8 + (-12)
#[case::ble_back_3_words(cond(LE, branch(false, -12)), 0xDAFFFFFD)] // ble . + 8 + (-12)
#[case::bhi_back_3_words(cond(HI, branch(false, -12)), 0x8AFFFFFD)] // bhi . + 8 + (-12)
#[case::bls_back_3_words(cond(LS, branch(false, -12)), 0x9AFFFFFD)] // bls . + 8 + (-12)
#[case::bleq_forward(cond(EQ, branch(true, 4)), 0x0B000001)] // bleq . + 8 + (4)
fn branches(#[case] instr: Instr, #[case] expected: u32) {
    assert_encodes(instr, expected);
}

// ---------------------------------------------------------------------------------------------
// Software interrupts
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::swi_0(swi(0), 0xEF000000)] // swi 0
#[case::swi_2(swi(2), 0xEF000002)] // swi 2
#[case::swi_max_comment(swi(0xFFFFFF), 0xEFFFFFFF)] // swi 0xffffff
#[case::swi_eq(cond(EQ, swi(1)), 0x0F000001)] // swieq 1
fn software_interrupts(#[case] instr: Instr, #[case] expected: u32) {
    assert_encodes(instr, expected);
}

// ---------------------------------------------------------------------------------------------
// Instructions the encoder must refuse
// ---------------------------------------------------------------------------------------------

#[rstest]
#[case::lsl_32(mov(MOV, false, r0, lsl(r1, 32)))]
#[case::lsl_255(mov(MOV, false, r0, lsl(r1, 255)))]
#[case::lsr_33(mov(MOV, false, r0, lsr(r1, 33)))]
#[case::asr_33(mov(MOV, false, r0, asr(r1, 33)))]
#[case::ror_32(mov(MOV, false, r0, ror(r1, 32)))]
#[case::memory_offset_4096(mem(LDR, r0, off(r1, 4096, true)))]
#[case::memory_offset_minus_4096(mem(LDR, r0, off(r1, 4096, false)))]
#[case::memory_pre_index_offset_4096(mem(STR, r0, pre(r1, 4096, true)))]
#[case::memory_post_index_offset_4096(mem(LDRB, r0, post(r1, 4096, true)))]
#[case::unresolved_branch_label(al(Op::Branch { link: false, target: BranchTarget::Label(String::from("loop")) }))]
fn rejects_invalid_instruction(#[case] instr: Instr) {
    assert_rejected(instr);
}

// ---------------------------------------------------------------------------------------------
// Known gaps. Each case below currently fails; remove the #[ignore] once the encoder is fixed.
// ---------------------------------------------------------------------------------------------

/// Decodes a data-processing immediate field (8-bit value rotated right by twice the 4-bit
/// rotate field), as in datasheet section 4.5.3.
fn decode_immediate_field(field: u32) -> u32 {
    (field & 0xFF).rotate_right(2 * ((field >> 8) & 0xF))
}

/// The encoder writes `Operand::Imm(n)` into the 12-bit field unchanged. Immediates that need a
/// rotation (anything above 255 that fits the rotated-8-bit form) therefore encode to the wrong
/// value, and values that do not fit corrupt neighbouring fields.
///
/// More than one (rotate, value) pair can represent the same constant, so this checks the decoded
/// value rather than a fixed bit pattern.
#[rstest]
#[case::bit_8(0x100)]
#[case::bit_12(0x1000)]
#[case::top_byte(0xFF00_0000)]
#[case::top_bit(0x8000_0000)]
#[case::ror_wraps_around(0xF000_000F)]
#[case::scaled_byte(0x3FC)]
#[case::mid_word(0x0FF0_0000)]
#[case::shifted_odd(0x104)]
#[ignore = "encoder does not yet turn immediates into rotated 8-bit fields (datasheet 4.5.3)"]
fn encodes_rotated_immediates(#[case] value: u32) {
    // mov r0, #value
    let mov_word = mov(MOV, false, r0, imm(value))
        .encode()
        .expect("should encode");
    assert_eq!(
        0xE3A0_0000,
        mov_word & 0xFFFF_F000,
        "fields other than the immediate changed"
    );
    assert_eq!(
        value,
        decode_immediate_field(mov_word & 0xFFF),
        "mov r0, #{value:#x}"
    );

    // add r1, r2, #value
    let add_word = alu(ADD, false, r1, r2, imm(value))
        .encode()
        .expect("should encode");
    assert_eq!(
        0xE282_1000,
        add_word & 0xFFFF_F000,
        "fields other than the immediate changed"
    );
    assert_eq!(
        value,
        decode_immediate_field(add_word & 0xFFF),
        "add r1, r2, #{value:#x}"
    );
}

#[rstest]
#[case::needs_nine_bits(mov(MOV, false, r0, imm(0x101)))]
#[case::too_wide_for_any_rotation(alu(ADD, false, r0, r1, imm(0x12345)))]
#[case::all_ones(mov(MOV, false, r0, imm(0xFFFF_FFFF)))]
#[ignore = "encoder does not yet check that an immediate fits a rotated 8-bit field"]
fn rejects_unencodable_immediates(#[case] instr: Instr) {
    assert_rejected(instr);
}

#[rstest]
#[case::swi_25_bits(swi(0x100_0000))]
#[case::swi_max_u32(swi(u32::MAX))]
#[ignore = "encoder does not yet check that a SWI number fits in 24 bits"]
fn rejects_oversized_swi_numbers(#[case] instr: Instr) {
    assert_rejected(instr);
}

#[rstest]
#[case::offset_2(branch(false, 2))]
#[case::offset_minus_2(branch(true, -2))]
#[case::offset_5(branch(false, 5))]
#[ignore = "encoder truncates branch offsets that are not multiples of 4 instead of rejecting them"]
fn rejects_unaligned_branch_offsets(#[case] instr: Instr) {
    assert_rejected(instr);
}

#[rstest]
#[case::ldm(block(LDM, FD, SP, &[], true))]
#[case::stm(block(STM, FD, SP, &[], false))]
#[ignore = "encoder accepts an empty register list; ARM requires at least one register"]
fn rejects_empty_register_lists(#[case] instr: Instr) {
    assert_rejected(instr);
}

#[rstest]
#[case::ldr(mem(LDR, r0, Address::Label(String::from("value"))))]
#[ignore = "Address::Label currently panics in the encoder instead of returning an error"]
fn rejects_unresolved_address_labels(#[case] instr: Instr) {
    assert_rejected(instr);
}
