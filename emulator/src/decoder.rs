//! The decoder interprets bit patterns as ARM instructions.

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

use crate::{bits::ExtractBits, cpu, errors::*};
use common::*;

/// Attempt to decode a 32-bit integer into an ARM instruction.
pub fn decode(code: u32) -> EmuResult<Instr> {
    let cond = decode_cond_code(code)?;
    let determinant = code.bits(27, 25);
    let op = match determinant {
        0b000 => {
            if code.bits(27, 22) == 0 && code.bits(7, 4) == 0b1001 {
                decode_multiply(code)
            } else if code.bit(7) == 1 && code.bit(4) == 1 {
                return Err(EmuError::UnsupportedInstr {
                    code,
                    reason: String::from("not implemented yet"),
                });
            } else {
                decode_data_processing(code)?
            }
        }
        0b001 => decode_data_processing(code)?,
        0b010 | 0b011 => decode_memory(code),
        0b100 => decode_block(code),
        0b101 => decode_branch(code),
        0b111 => decode_swi(code),
        _ => {
            return Err(EmuError::UnsupportedInstr {
                code,
                reason: String::from("not implemented yet"),
            });
        }
    };
    Ok(Instr { cc: cond, op })
}

fn decode_cond_code(code: u32) -> EmuResult<CondCode> {
    // Table 4-2
    match code.bits(31, 28) {
        0b0000 => Ok(CondCode::eq),
        0b0001 => Ok(CondCode::ne),
        0b0010 => Ok(CondCode::cs),
        0b0011 => Ok(CondCode::cc),
        0b0100 => Ok(CondCode::mi),
        0b0101 => Ok(CondCode::pl),
        0b0110 => Ok(CondCode::vs),
        0b0111 => Ok(CondCode::vc),
        0b1000 => Ok(CondCode::hi),
        0b1001 => Ok(CondCode::ls),
        0b1010 => Ok(CondCode::ge),
        0b1011 => Ok(CondCode::lt),
        0b1100 => Ok(CondCode::gt),
        0b1101 => Ok(CondCode::le),
        0b1110 => Ok(CondCode::al),
        _ => Err(EmuError::UndefinedInstr { code }),
    }
}

fn decode_branch(code: u32) -> Op {
    let link = code.bit(24) == 1;
    let mut target = code.bits(23, 0);
    if target.bit(23) == 1 {
        target |= 0xff000000;
    }
    Op::Branch {
        link,
        target: target << 2,
    }
}

fn decode_multiply(code: u32) -> Op {
    let s = code.bit(20) == 1;
    let a = code.bit(21) == 1;
    let rd = Reg::try_from(code.bits(19, 16)).expect("4 bits must map to a register");
    let rn = Reg::try_from(code.bits(15, 12)).expect("4 bits must map to a register");
    let rs = Reg::try_from(code.bits(11, 8)).expect("4 bits must map to a register");
    let rm = Reg::try_from(code.bits(3, 0)).expect("4 bits must map to a register");
    if a {
        Op::Mla { s, rd, rm, rs, rn }
    } else {
        Op::Mul { s, rd, rm, rs }
    }
}

fn decode_memory(code: u32) -> Op {
    let rd = Reg::try_from(code.bits(15, 12)).expect("4 bits must map to a register");
    let rn = Reg::try_from(code.bits(19, 16)).expect("4 bits must map to a register");

    let load = code.bit(20) == 1;
    let byte = code.bit(22) == 1;
    let op = match (load, byte) {
        (true, true) => MemOp::ldrb,
        (true, false) => MemOp::ldr,
        (false, true) => MemOp::strb,
        (false, false) => MemOp::str,
    };

    let write_back = code.bit(21) == 1;
    let pre_index = code.bit(24) == 1;
    let add_offset = code.bit(23) == 1;
    let addr = if code.bit(25) == 0 {
        // immediate offset
        let mut offset = code.bits(11, 0);
        if !add_offset {
            offset = offset.wrapping_neg();
        }

        Address::Imm {
            base: rn,
            offset: Operand::Imm(offset),
        }
    } else {
        // register offset
        let rm = Reg::try_from(code.bits(3, 0)).expect("4 bits must map to a register");
        let shift_size = (code.bits(11, 7)) as u8;
        let shift = match (code.bits(6, 5), shift_size) {
            (0, _) => Shift::lsl(ShiftSize::Imm(shift_size)),
            (1, 0) => Shift::lsr(ShiftSize::Imm(32)),
            (1, _) => Shift::lsr(ShiftSize::Imm(shift_size)),
            (2, 0) => Shift::asr(ShiftSize::Imm(32)),
            (2, _) => Shift::asr(ShiftSize::Imm(shift_size)),
            (3, 0) => Shift::rrx,
            (3, _) => Shift::ror(ShiftSize::Imm(shift_size)),
            _ => unreachable!("2 bits can only take values 0..3"),
        };
        let offset = Operand::RegShift(rm, shift);
        match (write_back, pre_index) {
            (false, _) => Address::Imm { base: rn, offset },
            (true, false) => Address::PostIndex { base: rn, offset },
            (true, true) => Address::PreIndex { base: rn, offset },
        }
    };

    Op::Mem { op, rd, addr }
}

