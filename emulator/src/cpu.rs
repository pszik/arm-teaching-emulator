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

pub mod alu;
pub mod shifter;

use alu::AluOut;
use common::*;

#[derive(Debug, Copy, Clone, Default)]
pub struct Flags {
    pub n: bool,
    pub z: bool,
    pub c: bool,
    pub v: bool,
}

/// The CPU manages the state of the processor.
#[derive(Debug, Copy, Clone, Default)]
pub struct Cpu {
    pub registers: [u32; 16],
    pub flags: Flags,
}

impl Cpu {
    /// Returns the current value of the specified register.
    #[inline]
    pub fn get_reg(&self, r: Reg) -> u32 {
        self.registers[r as usize]
    }

    /// Sets the value of the specified register.
    #[inline]
    pub fn set_reg(&mut self, r: Reg, value: u32) {
        self.registers[r as usize] = value
    }

    fn resolve_operand(&mut self, op: Operand) -> u32 {
        match op {
            Operand::Imm(n) => n,
            Operand::Reg(r) => self.get_reg(r),
            Operand::RegShift(r, sh) => {
                let base = self.get_reg(r);
                let (result, carry_out) = match sh {
                    Shift::lsl(ShiftSize::Imm(size)) => shifter::lsl(base, size),
                    Shift::lsl(ShiftSize::Reg(r)) => shifter::lsl(base, self.get_reg(r) as u8),
                    Shift::lsr(ShiftSize::Imm(size)) => shifter::lsr(base, size),
                    Shift::lsr(ShiftSize::Reg(r)) => shifter::lsr(base, self.get_reg(r) as u8),
                    Shift::asr(ShiftSize::Imm(size)) => shifter::asr(base, size),
                    Shift::asr(ShiftSize::Reg(r)) => shifter::asr(base, self.get_reg(r) as u8),
                    Shift::ror(ShiftSize::Imm(size)) => shifter::ror(base, size, self.flags.c),
                    Shift::ror(ShiftSize::Reg(r)) => {
                        shifter::ror(base, self.get_reg(r) as u8, self.flags.c)
                    }
                };
                self.flags.c = carry_out;
                result
            }
        }
    }

    fn is_cond_met(&self, cond: CondCode) -> bool {
        match cond {
            CondCode::eq => self.flags.z,
            CondCode::ne => !self.flags.z,
            CondCode::ge => self.flags.n == self.flags.v,
            CondCode::gt => (self.flags.n == self.flags.v) && !self.flags.z,
            CondCode::lt => self.flags.n != self.flags.v,
            CondCode::le => (self.flags.n != self.flags.v) || self.flags.z,
            CondCode::hi => self.flags.c && !self.flags.z,
            CondCode::ls => !self.flags.c || self.flags.z,
            CondCode::cs => self.flags.c,
            CondCode::cc => !self.flags.c,
            CondCode::mi => self.flags.n,
            CondCode::pl => !self.flags.n,
            CondCode::vs => self.flags.v,
            CondCode::vc => !self.flags.v,
            CondCode::al => true,
        }
    }

    /// Runs the given instruction.
    ///
    /// If the instruction has a condition code that is not [`CondCode::al`], the condition is
    /// checked and if it is not met, execution halts. Otherwise, the instruction is executed and
    /// registers are updated appropriately.
    pub fn execute(&mut self, instr: Instr) {
        if !self.is_cond_met(instr.cc) {
            return;
        }

        match instr.op {
            Op::DataAlu { op, s, rd, rn, op2 } => self.execute_alu_op(op, s, rd, rn, op2),
            Op::DataMov { op, s, rd, op2 } => self.execute_mov_op(op, s, rd, op2),
            Op::DataCmp { op, rn, op2 } => self.execute_cmp_op(op, rn, op2),
            Op::Branch { link, target } => self.execute_branch_op(target, link),
            _ => todo!(),
        }
    }

    fn execute_alu_op(&mut self, op: DataAluOp, s: bool, rd: Reg, rn: Reg, op2: Operand) {
        let x = self.registers[rn as usize];
        let y = self.resolve_operand(op2);
        let AluOut {
            result,
            carry,
            overflow,
        } = alu::execute(op, x, y, self.flags.c);
        self.registers[rd as usize] = result;

        if s {
            self.flags.n = (result as i32) < 0;
            self.flags.z = result == 0;
            self.flags.c = carry;
            if let Some(overflow) = overflow {
                self.flags.v = overflow;
            }
        }
    }

    fn execute_mov_op(&mut self, op: DataMovOp, s: bool, rd: Reg, op2: Operand) {
        let mut value = self.resolve_operand(op2);
        if op == DataMovOp::mvn {
            value = !value;
        }

        self.registers[rd as usize] = value;

        if s {
            self.flags.n = (value as i32) < 0;
            self.flags.z = value == 0;
            self.flags.c = false;
        }
    }

    fn execute_cmp_op(&mut self, op: DataCmpOp, rn: Reg, op2: Operand) {
        let x = self.registers[rn as usize];
        let y = self.resolve_operand(op2);
        let AluOut {
            result,
            carry,
            overflow,
        } = match op {
            DataCmpOp::cmp => alu::execute(DataAluOp::sub, x, y, false),
            DataCmpOp::cmn => alu::execute(DataAluOp::add, x, y, false),
            DataCmpOp::tst => alu::execute(DataAluOp::and, x, y, false),
            DataCmpOp::teq => alu::execute(DataAluOp::eor, x, y, false),
        };

        self.flags.n = (result as i32) < 0;
        self.flags.z = result == 0;
        self.flags.c = carry;
        if let Some(overflow) = overflow {
            self.flags.v = overflow;
        }
    }

    fn execute_branch_op(&mut self, target: u32, link: bool) {
        if link {
            self.registers[Reg::lr as usize] = self.registers[Reg::pc as usize];
        }
        let offset = (target as i32) << 2;
        let old_pc = self.registers[Reg::pc as usize];
        self.registers[Reg::pc as usize] = old_pc.overflowing_add_signed(offset).0;
    }
}
