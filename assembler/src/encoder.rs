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

use common::{asm_errors::*, isa::*};

/// An encodable value has a binary representation in ARM32.
pub trait Encodable {
    fn encode(&self) -> AsmResult<u32>;
}

impl Encodable for Reg {
    fn encode(&self) -> AsmResult<u32> {
        Ok(*self as u32)
    }
}

impl Encodable for CondCode {
    fn encode(&self) -> AsmResult<u32> {
        match self {
            CondCode::eq => Ok(0b0000),
            CondCode::ne => Ok(0b0001),
            CondCode::cs => Ok(0b0010),
            CondCode::cc => Ok(0b0011),
            CondCode::mi => Ok(0b0100),
            CondCode::pl => Ok(0b0101),
            CondCode::vs => Ok(0b0110),
            CondCode::vc => Ok(0b0111),
            CondCode::hi => Ok(0b1000),
            CondCode::ls => Ok(0b1001),
            CondCode::ge => Ok(0b1010),
            CondCode::lt => Ok(0b1011),
            CondCode::gt => Ok(0b1100),
            CondCode::le => Ok(0b1101),
            CondCode::al => Ok(0b1110),
        }
    }
}

impl Encodable for Shift {
    fn encode(&self) -> AsmResult<u32> {
        match self {
            Shift::lsl(ShiftSize::Imm(n)) => {
                if *n > 31 {
                    Err(AsmErr::EncodingError(String::from(
                        "maximum immediate shift size for LSL is 31",
                    )))
                } else {
                    Ok((*n as u32) << 3)
                }
            }
            Shift::lsr(ShiftSize::Imm(n)) => match n {
                0 => Ok(0), // encoded as lsl #0
                1..=31 => Ok((*n as u32) << 3 | 0b010),
                32 => Ok(0b010), // encoded as lsr #0
                _ => Err(AsmErr::EncodingError(String::from(
                    "maximum immediate shift size for LSR is 32",
                ))),
            },
            Shift::asr(ShiftSize::Imm(n)) => match n {
                0 => Ok(0), // encoded as lsl #0
                1..=31 => Ok((*n as u32) << 3 | 0b100),
                32 => Ok(0b100), // encoded as asr #0
                _ => Err(AsmErr::EncodingError(String::from(
                    "maximum immediate shift size for ASR is 32",
                ))),
            },
            Shift::ror(ShiftSize::Imm(n)) => match n {
                0 => Ok(0), // encoded as lsl #0
                1..=31 => Ok((*n as u32) << 3 | 0b110),
                _ => Err(AsmErr::EncodingError(String::from(
                    "maximum immediate shift size for ROR is 31",
                ))),
            },
            Shift::lsl(ShiftSize::Reg(r)) => Ok((r.encode()? << 4) | 0b0001),
            Shift::lsr(ShiftSize::Reg(r)) => Ok((r.encode()? << 4) | 0b0011),
            Shift::asr(ShiftSize::Reg(r)) => Ok((r.encode()? << 4) | 0b0101),
            Shift::ror(ShiftSize::Reg(r)) => Ok((r.encode()? << 4) | 0b0111),
            Shift::rrx => Ok(0b110), // encoded as ror #0
        }
    }
}

impl Encodable for Operand {
    fn encode(&self) -> AsmResult<u32> {
        match self {
            Operand::Imm(n, _) => {
                for rot in 0..16 {
                    let n1 = n.rotate_left(rot * 2);
                    if n1 <= 0xff {
                        return Ok(n1 | (rot << 8));
                    }
                }

                Err(AsmErr::EncodingError(format!(
                    "immediate value {n} cannot be encoded"
                )))
            }
            Operand::Reg(r) => r.encode(),
            Operand::RegShift(r, sh) => Ok(r.encode()? | (sh.encode()? << 4)),
        }
    }
}

