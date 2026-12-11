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

use crate::bits;
use common::{errors::*, *};

/// Attempt to decode a 32-bit integer into an ARM instruction.
pub fn decode(code: u32) -> EmuResult<Instr> {
    let cond = cond_code_from_bits(bits!(code, 31:28))?;
    let determinant = bits!(code, 27:25);
    let op = match determinant {
        0b000 => {
            if bits!(code, 27:22) == 0 && bits!(code, 7:4) == 0b1001 {
                decode_multiply(code)
            } else {
                todo!()
            }
        }
        0b010 | 0b011 => decode_memory(code),
        0b100 => decode_block(code),
        0b101 => decode_branch(code),
        _ => {
            return Err(EmuError::UnsupportedInstr {
                code,
                reason: String::from("not implemented yet"),
            });
        }
    };
    Ok(Instr { cc: cond, op })
}

fn cond_code_from_bits(bits: u32) -> EmuResult<CondCode> {
    match bits {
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
        _ => todo!(),
    }
}

fn decode_branch(code: u32) -> Op {
    let link = bits!(code, 24) == 1;
    let target = bits!(code, 23:0);
    Op::Branch { link, target }
}

fn decode_multiply(code: u32) -> Op {
    let s = bits!(code, 20) == 1;
    let a = bits!(code, 21) == 1;
    let rd = Reg::try_from(bits!(code, 19:16)).expect("4 bits must map to a register");
    let rn = Reg::try_from(bits!(code, 15:12)).expect("4 bits must map to a register");
    let rs = Reg::try_from(bits!(code, 11:8)).expect("4 bits must map to a register");
    let rm = Reg::try_from(bits!(code, 3:0)).expect("4 bits must map to a register");
    Op::Mul {
        op: if a { MulOp::mla } else { MulOp::mul },
        rd,
        rm,
        rs,
        rn: if a { Some(rn) } else { None },
    }
}

fn decode_memory(code: u32) -> Op {
    let rd = Reg::try_from(bits!(code, 15:12)).expect("4 bits must map to a register");
    let rn = Reg::try_from(bits!(code, 19:16)).expect("4 bits must map to a register");

    let load = bits!(code, 20) == 1;
    let byte = bits!(code, 22) == 1;
    let op = match (load, byte) {
        (true, true) => MemOp::ldrb,
        (true, false) => MemOp::ldr,
        (false, true) => MemOp::strb,
        (false, false) => MemOp::str,
    };

    let write_back = bits!(code, 21) == 1;
    let add_offset = bits!(code, 23) == 1;
    let addr = if bits!(code, 25) == 0 {
        // immediate offset
        let mut offset = bits!(code, 11:0);
        if !add_offset {
            offset = !offset;
        }

        Address::Imm {
            base: rn,
            offset: Operand::Imm(offset),
        }
    } else {
        // register offset
        let rm = Reg::try_from(bits!(code, 3:0)).expect("4 bits must map to a register");
        let shift_size = bits!(code, 11:7) as u8;
        let shift = match bits!(code, 6:5) {
            0 => Shift::lsl(ShiftSize::Imm(shift_size)),
            1 => Shift::lsr(ShiftSize::Imm(shift_size)),
            2 => Shift::asr(ShiftSize::Imm(shift_size)),
            3 => Shift::ror(ShiftSize::Imm(shift_size)),
            _ => panic!("2 bits can only take values 0..3"),
        };
        Address::Imm {
            base: rn,
            offset: Operand::RegShift(rm, shift),
        }
    };

    Op::Mem { op, rd, addr }
}

fn decode_block(code: u32) -> Op {
    let rn = Reg::try_from(bits!(code, 19:16)).expect("4 bits must map to a register");

    let reg_list_bits = bits!(code, 15:0);
    let reg_list = (0..=15)
        .filter(|i| bits!(reg_list_bits, i) == 1)
        .map(|i| Reg::try_from(i).expect("integer 0..15 must map to a register"))
        .collect();

    let l = bits!(code, 20) << 2;
    let p = bits!(code, 24) << 1;
    let u = bits!(code, 23);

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
        _ => panic!("3 bits only have 8 possibilities"),
    };

    Op::Block {
        op,
        mode,
        rn,
        reg_list,
        write_back: bits!(code, 21) == 1,
    }
}
