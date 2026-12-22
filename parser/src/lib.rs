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
mod directives;
mod lexer;
mod macros;
mod mnemonics;

use crate::{directives::*, lexer::*, mnemonics::*};
use atoms::*;
use chumsky::{input::ValueInput, prelude::*};
use common::{asm_errors::*, *};
use mnemonics::{mnemonic, mnemonic_of_shape};
use std::collections::BTreeMap;

pub type Err<'src> = extra::Err<Rich<'src, AsmToken<'src>>>;

type LineIndex = BTreeMap<usize, i32>;
/// Returns the line on which the given character position sits.
///
/// Return value is a pair of the position of the first character on the line, and
/// the line number.
fn get_line(pos: usize, index: &LineIndex) -> (usize, i32) {
    let (mut start, mut no) = (0, 1);
    for (line_start, line_no) in index {
        if pos <= *line_start {
            break;
        }
        start = *line_start;
        no = *line_no;
    }
    (start, no)
}

/// Attempt to parse the provided input as an entire assembly program.
pub fn parse_program(program_text: &str) -> SpannedAsmResult<Vec<common::Spanned<ParsedItem>>> {
    // maps char number to line number
    let mut line_starts = BTreeMap::new();
    let mut current_line = 1;
    line_starts.insert(0, 1);
    for (i, c) in program_text.char_indices() {
        if c == '\n' {
            current_line += 1;
            line_starts.insert(i + 1, current_line);
        }
    }

    let eoi = (program_text.len()..program_text.len()).into();
    let tokens = lexer::lex(program_text);
    let input = tokens.as_slice().map(eoi, |tok| (&tok.inner, &tok.span));

    let asm = assembly_file().parse(input).into_result().map_err(|es| {
        let errors = es
            .into_iter()
            .map(|e| {
                let (start, line_no) = get_line(e.span().start, &line_starts);
                format!(
                    "line {line_no}, col {}: {}",
                    e.span().start - start + 1,
                    e.reason()
                )
            })
            .collect::<Vec<_>>();
        common::Spanned {
            span: (0, 0),
            inner: AsmErr::ParseErrors { errors },
        }
    })?;

    Ok(asm
        .into_iter()
        .map(|it| common::Spanned {
            span: (it.span.start() as u32, it.span.end() as u32),
            inner: it.inner,
        })
        .collect())
}

asm_parser!(block_params -> Vec<Reg> {
   reg_range().or(reg().map(|r| vec![r]))
       .separated_by(just(AsmToken::Comma))
       .at_least(1)
       .collect()
       .map(|params: Vec<Vec<Reg>>| params.concat())
       .delimited_by(just(AsmToken::LBrace), just(AsmToken::RBrace))
});

asm_parser!(alu_instr -> Instr {
    mnemonic_of_shape(Shape::Alu)
        .then(reg())
        .then_ignore(comma())
        .then(reg())
        .then_ignore(comma())
        .then(operand())
        .try_map(|(((m, rd), rn), op2), span| match m.op {
            Opcode::Alu(op) => Ok(Instr { cc: m.cond, op: Op::DataAlu { op, s: m.s, rd, rn, op2 } }),
            _ => Err(Rich::custom(span, "invalid arguments (expected Rd, Rn, Op2)"))
        })
});

asm_parser!(mov_instr -> Instr {
    mnemonic_of_shape(Shape::Mov)
        .then(reg())
        .then_ignore(comma())
        .then(operand())
        .try_map(|((m, rd), op2), span| match m.op {
            Opcode::Mov(op) => Ok(Instr { cc: m.cond, op: Op::DataMov { op, s: m.s, rd, op2 } }),
            _ => Err(Rich::custom(span, "invalid arguments (expected Rd, Op2)"))
        } )
});

asm_parser!(cmp_instr -> Instr {
    mnemonic_of_shape(Shape::Cmp)
        .then(reg())
        .then_ignore(comma())
        .then(operand())
        .try_map(|((m, rn), op2), span| match m.op {
            Opcode::Cmp(op) => Ok(Instr { cc: m.cond, op: Op::DataCmp { op, rn, op2 }}),
            _ => Err(Rich::custom(span, "invalid arguments (expected Rn, Op2)"))
        })
});

asm_parser!(mul_instr -> Instr {
    mnemonic_of_shape(Shape::Mul)
        .then(reg())
        .then_ignore(comma())
        .then(reg())
        .then_ignore(comma())
        .then(reg())
        .map(|(((m, rd), rm), rs)| Instr { cc: m.cond, op: Op::Mul { s: m.s, rd, rm, rs }})
});

asm_parser!(mla_instr -> Instr {
    mnemonic_of_shape(Shape::Mla)
        .then(reg())
        .then_ignore(comma())
        .then(reg())
        .then_ignore(comma())
        .then(reg())
        .then_ignore(comma())
        .then(reg())
        .map(|((((m, rd), rm), rs), rn)| Instr { cc: m.cond, op: Op::Mla { s: m.s, rd, rm, rs, rn}})
});

