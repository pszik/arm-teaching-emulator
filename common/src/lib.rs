//! This crate supplies common data structures used in all parts of
//! the teaching emulator.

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

pub mod asm_errors;
pub mod isa;

use isa::*;
use std::{
    collections::{BTreeMap, HashMap},
    fmt::Display,
    ops::Deref,
};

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

/// The first and last bytes of a range of memory.
pub type Span = (u32, u32);

/// Wrapper struct to pair a value with a position in memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spanned<T>
where
    T: Clone + Eq,
{
    pub span: Span,
    pub inner: T,
}

impl<T: Display + Clone + Eq> Display for Spanned<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..{}: {}", self.span.0, self.span.1, self.inner)
    }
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

impl<T: Clone + Eq> Deref for Spanned<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

/// An image consists of all the binary data required to populate an emulator's memory
/// before running a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// Data to be copied into memory.
    ///
    /// Individual elements map an address to the bytes that should be stored at
    /// that address.
    pub bytes: BTreeMap<u32, Vec<u8>>,
    /// Instructions mapped to their locations in memory.
    pub code: BTreeMap<u32, u32>,
    /// Mapping of named memory locations.
    pub symbols: HashMap<String, u32>,
    /// Program entry point.
    pub entry: u32,
}

/// A mapping from byte index in the program to a line of the source text.
pub struct LineIndex {
    starts: Vec<u32>,
}

impl LineIndex {
    /// Construct a new line index for the given source text.
    pub fn new(text: &str) -> LineIndex {
        let mut starts = vec![0];
        for (i, c) in text.char_indices() {
            if c == '\n' {
                starts.push(i as u32);
            }
        }
        LineIndex { starts }
    }

    /// Obtain the line and column number corresponding to the given character index.
    pub fn line_col(&self, pos: u32) -> (u32, u32) {
        let mut line_pos: u32 = 0;
        let mut start_pos: u32 = 0;
        for (line, start) in self.starts.iter().enumerate() {
            if pos <= *start {
                break;
            }
            line_pos = line as u32;
            start_pos = *start;
        }
        (line_pos, pos - start_pos)
    }
}

/// A mapping from byte offsets in an assembled binary to line numbers in the source text.
#[derive(Default)]
pub struct ByteMap {
    line_bytes: BTreeMap<u32, u32>,
}

impl ByteMap {
    pub fn new(items: &BTreeMap<u32, Vec<Spanned<ParsedItem>>>, line_index: &LineIndex) -> ByteMap {
        let mut line_bytes = BTreeMap::new();
        for (addr, addr_items) in items {
            for Spanned {
                span: (start, _),
                inner,
            } in addr_items
            {
                let (line, _) = line_index.line_col(*start);
                for b in *addr..*addr + inner.encoded_width() {
                    line_bytes.insert(b, line);
                }
            }
        }

        ByteMap { line_bytes }
    }

    pub fn line(&self, byte: u32) -> u32 {
        self.line_bytes[&byte]
    }
}

/// Wrapper for the data required to set up a new emulator.
pub struct ProgramData<'src> {
    pub image: Image,
    pub program_text: &'src str,
    pub byte_map: ByteMap,
}
