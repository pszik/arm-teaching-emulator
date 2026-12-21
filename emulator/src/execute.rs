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

use super::*;
use crate::cpu::{alu, shifter};

impl ArmEmulator {
    fn resolve_operand(&self, op: Operand) -> (u32, bool) {
        match op {
            Operand::Imm(n) => (n, self.cpu.flags.c),
            Operand::Reg(r) => (self.cpu.get_reg(r, 4), self.cpu.flags.c),
            Operand::RegShift(r, sh) => {
                let base = self.cpu.get_reg(
                    r,
                    match sh.shift_size() {
                        ShiftSize::Reg(_) => 8,
                        ShiftSize::Imm(_) => 4,
                    },
                );
                match sh {
                    Shift::lsl(ShiftSize::Imm(size)) => shifter::lsl(base, size, self.cpu.flags.c),
                    Shift::lsl(ShiftSize::Reg(r)) => {
                        shifter::lsl(base, self.cpu.get_reg(r, 8) as u8, self.cpu.flags.c)
                    }
                    Shift::lsr(ShiftSize::Imm(size)) => shifter::lsr(base, size, self.cpu.flags.c),
                    Shift::lsr(ShiftSize::Reg(r)) => {
                        shifter::lsr(base, self.cpu.get_reg(r, 8) as u8, self.cpu.flags.c)
                    }
                    Shift::asr(ShiftSize::Imm(size)) => shifter::asr(base, size, self.cpu.flags.c),
                    Shift::asr(ShiftSize::Reg(r)) => {
                        shifter::asr(base, self.cpu.get_reg(r, 8) as u8, self.cpu.flags.c)
                    }
                    Shift::ror(ShiftSize::Imm(size)) => shifter::ror(base, size, self.cpu.flags.c),
                    Shift::ror(ShiftSize::Reg(r)) => {
                        shifter::ror(base, self.cpu.get_reg(r, 8) as u8, self.cpu.flags.c)
                    }
                    Shift::rrx => shifter::rrx(base, self.cpu.flags.c),
                }
            }
        }
    }

    fn is_cond_met(&self, cond: CondCode) -> bool {
        match cond {
            CondCode::eq => self.cpu.flags.z,
            CondCode::ne => !self.cpu.flags.z,
            CondCode::ge => self.cpu.flags.n == self.cpu.flags.v,
            CondCode::gt => (self.cpu.flags.n == self.cpu.flags.v) && !self.cpu.flags.z,
            CondCode::lt => self.cpu.flags.n != self.cpu.flags.v,
            CondCode::le => (self.cpu.flags.n != self.cpu.flags.v) || self.cpu.flags.z,
            CondCode::hi => self.cpu.flags.c && !self.cpu.flags.z,
            CondCode::ls => !self.cpu.flags.c || self.cpu.flags.z,
            CondCode::cs => self.cpu.flags.c,
            CondCode::cc => !self.cpu.flags.c,
            CondCode::mi => self.cpu.flags.n,
            CondCode::pl => !self.cpu.flags.n,
            CondCode::vs => self.cpu.flags.v,
            CondCode::vc => !self.cpu.flags.v,
            CondCode::al => true,
        }
    }

    /// Runs the given instruction.
    ///
    /// The instruction's condition code is checked and if it is not met, execution is skipped.
    /// Otherwise, the instruction is executed and the emulator state is updated appropriately.
    pub(super) fn execute(&mut self, instr: Instr) -> EmuResult<EmuState> {
        if !self.is_cond_met(instr.cc) {
            return Ok(EmuState::Running);
        }

        match instr.op {
            Op::DataAlu { op, s, rd, rn, op2 } => self.execute_alu_op(op, s, rd, rn, op2),
            Op::DataMov { op, s, rd, op2 } => self.execute_mov_op(op, s, rd, op2),
            Op::DataCmp { op, rn, op2 } => self.execute_cmp_op(op, rn, op2),
            Op::Mul { s, rd, rm, rs } => self.execute_mul_op(s, rd, rm, rs)?,
            Op::Mla { s, rd, rm, rs, rn } => self.execute_mla_op(s, rd, rm, rs, rn)?,
            Op::Mem { op, rd, addr } => self.execute_memory_op(op, rd, addr)?,
            Op::Block {
                op,
                mode,
                rn,
                reg_list,
                write_back,
            } => self.execute_block_op(op, mode, rn, reg_list, write_back)?,
            Op::Branch { link, target } => self.execute_branch_op(target, link)?,
            Op::Swi { value } => return self.execute_swi(value),
        }

        Ok(EmuState::Running)
    }