fn decode_block(code: u32) -> Op {
    let rn = Reg::try_from(code.bits(19, 16)).expect("4 bits must map to a register");

    let reg_list_bits = code.bits(15, 0);
    let reg_list = (0..=15)
        .filter(|i| reg_list_bits.bit(*i) == 1)
        .map(|i| Reg::try_from(i).expect("integer 0..15 must map to a register"))
        .collect();

    let l = code.bit(20) << 2;
    let p = code.bit(24) << 1;
    let u = code.bit(23);

    // Table 4-6
    let (op, mode) = match l | p | u {
        0b111 => (BlockOp::ldm, BlockMode::ed),
        0b101 => (BlockOp::ldm, BlockMode::fd),
        0b110 => (BlockOp::ldm, BlockMode::ea),
        0b100 => (BlockOp::ldm, BlockMode::fa),
        0b011 => (BlockOp::stm, BlockMode::fa),
        0b001 => (BlockOp::stm, BlockMode::ea),
        0b010 => (BlockOp::stm, BlockMode::fd),
        0b000 => (BlockOp::stm, BlockMode::ed),
        _ => unreachable!("3 bits only have 8 possibilities"),
    };

    Op::Block {
        op,
        mode,
        rn,
        reg_list,
        write_back: code.bit(21) == 1,
    }
}

fn decode_swi(code: u32) -> Op {
    Op::Swi {
        value: code.bits(23, 0),
    }
}

fn decode_immediate(code: u32) -> u32 {
    let imm = code.bits(7, 0);
    let rot = code.bits(11, 8);
    cpu::shifter::ror(imm, 2 * rot as u8, false).0
}

fn decode_shift(code: u32) -> Shift {
    if code.bit(4) == 0 {
        // immediate shift
        let imm = code.bits(11, 7) as u8;
        match code.bits(6, 5) {
            0b00 => Shift::lsl(ShiftSize::Imm(imm)),
            0b01 => Shift::lsr(ShiftSize::Imm(if imm == 0 { 32 } else { imm })),
            0b10 => Shift::asr(ShiftSize::Imm(if imm == 0 { 32 } else { imm })),
            0b11 => {
                if imm == 0 {
                    Shift::rrx
                } else {
                    Shift::ror(ShiftSize::Imm(imm))
                }
            }
            _ => unreachable!("two bits only have four alternatives"),
        }
    } else {
        let rs = Reg::try_from(code.bits(11, 8)).expect("4 bits must map to a register");
        match code.bits(6, 5) {
            0b00 => Shift::lsl(ShiftSize::Reg(rs)),
            0b01 => Shift::lsr(ShiftSize::Reg(rs)),
            0b10 => Shift::asr(ShiftSize::Reg(rs)),
            0b11 => Shift::ror(ShiftSize::Reg(rs)),
            _ => unreachable!("two bits only have four alternatives"),
        }
    }
}

fn decode_data_processing(code: u32) -> EmuResult<Op> {
    let rn = Reg::try_from(code.bits(19, 16)).expect("4 bits must map to a register");
    let rd = Reg::try_from(code.bits(15, 12)).expect("4 bits must map to a register");
    let s = code.bit(20) == 1;
    let op2 = if code.bit(25) == 1 {
        Operand::Imm(decode_immediate(code))
    } else {
        let rm = Reg::try_from(code.bits(3, 0)).expect("4 bits must map to a register");
        Operand::RegShift(rm, decode_shift(code))
    };

    let op = match code.bits(24, 21) {
        0b0000 => Op::DataAlu {
            op: DataAluOp::and,
            s,
            rd,
            rn,
            op2,
        },
        0b0001 => Op::DataAlu {
            op: DataAluOp::eor,
            s,
            rd,
            rn,
            op2,
        },
        0b0010 => Op::DataAlu {
            op: DataAluOp::sub,
            s,
            rd,
            rn,
            op2,
        },
        0b0011 => Op::DataAlu {
            op: DataAluOp::rsb,
            s,
            rd,
            rn,
            op2,
        },
        0b0100 => Op::DataAlu {
            op: DataAluOp::add,
            s,
            rd,
            rn,
            op2,
        },
        0b1000 => Op::DataCmp {
            op: DataCmpOp::tst,
            rn,
            op2,
        },
        0b1001 => Op::DataCmp {
            op: DataCmpOp::teq,
            rn,
            op2,
        },
        0b1010 => Op::DataCmp {
            op: DataCmpOp::cmp,
            rn,
            op2,
        },
        0b1011 => Op::DataCmp {
            op: DataCmpOp::cmn,
            rn,
            op2,
        },
        0b1100 => Op::DataAlu {
            op: DataAluOp::orr,
            s,
            rd,
            rn,
            op2,
        },
        0b1101 => Op::DataMov {
            op: DataMovOp::mov,
            s,
            rd,
            op2,
        },
        0b1110 => Op::DataAlu {
            op: DataAluOp::bic,
            s,
            rd,
            rn,
            op2,
        },
        0b1111 => Op::DataMov {
            op: DataMovOp::mvn,
            s,
            rd,
            op2,
        },
        _ => {
            return Err(EmuError::UnsupportedInstr {
                code,
                reason: String::from("not implemented yet"),
            });
        }
    };
    Ok(op)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(0b1101_101_1_000000000000000000001111,
           Instr { cc: CondCode::le, op: Op::Branch { link: true, target: 15 } })]
    #[case(0b1110_000000_0_1_0000_0100_0100_1001_1000,
           Instr { cc: CondCode::al, op: Op::Mul { s: true, rd: Reg::r0, rm: Reg::r8, rs: Reg::r4 } })]
    fn test_decode(#[case] code: u32, #[case] expected: Instr) {
        let actual = decode(code).expect("decoding should succeed");
        assert_eq!(expected, actual);
    }
}
