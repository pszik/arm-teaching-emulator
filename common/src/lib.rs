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

use std::{
    collections::{BTreeMap, HashMap},
    fmt::Display,
    ops::Deref,
};

/// Represents an ARM32 register.
#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reg {
    r0,
    r1,
    r2,
    r3,
    r4,
    r5,
    r6,
    r7,
    r8,
    r9,
    r10,
    r11,
    r12,
    r13,
    r14,
    r15,
}

impl Reg {
    pub fn from_bits(bits: u32) -> Reg {
        match bits & 0xf {
            0 => Reg::r0,
            1 => Reg::r1,
            2 => Reg::r2,
            3 => Reg::r3,
            4 => Reg::r4,
            5 => Reg::r5,
            6 => Reg::r6,
            7 => Reg::r7,
            8 => Reg::r8,
            9 => Reg::r9,
            10 => Reg::r10,
            11 => Reg::r11,
            12 => Reg::r12,
            13 => Reg::r13,
            14 => Reg::r14,
            15 => Reg::r15,
            _ => unreachable!("mask 0xf guarantees value 0..15"),
        }
    }
}

#[allow(non_upper_case_globals)]
impl Reg {
    /// Frame pointer
    pub const fp: Reg = Reg::r11;
    /// Stack pointer
    pub const sp: Reg = Reg::r13;
    /// Link register
    pub const lr: Reg = Reg::r14;
    /// Program counter
    pub const pc: Reg = Reg::r15;
}

/// Represents a condition code in an instruction.
#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CondCode {
    eq,
    ne,
    ge,
    gt,
    lt,
    le,
    hi,
    ls,
    cs,
    cc,
    mi,
    pl,
    vs,
    vc,
    al,
}

#[allow(non_upper_case_globals)]
impl CondCode {
    pub const hs: CondCode = CondCode::cs;
    pub const lo: CondCode = CondCode::cc;
}

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DataAluOp {
    add,
    sub,
    rsb,
    and,
    orr,
    eor,
    bic,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DataMovOp {
    mov,
    mvn,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DataCmpOp {
    cmp,
    cmn,
    tst,
    teq,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MemOp {
    ldr,
    ldrb,
    str,
    strb,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BlockOp {
    ldm,
    stm,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BlockMode {
    ed,
    fd,
    ea,
    fa,
}

/// A complete ARM32 instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instr {
    /// Condition code
    pub cc: CondCode,
    /// Operation
    pub op: Op,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Operand {
    /// Immediate operands need to remember if the rotate right carried
    Imm(u32, Option<bool>),
    Reg(Reg),
    RegShift(Reg, Shift),
}

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Shift {
    lsl(ShiftSize),
    lsr(ShiftSize),
    asr(ShiftSize),
    ror(ShiftSize),
    rrx,
}

impl Shift {
    pub fn shift_size(&self) -> ShiftSize {
        match self {
            Shift::lsl(size) => *size,
            Shift::lsr(size) => *size,
            Shift::asr(size) => *size,
            Shift::ror(size) => *size,
            Shift::rrx => ShiftSize::Imm(0),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ShiftSize {
    Imm(u8),
    Reg(Reg),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Address {
    Label(String),
    /// Address of the form `[base]` or `[base, offset]` with no write-back.
    ///
    /// The offset should be set to `Operand::Imm(0)` if no offset is required.
    Imm {
        rn: Reg,
        offset: Operand,
        add: bool,
    },
    /// Address of the form `[base, offset]!`.
    PreIndex {
        rn: Reg,
        offset: Operand,
        add: bool,
    },
    /// Address of the form `[base], offset`.
    PostIndex {
        rn: Reg,
        offset: Operand,
        add: bool,
    },
}

impl Address {
    pub fn rn(&self) -> &Reg {
        match self {
            Address::Label(_) => panic!("label has no known rn"),
            Address::Imm {
                rn,
                offset: _,
                add: _,
            } => rn,
            Address::PreIndex {
                rn,
                offset: _,
                add: _,
            } => rn,
            Address::PostIndex {
                rn,
                offset: _,
                add: _,
            } => rn,
        }
    }

    pub fn offset(&self) -> &Operand {
        match self {
            Address::Label(_) => panic!("label has no known operand"),
            Address::Imm {
                rn: _,
                offset,
                add: _,
            } => offset,
            Address::PreIndex {
                rn: _,
                offset,
                add: _,
            } => offset,
            Address::PostIndex {
                rn: _,
                offset,
                add: _,
            } => offset,
        }
    }

    pub fn add(&self) -> bool {
        match self {
            Address::Label(_) => panic!("label has no known operand"),
            Address::Imm {
                rn: _,
                offset: _,
                add,
            } => *add,
            Address::PreIndex {
                rn: _,
                offset: _,
                add,
            } => *add,
            Address::PostIndex {
                rn: _,
                offset: _,
                add,
            } => *add,
        }
    }
}

/// An `Op` encapsulates the specific opcode and argument values required to execute
/// a given instruction.
///
/// Parameter names mirror the names used in the ARM7TDMI manual and have the same meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    /// Data processing instructions with three operands.
    DataAlu {
        op: DataAluOp,
        s: bool,
        rd: Reg,
        rn: Reg,
        op2: Operand,
    },
    /// Data processing instructions to move data.
    DataMov {
        op: DataMovOp,
        s: bool,
        rd: Reg,
        op2: Operand,
    },
    /// Data processing instructions that compare values.
    DataCmp {
        op: DataCmpOp,
        rn: Reg,
        op2: Operand,
    },
    /// Multiply instruction.
    Mul { s: bool, rd: Reg, rm: Reg, rs: Reg },
    /// Multiply-with-add instruction.
    Mla {
        s: bool,
        rd: Reg,
        rm: Reg,
        rs: Reg,
        rn: Reg,
    },
    /// Single data transfer instructions.
    Mem { op: MemOp, rd: Reg, addr: Address },
    /// Block data transfer instructions.
    Block {
        op: BlockOp,
        mode: BlockMode,
        rn: Reg,
        reg_list: Vec<Reg>,
        write_back: bool,
    },
    /// Control transfer.
    Branch { link: bool, target: BranchTarget },
    /// Software interrupt.
    Swi { value: u32 },
}

/// The target of a branch instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BranchTarget {
    Label(String),
    Offset(i32),
}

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