    fn execute_alu_op(&mut self, op: DataAluOp, s: bool, rd: Reg, rn: Reg, op2: Operand) {
        let x = self.cpu.get_reg(rn, 4);
        let (y, shifter_carry) = self.resolve_operand(op2);

        let alu::AluOut {
            result,
            carry,
            overflow,
        } = alu::execute(op, x, y, shifter_carry);
        self.cpu.set_reg(rd, result);

        if s {
            self.cpu.flags.n = (result as i32) < 0;
            self.cpu.flags.z = result == 0;
            self.cpu.flags.c = carry;
            if let Some(overflow) = overflow {
                self.cpu.flags.v = overflow;
            }
        }
    }

    fn execute_mov_op(&mut self, op: DataMovOp, s: bool, rd: Reg, op2: Operand) {
        let (mut value, shifter_carry) = self.resolve_operand(op2);
        if op == DataMovOp::mvn {
            value = !value;
        }

        self.cpu.set_reg(rd, value);

        if s {
            self.cpu.flags.n = (value as i32) < 0;
            self.cpu.flags.z = value == 0;
            self.cpu.flags.c = shifter_carry;
        }
    }

    fn execute_cmp_op(&mut self, op: DataCmpOp, rn: Reg, op2: Operand) {
        let x = self.cpu.get_reg(rn, 4);
        let (y, shifter_carry) = self.resolve_operand(op2);

        let alu::AluOut {
            result,
            carry,
            overflow,
        } = match op {
            DataCmpOp::cmp => alu::execute(DataAluOp::sub, x, y, shifter_carry),
            DataCmpOp::cmn => alu::execute(DataAluOp::add, x, y, shifter_carry),
            DataCmpOp::tst => alu::execute(DataAluOp::and, x, y, shifter_carry),
            DataCmpOp::teq => alu::execute(DataAluOp::eor, x, y, shifter_carry),
        };

        self.cpu.flags.n = (result as i32) < 0;
        self.cpu.flags.z = result == 0;
        self.cpu.flags.c = carry;
        if let Some(overflow) = overflow {
            self.cpu.flags.v = overflow;
        }
    }

    fn execute_mul_op(&mut self, s: bool, rd: Reg, rm: Reg, rs: Reg) -> EmuResult<()> {
        if rd == rm {
            return Err(EmuError::InvalidParams {
                reason: String::from("Rd must not be the same as Rm"),
            });
        }

        if rd == Reg::r15 || rm == Reg::r15 || rs == Reg::r15 {
            return Err(EmuError::InvalidParams {
                reason: String::from("R15 is not a valid argument to MUL"),
            });
        }

        let x = self.cpu.get_reg(rm, 4);
        let y = self.cpu.get_reg(rs, 4);
        let (prod, _) = x.overflowing_mul(y);
        self.cpu.set_reg(rd, prod);

        if s {
            self.cpu.flags.n = (prod as i32) < 0;
            self.cpu.flags.z = prod == 0;
        }

        Ok(())
    }

    fn execute_mla_op(&mut self, s: bool, rd: Reg, rm: Reg, rs: Reg, rn: Reg) -> EmuResult<()> {
        if rd == rm {
            return Err(EmuError::InvalidParams {
                reason: String::from("Rd must not be the same as Rm"),
            });
        }

        if rd == Reg::r15 || rm == Reg::r15 || rs == Reg::r15 || rn == Reg::r15 {
            return Err(EmuError::InvalidParams {
                reason: String::from("R15 is not a valid argument to MLA"),
            });
        }
        let x = self.cpu.get_reg(rm, 4);
        let y = self.cpu.get_reg(rs, 4);
        let (prod, _) = x.overflowing_mul(y);
        let (sum, _) = prod.overflowing_add(self.cpu.get_reg(rn, 4));

        self.cpu.set_reg(rd, sum);

        if s {
            self.cpu.flags.n = (sum as i32) < 0;
            self.cpu.flags.z = sum == 0;
        }

        Ok(())
    }

