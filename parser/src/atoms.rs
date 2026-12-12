use crate::Err;
use crate::lexer::AsmToken;
use chumsky::{input::ValueInput, prelude::*};
use common::{CondCode, DataAluOp, Reg};

pub fn imm<'src, I>() -> impl Parser<'src, I, u32, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
    just(AsmToken::Hash).ignore_then(select! {AsmToken::Number(n)=>n})
}

pub fn reg<'src, I>() -> impl Parser<'src, I, Reg, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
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
}

pub fn s<'src, I>() -> impl Parser<'src, I, bool, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
    just(AsmToken::Ident("s")).to(true).or(empty().to(false))
}

pub fn cc<'src, I>() -> impl Parser<'src, I, CondCode, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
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
}

pub fn alu_op<'src, I>() -> impl Parser<'src, I, DataAluOp, Err<'src>>
where
    I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
{
    select! {
        AsmToken::Ident("add") => DataAluOp::add,
        AsmToken::Ident("sub") => DataAluOp::sub,
        AsmToken::Ident("rsb") => DataAluOp::rsb,
        AsmToken::Ident("and") => DataAluOp::and,
        AsmToken::Ident("orr") => DataAluOp::orr,
        AsmToken::Ident("eor") => DataAluOp::eor,
        AsmToken::Ident("bic") => DataAluOp::bic,
    }
}
