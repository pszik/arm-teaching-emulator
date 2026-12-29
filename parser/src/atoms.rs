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
use common::isa::*;

asm_parser!(pub comma -> () {
    just(AsmToken::Comma).ignored()
});

asm_parser!(pub imm -> u32 {
    let n = choice((
        select! { AsmToken::Number(n) => n },
        select! { AsmToken::Char(c) => c as u32 }
    ));
    just(AsmToken::Hash).ignore_then(n)
});

asm_parser!(pub neg_imm -> (bool, u32) {
    just(AsmToken::Hash)
        .ignore_then(just(AsmToken::Minus).or_not().map(|sign| sign.is_none()))
        .then(select!{AsmToken::Number(n) => n})
});

asm_parser!(pub reg -> Reg {
    select! { AsmToken::Ident(r) => r }
        .map(|r| r.to_ascii_lowercase())
        .try_map(|r, span| match r.as_str() {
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
        just(AsmToken::Ident("rrx")).to(Shift::rrx)
    ))
});

asm_parser!(pub operand -> Operand {
    choice((
        reg().then_ignore(comma()).then(shift()).map(|(r, s)| Operand::RegShift(r, s)),
        reg().map(Operand::Reg),
        imm().map(|n| Operand::Imm(n, None)),
    ))
});

asm_parser!(address_operand -> (bool, Operand) {
    let no_operand = empty().to((true, Operand::Imm(0, None)));
    let imm_operand = neg_imm().map(|(sign, n)| (sign, Operand::Imm(n, None)));
    let reg_operand = neg_reg().map(|(sign, r)| (sign, Operand::Reg(r)));
    let shift_operand =
        neg_reg().then_ignore(comma()).then(shift()).try_map(|((sign, r), sh), span| {
            if let ShiftSize::Reg(_) = sh.shift_size() {
                Err(Rich::custom(span, "shift by register not allowed in addresses"))
            } else {
                Ok((sign, Operand::RegShift(r, sh)))
            }
        });

    choice((shift_operand, reg_operand, imm_operand, no_operand))
});

asm_parser!(pub address -> Address {
    let no_index =
        just(AsmToken::LBracket)
        .ignore_then(reg())
        .then(comma().ignore_then(address_operand()).or_not())
        .then_ignore(just(AsmToken::RBracket))
        .map(|(rn, offset)| match offset {
            None => Address::Imm{ rn, offset: Operand::Imm(0, None), add: true },
            Some((add, offset)) => Address::Imm { rn, offset, add}
        });

    let pre_index =
        just(AsmToken::LBracket)
        .ignore_then(reg())
        .then(comma().ignore_then(address_operand()))
        .then_ignore(just(AsmToken::RBracket))
        .then_ignore(just(AsmToken::Exlamation))
        .map(|(rn, (add, offset))| Address::PreIndex { rn, offset, add });

    let post_index =
        just(AsmToken::LBracket)
        .ignore_then(reg())
        .then_ignore(just(AsmToken::RBracket))
        .then_ignore(comma())
        .then(address_operand())
        .map(|(rn, (add, offset))| Address::PostIndex { rn, offset, add });

    let label = select! { AsmToken::Ident(lbl) => String::from(lbl) }.map(Address::Label);

    choice((pre_index, post_index, no_index, label))
});

asm_parser!(pub reg_range -> Vec<Reg> {
    reg().then_ignore(just(AsmToken::Minus)).then(reg())
        .map(|(start, end)| {
            (start as u32..=end as u32).map(Reg::from_bits).collect()
        })
});