    fn resolve_address(&mut self, addr: Address) -> EmuResult<u32> {
        match addr {
            Address::Label(_) => Err(EmuError::Internal(String::from(
                "emulator does not support labels as addresses",
            ))),
            Address::Imm { rn, offset, add } => {
                let base = self.cpu.get_reg(rn, 4);
                let (off, _) = self.resolve_operand(offset);
                if add {
                    Ok(base.wrapping_add(off))
                } else {
                    Ok(base.wrapping_sub(off))
                }
            }
            Address::PreIndex { rn, offset, add } => {
                let base = self.cpu.get_reg(rn, 4);
                let (off, _) = self.resolve_operand(offset);
                let resolved = if add {
                    base.wrapping_add(off)
                } else {
                    base.wrapping_sub(off)
                };
                self.cpu.set_reg(rn, resolved);
                Ok(resolved)
            }
            Address::PostIndex { rn, offset, add } => {
                let base = self.cpu.get_reg(rn, 4);
                let (off, _) = self.resolve_operand(offset);
                self.cpu.set_reg(
                    rn,
                    if add {
                        base.wrapping_add(off)
                    } else {
                        base.wrapping_sub(off)
                    },
                );
                Ok(base)
            }
        }
    }

    fn execute_memory_op(&mut self, op: MemOp, rd: Reg, addr: Address) -> EmuResult<()> {
        let addr = self.resolve_address(addr)?;
        match op {
            MemOp::ldr => {
                let word_offset = addr % 4;
                let (word, _) = shifter::ror(
                    self.memory.read_word(addr - word_offset)?,
                    8 * word_offset as u8,
                    false,
                );
                self.cpu.set_reg(rd, word);
            }
            MemOp::ldrb => {
                let x = self.memory.read_byte(addr)?;
                self.cpu.set_reg(rd, x as u32);
            }
            MemOp::str => {
                let x = self.cpu.get_reg(rd, 8);
                self.memory.write_word(addr, x)?;
            }
            MemOp::strb => {
                let x = self.cpu.get_reg(rd, 8);
                self.memory.write_byte(addr, x as u8)?;
            }
        };
        Ok(())
    }

    fn memory_wrapped_add(&self, lhs: u32, rhs: u32) -> EmuResult<u32> {
        let (sum, overflow) = lhs.overflowing_add(rhs);
        if overflow || sum >= self.memory.memsize() {
            return Err(EmuError::AddrOutOfRange {
                addr: sum,
                memsize: self.memory.memsize(),
            });
        }
        Ok(sum)
    }

    fn memory_wrapped_sub(&self, lhs: u32, rhs: u32) -> EmuResult<u32> {
        let (diff, overflow) = lhs.overflowing_sub(rhs);
        if overflow || diff >= self.memory.memsize() {
            return Err(EmuError::AddrOutOfRange {
                addr: diff,
                memsize: self.memory.memsize(),
            });
        }
        Ok(diff)
    }

