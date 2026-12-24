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
    Err, asm_parser,
    atoms::*,
    lexer::AsmToken,
    mnemonics::{Opcode, Shape, mnemonic_of_shape},
};
use chumsky::{input::ValueInput, prelude::*};
use common::{CondCode, PseudoInstr, PseudoOp};

asm_parser!(pub nop -> PseudoInstr {
    just(AsmToken::Ident("nop")).to(PseudoInstr { cc: CondCode::al, op: PseudoOp::Nop})
});

asm_parser!(pub load_const -> PseudoInstr {
    mnemonic_of_shape(Shape::Mem)
        .filter(|m| m.op == Opcode::Mem(common::MemOp::ldr))
        .then(reg())
        .then_ignore(comma())
        .then_ignore(just(AsmToken::Equals))
        .then(select! {AsmToken::Number(n) => n})
        .map(|((m, rd), n)| PseudoInstr { cc: m.cond, op: PseudoOp::LoadConst{rd, value: n} })
});

asm_parser!(pub load_label -> PseudoInstr {
    mnemonic_of_shape(Shape::Mem)
        .filter(|m| m.op == Opcode::Mem(common::MemOp::ldr))
        .then(reg())
        .then_ignore(comma())
        .then_ignore(just(AsmToken::Equals))
        .then(select! {AsmToken::Ident(lbl) => String::from(lbl)})
        .map(|((m, rd), label)| PseudoInstr { cc: m.cond, op: PseudoOp::LoadLabel{rd, label} })
});
