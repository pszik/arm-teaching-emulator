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

use crate::isa::{CondCode, Instr, Reg};
use crate::{Span, Spanned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    Defb(Vec<u8>),
    Defw(Vec<u32>),
    Defs(u32),
    Align,
    Entry,
    Origin(u32),
    LabelPlaceholder(String),
}

/// A pseudo-instruction that the assembler replaces with a real one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PseudoInstr {
    pub cc: CondCode,
    pub op: PseudoOp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PseudoOp {
    Nop,
    LoadConst { rd: Reg, value: u32 },
    LoadLabel { rd: Reg, label: String },
}

/// A single element parsed from an assembly file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedItem {
    /// A label declaration
    Label(String),
    /// A literal instruction
    Instr(Instr),
    /// An assembler directive (e.g. `defb`)
    Directive(Directive),
    /// A pseudo-instruction (e.g. `cmp r0, #-5`)
    PseudoInstr(PseudoInstr),
}

impl ParsedItem {
    pub fn with_span(&self, span: Span) -> Spanned<ParsedItem> {
        Spanned {
            span,
            inner: self.clone(),
        }
    }

    pub fn encoded_width(&self) -> u32 {
        match self {
            ParsedItem::Instr(_) => 4,
            ParsedItem::Directive(Directive::Defb(bytes)) => bytes.len() as u32,
            ParsedItem::Directive(Directive::Defw(words)) => words.len() as u32 * 4,
            _ => 0,
        }
    }
}