    fn execute_block_op(
        &mut self,
        op: BlockOp,
        mode: BlockMode,
        rn: Reg,
        mut reg_list: Vec<Reg>,
        write_back: bool,
    ) -> EmuResult<()> {
        if reg_list.is_empty() {
            return Err(EmuError::InvalidParams {
                reason: String::from("register list cannot be empty in block transfer"),
            });
        }
        if rn == Reg::r15 {
            return Err(EmuError::InvalidParams {
                reason: String::from("R15 is not a valid base for LDM/STM"),
            });
        }

        reg_list.sort();
        if (op == BlockOp::ldm && (mode == BlockMode::ea || mode == BlockMode::fa))
            || (op == BlockOp::stm && (mode == BlockMode::fd || mode == BlockMode::ed))
        {
            reg_list.reverse();
        }

        let mut addr = self.cpu.get_reg(rn, 4);
        for r in reg_list {
            match (op, mode) {
                (BlockOp::ldm, BlockMode::ed) => {
                    addr = self.memory_wrapped_add(addr, 4)?;
                    let val = self.memory.read_word(addr)?;
                    self.cpu.set_reg(r, val);
                }
                (BlockOp::ldm, BlockMode::fd) => {
                    let val = self.memory.read_word(addr)?;
                    addr = self.memory_wrapped_add(addr, 4)?;
                    self.cpu.set_reg(r, val);
                }
                (BlockOp::ldm, BlockMode::ea) => {
                    addr = self.memory_wrapped_sub(addr, 4)?;
                    addr -= 4;
                    let val = self.memory.read_word(addr)?;
                    self.cpu.set_reg(r, val);
                }
                (BlockOp::ldm, BlockMode::fa) => {
                    let val = self.memory.read_word(addr)?;
                    addr = self.memory_wrapped_sub(addr, 4)?;
                    self.cpu.set_reg(r, val);
                }
                (BlockOp::stm, BlockMode::fa) => {
                    let val = self.cpu.get_reg(r, 8);
                    addr = self.memory_wrapped_add(addr, 4)?;
                    self.memory.write_word(addr, val)?;
                }
                (BlockOp::stm, BlockMode::ea) => {
                    let val = self.cpu.get_reg(r, 8);
                    self.memory.write_word(addr, val)?;
                    addr = self.memory_wrapped_add(addr, 4)?;
                }
                (BlockOp::stm, BlockMode::fd) => {
                    let val = self.cpu.get_reg(r, 8);
                    addr = self.memory_wrapped_sub(addr, 4)?;
                    self.memory.write_word(addr, val)?;
                }
                (BlockOp::stm, BlockMode::ed) => {
                    let val = self.cpu.get_reg(r, 8);
                    self.memory.write_word(addr, val)?;
                    addr = self.memory_wrapped_sub(addr, 4)?;
                }
            }

            if write_back {
                self.cpu.set_reg(rn, addr);
            }
        }
        Ok(())
    }

    fn execute_branch_op(&mut self, target: BranchTarget, link: bool) -> EmuResult<()> {
        let BranchTarget::Offset(offset) = target else {
            return Err(EmuError::Internal(String::from(
                "label target for branch should not reach emulator",
            )));
        };
        let old_pc = self.cpu.get_reg(Reg::pc, 4);
        if link {
            self.cpu.set_reg(Reg::lr, self.cpu.get_reg(Reg::pc, 0));
        }
        self.cpu
            .set_reg(Reg::pc, old_pc.overflowing_add_signed(offset).0);
        Ok(())
    }

    fn execute_swi(&mut self, code: u32) -> EmuResult<EmuState> {
        match code {
            0 => {
                let c = self.cpu.get_reg(Reg::r0, 0) as u8 as char;
                Ok(EmuState::AwaitingStrOutput(c.to_string()))
            }
            1 => Ok(EmuState::AwaitingInput),
            2 => Ok(EmuState::Terminated),
            3 => {
                let mut buf = Vec::new();
                let mut addr = self.cpu.get_reg(Reg::r0, 0);
                loop {
                    let b = self.memory.read_byte(addr)?;
                    if b == 0 {
                        break;
                    }
                    buf.push(b);
                    addr += 1;
                }
                match String::from_utf8(buf) {
                    Err(_) => Err(EmuError::InvalidParams {
                        reason: String::from("bytes did not form a valid utf-8 string"),
                    }),
                    Ok(s) => Ok(EmuState::AwaitingStrOutput(s)),
                }
            }
            4 => {
                let n = self.cpu.get_reg(Reg::r0, 0);
                Ok(EmuState::AwaitingNumOutput(n as i32))
            }
            _ => Err(EmuError::InvalidSwi { code }),
        }
    }
}
