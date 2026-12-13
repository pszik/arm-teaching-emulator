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

use crate::{asm_parser, lexer::AsmToken, parser::Err};
use chumsky::{input::ValueInput, prelude::*};
use common::{CondCode, DataAluOp, DataMovOp, Reg};

asm_parser!(pub imm -> u32 {
    just(AsmToken::Hash).ignore_then(select! {AsmToken::Number(n)=>n})
});

asm_parser!(pub reg -> Reg {
    select! {
        AsmToken::Ident("r0") => Reg::r0,
        AsmToken::Ident("r1") => Reg::r1,
        AsmToken::Ident("r2") => Reg::r2,
        AsmToken::Ident("r3") => Reg::r3,
        AsmToken::Ident("r4") => Reg::r4,
        AsmToken::Ident("r5") => Reg::r5,
        AsmToken::Ident("r6") => Reg::r6,
        AsmToken::Ident("r7") => Reg::r7,
        AsmToken::Ident("r8") => Reg::r8,
        AsmToken::Ident("r9") => Reg::r9,
        AsmToken::Ident("r10") => Reg::r10,
        AsmToken::Ident("r11") => Reg::r11,
        AsmToken::Ident("r12") => Reg::r12,
        AsmToken::Ident("r13") => Reg::r13,
        AsmToken::Ident("r14") => Reg::r14,
        AsmToken::Ident("r15") => Reg::r15,
        AsmToken::Ident("fp") => Reg::fp,
        AsmToken::Ident("sp") => Reg::sp,
        AsmToken::Ident("lr") => Reg::lr,
        AsmToken::Ident("pc") => Reg::pc,
    }
});

asm_parser!(pub s -> bool{
    choice((just(AsmToken::Ident("s")).to(true), empty().to(false)))
});

asm_parser!(pub cc -> CondCode {
    select! {
        AsmToken::Ident("eq") => CondCode::eq,
        AsmToken::Ident("ne") => CondCode::ne,
        AsmToken::Ident("ge") => CondCode::ge,
        AsmToken::Ident("gt") => CondCode::gt,
        AsmToken::Ident("lt") => CondCode::lt,
        AsmToken::Ident("le") => CondCode::le,
        AsmToken::Ident("hi") => CondCode::hi,
        AsmToken::Ident("ls") => CondCode::ls,
        AsmToken::Ident("cs") => CondCode::cs,
        AsmToken::Ident("hs") => CondCode::hs,
        AsmToken::Ident("cc") => CondCode::cc,
        AsmToken::Ident("lo") => CondCode::lo,
        AsmToken::Ident("mi") => CondCode::mi,
        AsmToken::Ident("pl") => CondCode::pl,
        AsmToken::Ident("vs") => CondCode::vs,
        AsmToken::Ident("vc") => CondCode::vc,
        AsmToken::Ident("al") => CondCode::al,
    }
    .or(empty().to(CondCode::al))
});

asm_parser!(pub alu_op -> DataAluOp {
    select! {
        AsmToken::Ident("add") => DataAluOp::add,
        AsmToken::Ident("sub") => DataAluOp::sub,
        AsmToken::Ident("rsb") => DataAluOp::rsb,
        AsmToken::Ident("and") => DataAluOp::and,
        AsmToken::Ident("orr") => DataAluOp::orr,
        AsmToken::Ident("eor") => DataAluOp::eor,
        AsmToken::Ident("bic") => DataAluOp::bic,
    }
});

asm_parser!(pub mov_op -> DataMovOp {
    choice((
        just(AsmToken::Ident("mov")).to(DataMovOp::mov),
        just(AsmToken::Ident("mvn")).to(DataMovOp::mvn),
    ))
});
