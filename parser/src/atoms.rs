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

use crate::{Err, asm_parser, lexer::AsmToken};
use chumsky::{input::ValueInput, prelude::*};
use common::Reg;

asm_parser!(pub comma -> () {
    just(AsmToken::Comma).ignored()
});

asm_parser!(pub imm -> u32 {
    just(AsmToken::Hash).ignore_then(select! {AsmToken::Number(n)=>n})
});

asm_parser!(pub neg_imm -> (bool, u32) {
    just(AsmToken::Hash)
        .ignore_then(just(AsmToken::Minus).or_not().map(|sign| sign.is_none()))
        .then(select!{AsmToken::Number(n) => n})
});

asm_parser!(pub reg -> Reg {
    select! { AsmToken::Ident(r) => r }.try_map(|r, span| match r {
        "r0" => Ok(Reg::r0),
        "r1" => Ok(Reg::r1),
        "r2" => Ok(Reg::r2),
        "r3" => Ok(Reg::r3),
        "r4" => Ok(Reg::r4),
        "r5" => Ok(Reg::r5),
        "r6" => Ok(Reg::r6),
        "r7" => Ok(Reg::r7),
        "r8" => Ok(Reg::r8),
        "r9" => Ok(Reg::r9),
        "r10" => Ok(Reg::r10),
        "r11" => Ok(Reg::r11),
        "r12" => Ok(Reg::r12),
        "r13" => Ok(Reg::r13),
        "r14" => Ok(Reg::r14),
        "r15" => Ok(Reg::r15),
        "fp" => Ok(Reg::fp),
        "sp" => Ok(Reg::sp),
        "lr" => Ok(Reg::lr),
        "pc" => Ok(Reg::pc),
        _ => Err(Rich::custom(span, format!("'{r}' is not a valid register name")))
    })
});

asm_parser!(pub neg_reg -> (bool, Reg) {
    just(AsmToken::Minus).or_not().map(|sign| sign.is_none()).then(reg())
});