impl Encodable for Op {
    fn encode(&self) -> AsmResult<u32> {
        match self {
            Op::DataAlu { op, s, rd, rn, op2 } => {
                let opcode: u32 = match op {
                    DataAluOp::add => 0b0100,
                    DataAluOp::sub => 0b0010,
                    DataAluOp::rsb => 0b0011,
                    DataAluOp::and => 0b0000,
                    DataAluOp::orr => 0b1100,
                    DataAluOp::eor => 0b0001,
                    DataAluOp::bic => 0b1110,
                };
                let mut code = if let Operand::Imm(_, _) = op2 { 1 } else { 0 };
                code = (code << 4) | opcode;
                code = (code << 1) | *s as u32;
                code = (code << 4) | rn.encode()?;
                code = (code << 4) | rd.encode()?;
                code = (code << 12) | op2.encode()?;
                Ok(code)
            }
            Op::DataMov { op, s, rd, op2 } => {
                let opcode: u32 = match op {
                    DataMovOp::mov => 0b1101,
                    DataMovOp::mvn => 0b1111,
                };
                let mut code = if let Operand::Imm(_, _) = op2 { 1 } else { 0 };
                code = (code << 4) | opcode;
                code = (code << 1) | *s as u32;
                code <<= 4;
                code = (code << 4) | rd.encode()?;
                code = (code << 12) | op2.encode()?;
                Ok(code)
            }
            Op::DataCmp { op, rn, op2 } => {
                let opcode: u32 = match op {
                    DataCmpOp::cmp => 0b1010,
                    DataCmpOp::cmn => 0b1011,
                    DataCmpOp::tst => 0b1000,
                    DataCmpOp::teq => 0b1001,
                };

                let mut code = if let Operand::Imm(_, _) = op2 { 1 } else { 0 };
                code = (code << 4) | opcode;
                code = (code << 1) | 1;
                code = (code << 4) | rn.encode()?;
                code <<= 4;
                code = (code << 12) | op2.encode()?;
                Ok(code)
            }
            Op::Mul { s, rd, rm, rs } => {
                let mut code = *s as u32;
                code = (code << 4) | rd.encode()?;
                code <<= 4;
                code = (code << 4) | rs.encode()?;
                code = (code << 4) | 0b1001;
                code = (code << 4) | rm.encode()?;
                Ok(code)
            }
            Op::Mla { s, rd, rm, rs, rn } => {
                let mut code = 2 | *s as u32;
                code = (code << 4) | rd.encode()?;
                code = (code << 4) | rn.encode()?;
                code = (code << 4) | rs.encode()?;
                code = (code << 4) | 0b1001;
                code = (code << 4) | rm.encode()?;
                Ok(code)
            }
            Op::Mem { op, rd, addr } => {
                if let Address::Label(_) = addr {
                    return Err(AsmErr::EncodingError(String::from(
                        "cannot encode an unresolved label",
                    )));
                }

                let (l, b) = match op {
                    MemOp::ldr => (1, 0),
                    MemOp::ldrb => (1, 1),
                    MemOp::str => (0, 0),
                    MemOp::strb => (0, 1),
                };

                let i = if let Operand::Imm(_, _) = addr.offset() {
                    0
                } else {
                    1
                };

                let p = match addr {
                    Address::Imm {
                        rn: _,
                        offset: _,
                        add: _,
                    } => 1,
                    Address::PreIndex {
                        rn: _,
                        offset: _,
                        add: _,
                    } => 1,
                    _ => 0,
                };

                let w = match addr {
                    Address::PreIndex {
                        rn: _,
                        offset: _,
                        add: _,
                    } => 1,
                    _ => 0,
                };

                let mut code = 1;
                code = (code << 1) | i;
                code = (code << 1) | p;
                code = (code << 1) | addr.add() as u32;
                code = (code << 1) | b;
                code = (code << 1) | w;
                code = (code << 1) | l;
                code = (code << 4) | addr.rn().encode()?;
                code = (code << 4) | rd.encode()?;

                // immediate memory offsets limited to 12 bits
                if let Operand::Imm(n, _) = addr.offset()
                    && *n >= 4096
                {
                    return Err(AsmErr::EncodingError(String::from(
                        "immediate memory offsets cannot be larger than 4095",
                    )));
                }
                let offset_code = if let Operand::Imm(n, _) = addr.offset() {
                    n & 0xfff
                } else {
                    addr.offset().encode()?
                };
                code = (code << 12) | offset_code;
                Ok(code)
            }
            Op::Branch { link, target } => {
                let BranchTarget::Offset(offset) = target else {
                    return Err(AsmErr::EncodingError(String::from("cannot encode labels")));
                };
                let shifted_offset = ((*offset >> 2) as u32) & 0xffffff;

                let mut code = 0b101;
                code = (code << 1) | *link as u32;
                code = (code << 24) | shifted_offset;
                Ok(code)
            }
            Op::Block {
                op,
                mode,
                rn,
                reg_list,
                write_back,
            } => {
                let pd = match (op, mode) {
                    (BlockOp::ldm, BlockMode::ed) => 0b11,
                    (BlockOp::ldm, BlockMode::fd) => 0b01,
                    (BlockOp::ldm, BlockMode::ea) => 0b10,
                    (BlockOp::ldm, BlockMode::fa) => 0b00,
                    (BlockOp::stm, BlockMode::fa) => 0b11,
                    (BlockOp::stm, BlockMode::ea) => 0b01,
                    (BlockOp::stm, BlockMode::fd) => 0b10,
                    (BlockOp::stm, BlockMode::ed) => 0b00,
                };
                let reg_bits = reg_list
                    .iter()
                    .map(|r| 1u32 << (*r as u32))
                    .reduce(|acc, r| acc | r)
                    .ok_or(AsmErr::EncodingError(String::from(
                        "block transfer cannot have empty register lists",
                    )))?;

                let mut code = 0b100;
                code = (code << 2) | pd;
                code <<= 1;
                code = (code << 1) | *write_back as u32;
                code = (code << 1) | if *op == BlockOp::ldm { 1 } else { 0 };
                code = (code << 4) | rn.encode()?;
                code = (code << 16) | reg_bits;
                Ok(code)
            }
            Op::Swi { value } => {
                if *value > 0xffffff {
                    return Err(AsmErr::EncodingError(format!(
                        "value {value} is too large to encode in a SWI"
                    )));
                }
                let mut code = 0b1111;
                code = (code << 24) | value;
                Ok(code)
            }
        }
    }
}

impl Encodable for Instr {
    fn encode(&self) -> AsmResult<u32> {
        Ok((self.cc.encode()? << 28) | self.op.encode()?)
    }
}
