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

use crate::{
    Err, Opcode, asm_parser, atoms::*, lexer::AsmToken, mnemonic_of_shape, mnemonics::Shape,
};
use chumsky::{input::ValueInput, prelude::*};
use common::{MemOp, PseudoInstr};

asm_parser!(pub load_const -> PseudoInstr {
    mnemonic_of_shape(Shape::Mem)
        .then(reg())
        .then_ignore(comma())
        .then_ignore(just(AsmToken::Equals))
        .then(select!{ AsmToken::Number(n) => n})
        .try_map(|((m, rd), n), span| match m.op {
            Opcode::Mem(MemOp::ldr) => Ok(PseudoInstr::LoadConst{cc: m.cond, rd, value: n}),
            _ => Err(Rich::custom(span, "=constant values can only be used with LDR"))
        })
});

asm_parser!(pub load_label -> PseudoInstr {
    mnemonic_of_shape(Shape::Mem)
        .then(reg())
        .then_ignore(comma())
        .then_ignore(just(AsmToken::Equals))
        .then(select!{ AsmToken::Ident(lbl) => String::from(lbl)})
        .try_map(|((m, rd), label), span| match m.op {
            Opcode::Mem(MemOp::ldr) => Ok(PseudoInstr::LoadLabel{cc: m.cond, rd, label}),
            _ => Err(Rich::custom(span, "=label can only be used with LDR"))
        })
});

asm_parser!(pub nop -> PseudoInstr {
    just(AsmToken::Ident("nop")).to(PseudoInstr::Nop)
});
