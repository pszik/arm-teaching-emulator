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

use crate::{AsmToken, Err, asm_parser};
use chumsky::{input::ValueInput, prelude::*};
use common::{asm_errors::*, isa::*, *};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Opcode {
    Alu(DataAluOp),
    Mov(DataMovOp),
    Cmp(DataCmpOp),
    Mul,
    Mla,
    Mem(MemOp),
    Block(BlockOp, BlockMode),
    Branch(bool),
    Swi(u32),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Shape {
    Alu,
    Mov,
    Cmp,
    Mul,
    Mla,
    Mem,
    Block,
    Branch,
    Swi,
}

impl From<Opcode> for Shape {
    fn from(value: Opcode) -> Self {
        match value {
            Opcode::Alu(_) => Shape::Alu,
            Opcode::Mov(_) => Shape::Mov,
            Opcode::Cmp(_) => Shape::Cmp,
            Opcode::Mul => Shape::Mul,
            Opcode::Mla => Shape::Mla,
            Opcode::Mem(_) => Shape::Mem,
            Opcode::Block(_, _) => Shape::Block,
            Opcode::Branch(_) => Shape::Branch,
            Opcode::Swi(_) => Shape::Swi,
        }
    }
}

/// A fully parsed mnemonic.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Mnemonic {
    pub op: Opcode,
    pub cond: CondCode,
    pub s: bool,
}

/// An optional suffix to a mnemonic.
#[derive(Debug, Copy, Clone)]
enum Ext {
    Plain,
    S,
    B,
    Mode(BlockMode),
}

const COND_CODES: &[(&str, CondCode)] = &[
    ("eq", CondCode::eq),
    ("ne", CondCode::ne),
    ("gt", CondCode::gt),
    ("ge", CondCode::ge),
    ("le", CondCode::le),
    ("lt", CondCode::lt),
    ("hi", CondCode::hi),
    ("ls", CondCode::ls),
    ("cs", CondCode::cs),
    ("hs", CondCode::hs),
    ("cc", CondCode::cc),
    ("lo", CondCode::lo),
    ("mi", CondCode::mi),
    ("pl", CondCode::pl),
    ("vs", CondCode::vs),
    ("vc", CondCode::vc),
    ("al", CondCode::al),
];

type Extras = &'static [(&'static str, Ext)];
const NONE: Extras = &[("", Ext::Plain)];
const FLAG: Extras = &[("", Ext::Plain), ("s", Ext::S)];
const BYTE: Extras = &[("", Ext::Plain), ("b", Ext::B)];
const MODE: Extras = &[
    ("fd", Ext::Mode(BlockMode::fd)),
    ("fa", Ext::Mode(BlockMode::fa)),
    ("ed", Ext::Mode(BlockMode::ed)),
    ("ea", Ext::Mode(BlockMode::ea)),
];

const EXTRAS_TABLE: &[(&str, Opcode, Extras)] = &[
    ("add", Opcode::Alu(DataAluOp::add), FLAG),
    ("sub", Opcode::Alu(DataAluOp::sub), FLAG),
    ("rsb", Opcode::Alu(DataAluOp::rsb), FLAG),
    ("and", Opcode::Alu(DataAluOp::and), FLAG),
    ("orr", Opcode::Alu(DataAluOp::orr), FLAG),
    ("eor", Opcode::Alu(DataAluOp::eor), FLAG),
    ("bic", Opcode::Alu(DataAluOp::bic), FLAG),
    ("mov", Opcode::Mov(DataMovOp::mov), FLAG),
    ("mvn", Opcode::Mov(DataMovOp::mvn), FLAG),
    ("cmp", Opcode::Cmp(DataCmpOp::cmp), NONE),
    ("cmn", Opcode::Cmp(DataCmpOp::cmn), NONE),
    ("tst", Opcode::Cmp(DataCmpOp::tst), NONE),
    ("teq", Opcode::Cmp(DataCmpOp::teq), NONE),
    ("mul", Opcode::Mul, FLAG),
    ("mla", Opcode::Mla, FLAG),
    ("ldr", Opcode::Mem(MemOp::ldr), BYTE),
    ("str", Opcode::Mem(MemOp::str), BYTE),
    ("ldm", Opcode::Block(BlockOp::ldm, BlockMode::fd), MODE),
    ("stm", Opcode::Block(BlockOp::stm, BlockMode::fd), MODE),
    ("b", Opcode::Branch(false), NONE),
    ("bl", Opcode::Branch(true), NONE),
    ("swi", Opcode::Swi(0), NONE),
];

impl Opcode {
    #[inline]
    fn with_ext(&self, ext: Ext) -> (Opcode, bool) {
        match (self, ext) {
            (Opcode::Mem(MemOp::ldr), Ext::B) => (Opcode::Mem(MemOp::ldrb), false),
            (Opcode::Mem(MemOp::str), Ext::B) => (Opcode::Mem(MemOp::strb), false),
            (Opcode::Block(op, _), Ext::Mode(mode)) => (Opcode::Block(*op, mode), false),
            (op, Ext::S) => (*op, true),
            (op, _) => (*op, false),
        }
    }
}

fn decompose_all(word: &str) -> Vec<Mnemonic> {
    let word = word.to_ascii_lowercase();
    let mut mnems = Vec::new();

    for &(txt, base, extras) in EXTRAS_TABLE {
        let Some(tail) = word.strip_prefix(txt) else {
            continue;
        };

        for &(ext_txt, ext) in extras {
            let (op, s) = base.with_ext(ext);
            if tail == ext_txt {
                mnems.push(Mnemonic {
                    op,
                    cond: CondCode::al,
                    s,
                });
            }

            for &(cc_txt, cond) in COND_CODES {
                if tail.strip_prefix(cc_txt) == Some(ext_txt) {
                    mnems.push(Mnemonic { op, cond, s });
                }
            }
        }
    }

    mnems
}

/// Attempts to decompose a string into an instruction mnemonic with s-flag and condition code.
pub fn decompose(word: &str, span: Span) -> SpannedAsmResult<Mnemonic> {
    decompose_all(word)
        .first()
        .copied()
        .ok_or_else(|| common::Spanned {
            span,
            inner: AsmErr::UnknownMnemonic {
                mnemonic: String::from(word),
                suggestions: vec![], // TODO generate suggestions
            },
        })
}

asm_parser!(pub mnemonic -> Mnemonic {
    select!{AsmToken::Ident(txt) => txt}.try_map(|txt, span: SimpleSpan| {
        let common_span = (span.start as u32, span.end as u32);
        decompose(txt, common_span).map_err(|_| {
            Rich::custom(span, format!("unknown instruction mnemonic '{txt}'"))
        })
    })
});

pub fn mnemonic_of_shape<'src, I>(shape: Shape) -> impl Parser<'src, I, Mnemonic, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
    mnemonic().filter(move |m| shape == Shape::from(m.op))
}
