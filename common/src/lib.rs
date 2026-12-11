#![allow(non_camel_case_types, non_upper_case_globals)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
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

impl TryFrom<u32> for Reg {
    type Error = ();
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Reg::r0),
            1 => Ok(Reg::r1),
            2 => Ok(Reg::r2),
            3 => Ok(Reg::r3),
            4 => Ok(Reg::r4),
            5 => Ok(Reg::r5),
            6 => Ok(Reg::r6),
            7 => Ok(Reg::r7),
            8 => Ok(Reg::r8),
            9 => Ok(Reg::r9),
            10 => Ok(Reg::r10),
            11 => Ok(Reg::r11),
            12 => Ok(Reg::r12),
            13 => Ok(Reg::r13),
            14 => Ok(Reg::r14),
            15 => Ok(Reg::r15),
            _ => Err(()),
        }
    }
}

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

impl CondCode {
    pub const hs: CondCode = CondCode::cs;
    pub const lo: CondCode = CondCode::cc;
}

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

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DataMovOp {
    mov,
    mvn,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DataCmpOp {
    cmp,
    cmn,
    tst,
    teq,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MulOp {
    mul,
    mla,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MemOp {
    ldr,
    ldrb,
    str,
    strb,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BlockOp {
    stmfd,
    ldmfd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instr {
    pub cc: CondCode,
    pub op: Op,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Operand {
    Imm(u32),
    Reg(Reg),
    RegShift(Reg, Shift),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Shift {
    lsl(ShiftSize),
    lsr(ShiftSize),
    asr(ShiftSize),
    ror(ShiftSize),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ShiftSize {
    Imm(u8),
    Reg(Reg),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Address {
    Label(String),
    Imm { base: Reg, offset: Operand },
    PreIndex { base: Reg, offset: Operand },
    PostIndex { base: Reg, offset: Operand },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    DataAlu {
        op: DataAluOp,
        s: bool,
        rd: Reg,
        rn: Reg,
        op2: Operand,
    },
    DataMov {
        op: DataMovOp,
        s: bool,
        rd: Reg,
        op2: Operand,
    },
    DataCmp {
        op: DataCmpOp,
        rn: Reg,
        op2: Operand,
    },
    Mul {
        op: MulOp,
        rd: Reg,
        rm: Reg,
        rs: Reg,
        rn: Option<Reg>,
    },
    Mem {
        op: MemOp,
        rd: Reg,
        addr: Address,
    },
    Block {
        op: BlockOp,
        rn: Reg,
        reg_list: Vec<Reg>,
        write_back: bool,
    },
    Branch {
        link: bool,
        target: u32,
    },
}