asm_parser!(mem_instr -> Instr {
    mnemonic_of_shape(Shape::Mem)
        .then(reg())
        .then_ignore(comma())
        .then(address())
        .try_map(|((m, rd), addr), span| match m.op {
            Opcode::Mem(op) => Ok(Instr { cc: m.cond, op: Op::Mem { op, rd, addr } }),
            _ => Err(Rich::custom(span, "badly formed opcode"))
        })
});

asm_parser!(branch_instr -> Instr {
    mnemonic_of_shape(Shape::Branch)
        .then(select!{ AsmToken::Ident(txt) => String::from(txt)})
        .try_map(|(m, lbl), span| match m.op {
            Opcode::Branch(link) => Ok(Instr { cc: m.cond, op: Op::Branch { link, target: BranchTarget::Label(lbl) }}),
            _ => Err(Rich::custom(span, "did not get a branch op"))
        })
});

asm_parser!(block_instr -> Instr {
    mnemonic_of_shape(Shape::Block)
        .then(reg())
        .then(just(AsmToken::Exlamation).or_not())
        .then_ignore(comma())
        .then(block_params())
        .try_map(|(((m, rn), write_back), reg_list), span| {
            match m.op {
                Opcode::Block(op, mode) =>
                    Ok(Instr{ cc: m.cond, op: Op::Block { op, mode, rn, reg_list, write_back: write_back.is_some()}}),
                _ => Err(Rich::custom(span, "did not get a block transfer op"))
            }
        })
});

asm_parser!(swi_instr -> Instr {
    mnemonic_of_shape(Shape::Swi)
        .then(select! { AsmToken::Number(n) => n })
        .map(|(m, n)| Instr { cc: m.cond, op: Op::Swi { value: n }})
});

asm_parser!(pub instr -> chumsky::prelude::Spanned<ParsedItem> {
    mnemonic().rewind()
        .ignore_then(
            choice((
                alu_instr(),
                mov_instr(),
                cmp_instr(),
                mul_instr(),
                mla_instr(),
                mem_instr(),
                branch_instr(),
                block_instr(),
                swi_instr()
            ))
        )
        .then_ignore(just(AsmToken::Newline).repeated().at_least(1))
        .map(ParsedItem::Instr)
        .spanned()
});

asm_parser!(newlines -> () {
    just(AsmToken::Newline).repeated().ignored()
});

asm_parser!(pub directive -> chumsky::prelude::Spanned<ParsedItem> {
    choice((defb(), defw(), defs(), align(), entry(), origin()))
        .then_ignore(just(AsmToken::Newline))
        .then_ignore(newlines())
        .map(ParsedItem::Directive).spanned()
});

asm_parser!(pub label_decl -> chumsky::prelude::Spanned<ParsedItem> {
    select! { AsmToken::Ident(lbl) => lbl }
        .from_str()
        .unwrapped()
        .then_ignore(just(AsmToken::Colon))
        .then_ignore(newlines())
        .map(ParsedItem::Label)
        .spanned()
});

asm_parser!(pub assembly_file -> Vec<chumsky::prelude::Spanned<ParsedItem>> {
    let file_elem = choice((directive(), instr(), label_decl()));
    newlines()
        .ignore_then(file_elem.repeated().at_least(1).collect::<Vec<_>>())
        .then_ignore(newlines())
        .then_ignore(end())
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;

    #[test]
    fn test_alu_instr() {
        let text = "add r0, r1, #5\n";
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
                op2: Operand::Imm(5, false),
            },
        };
        match result {
            Err(e) => panic!("{:?}", e),
            Ok(actual) => assert_eq!(ParsedItem::Instr(expected), *actual),
        }
    }

    #[test]
    fn test_mov_instr() {
        let text = "movne fp, r0, lsl #1\n";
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
            Ok(actual) => assert_eq!(ParsedItem::Instr(expected), *actual),
        }
    }

    #[test]
    fn test_block_instr() {
        let text = "stmfd sp!, {r0-r2, lr}\n";
        let eoi = (text.len()..text.len()).into();

        let tokens = lexer::lex(text);
        let input = tokens.as_slice().map(eoi, |tok| (&tok.inner, &tok.span));

        let result = instr().parse(input).into_result();
        let expected = Instr {
            cc: CondCode::al,
            op: Op::Block {
                op: BlockOp::stm,
                mode: BlockMode::fd,
                rn: Reg::r13,
                reg_list: vec![Reg::r0, Reg::r1, Reg::r2, Reg::r14],
                write_back: true,
            },
        };

        match result {
            Err(e) => panic!("{:?}", e),
            Ok(actual) => assert_eq!(ParsedItem::Instr(expected), *actual),
        }
    }
}
