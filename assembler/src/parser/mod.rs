//! Provides funtions to parse assembly files.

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

mod atoms;

use crate::{asm_parser, lexer::*};
use atoms::*;
use chumsky::{input::ValueInput, prelude::*};
use common::*;

pub type Err<'src> = extra::Err<Rich<'src, AsmToken<'src>>>;

asm_parser!(pub shift_size -> ShiftSize {
    choice((
        imm().map(|n| ShiftSize::Imm(n as u8)),
        reg().map(ShiftSize::Reg),
    ))

});

asm_parser!(pub shift -> Shift {
    choice((
        just(AsmToken::Ident("lsl"))
            .ignore_then(shift_size())
            .map(Shift::lsl),
        just(AsmToken::Ident("lsr"))
            .ignore_then(shift_size())
            .map(Shift::lsr),
        just(AsmToken::Ident("asr"))
            .ignore_then(shift_size())
            .map(Shift::asr),
        just(AsmToken::Ident("ror"))
            .ignore_then(shift_size())
            .map(Shift::ror),
    ))
});

asm_parser!(pub operand -> Operand {
    choice((
        imm().map(Operand::Imm),
        reg().map(Operand::Reg),
        reg().then(shift()).map(|(r, s)| Operand::RegShift(r, s)),
    ))
});

asm_parser!(pub alu_instr -> Instr {
    alu_op()
        .then(s())
        .then(cc())
        .then(reg())
        .then_ignore(just(AsmToken::Comma))
        .then(reg())
        .then_ignore(just(AsmToken::Comma))
        .then(operand())
        .map(|(((((op, s), cond), rd), rn), op2)| Instr {
            cc: cond,
            op: Op::DataAlu { op, s, rd, rn, op2 },
        })
});

asm_parser!(pub mov_instr -> Instr {
    mov_op()
        .then(s())
        .then(cc())
        .then(reg())
        .then_ignore(just(AsmToken::Comma))
        .then(operand())
        .map(|((((op, s), cond), rd), op2)| Instr {
            cc: cond,
            op: Op::DataMov { op, s, rd, op2 },
        })
});

asm_parser!(pub instr -> Instr {
    choice((alu_instr(), mov_instr()))
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;

    #[test]
    fn test_alu_instr() {
        let text = "add r0, r1, #5";
        let eoi = (text.len()..text.len()).into();

        let tokens = lexer::lex(text);
        let input = tokens.as_slice().map(eoi, |tok| (&tok.inner, &tok.span));

        let result = instr().parse(input).into_result();
        let expected = Instr {
            cc: CondCode::al,
            op: Op::DataAlu {
                op: DataAluOp::add,
                s: false,
                rd: Reg::r0,
                rn: Reg::r1,
                op2: Operand::Imm(5),
            },
        };
        match result {
            Err(e) => panic!("{:?}", e),
            Ok(actual) => assert_eq!(expected, actual),
        }
    }

    #[test]
    fn test_mov_instr() {
        let text = "movne fp, r0, lsl #1";
        let eoi = (text.len()..text.len()).into();

        let tokens = lexer::lex(text);
        let input = tokens.as_slice().map(eoi, |tok| (&tok.inner, &tok.span));

        let result = instr().parse(input).into_result();
        let expected = Instr {
            cc: CondCode::ne,
            op: Op::DataMov {
                op: DataMovOp::mov,
                s: false,
                rd: Reg::fp,
                op2: Operand::RegShift(Reg::r0, Shift::lsl(ShiftSize::Imm(1))),
            },
        };
        match result {
            Err(e) => panic!("{:?}", e),
            Ok(actual) => assert_eq!(expected, actual),
        }
    }
}
