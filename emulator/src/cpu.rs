mod alu;
mod shifter;

use alu::AluOut;
use common::{CondCode, DataAluOp, Instr, Op, Operand, Reg, Shift, ShiftSize};

#[derive(Debug, Copy, Clone, Default)]
pub struct Flags {
    pub n: bool,
    pub z: bool,
    pub c: bool,
    pub v: bool,
}

#[derive(Debug, Copy, Clone, Default)]
pub struct Cpu {
    pub registers: [u32; 16],
    pub flags: Flags,
}

impl Cpu {
    #[inline]
    pub fn get_reg(&self, r: Reg) -> u32 {
        self.registers[r as usize]
    }

    #[inline]
    pub fn set_reg(&mut self, r: Reg, value: u32) {
        self.registers[r as usize] = value
    }

    fn resolve_operand(&self, op: Operand) -> u32 {
        match op {
            Operand::Imm(n) => n,
            Operand::Reg(r) => self.registers[r as usize],
            Operand::RegShift(r, sh) => {
                let base = self.registers[r as usize];
                let (result, carry) = match sh {
                    Shift::lsl(ShiftSize::Imm(size)) => shifter::lsl(base, size, false),
                    Shift::lsl(ShiftSize::Reg(r)) => {
                        shifter::lsl(base, self.get_reg(r) as u8, false)
                    }
                    Shift::lsr(ShiftSize::Imm(size)) => shifter::lsr(base, size, false),
                    Shift::lsr(ShiftSize::Reg(r)) => {
                        shifter::lsr(base, self.get_reg(r) as u8, false)
                    }
                    _ => todo!("resolve asr and ror"),
                };
                result
            }
        }
    }

    fn is_cond_met(&self, cond: CondCode) -> bool {
        todo!()
    }

    pub fn execute(&mut self, instr: Instr) {
        if instr.cc.is_some_and(|cond| !self.is_cond_met(cond)) {
            return;
        }

        match instr.op {
            Op::DataAlu { op, s, rd, rn, op2 } => self.execute_alu(op, s, rd, rn, op2),
            _ => todo!(),
        }
    }

    fn execute_alu(&mut self, op: DataAluOp, s: bool, rd: Reg, rn: Reg, op2: Operand) {
        let x = self.registers[rn as usize];
        let y = self.resolve_operand(op2);
        let AluOut {
            result,
            carry,
            overflow,
        } = match op {
            DataAluOp::add => alu::arith_op(x, y, false),
            DataAluOp::sub => alu::arith_op(x, !y, false),
            DataAluOp::rsb => alu::arith_op(y, !x, false),
            DataAluOp::and => alu::logic_op(x & y, false),
            DataAluOp::orr => alu::logic_op(x | y, false),
            DataAluOp::eor => alu::logic_op(x ^ y, false),
            DataAluOp::bic => alu::logic_op(x & !y, false),
        };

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
}
