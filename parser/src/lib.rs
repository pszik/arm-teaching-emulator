pub mod atoms;
pub mod lexer;

use crate::{atoms::*, lexer::AsmToken};
use chumsky::{input::ValueInput, prelude::*};
use common::*;

type Err<'src> = extra::Err<Rich<'src, AsmToken<'src>>>;

fn shift_size<'src, I>() -> impl Parser<'src, I, ShiftSize, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
    choice((
        imm().map(|n| ShiftSize::Imm(n as u8)),
        reg().map(ShiftSize::Reg),
    ))
}

fn shift<'src, I>() -> impl Parser<'src, I, Shift, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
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
}

fn operand<'src, I>() -> impl Parser<'src, I, Operand, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
    choice((
        imm().map(Operand::Imm),
        reg().map(Operand::Reg),
        reg().then(shift()).map(|(r, s)| Operand::RegShift(r, s)),
    ))
}

pub fn alu_instr<'src, I>() -> impl Parser<'src, I, Instr, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
    alu_op()
        .then(s())
        .then(cc())
        .then(reg())
        .then_ignore(just(AsmToken::Comma))
        .then(reg())
        .then_ignore(just(AsmToken::Comma))
        .then(operand())
        .map(|(((((op, s), cond), rd), rn), op2)| {
            let operation = Op::DataAlu { op, s, rd, rn, op2 };
            Instr {
                cc: cond,
                op: operation,
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alu_instr() {
        let text = "add r0, r1, #5";
        let eoi = (text.len()..text.len()).into();

        let tokens = lexer::lex(text);
        let input = tokens.as_slice().map(eoi, |tok| (&tok.inner, &tok.span));

        let result = alu_instr().parse(input).into_result();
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
}
