use chumsky::prelude::*;
use logos::Logos;

#[derive(Logos, Debug, Copy, Clone, PartialEq)]
#[logos(skip r"[ \t]+")]
#[logos(skip r"[;@][^\n]*?\n")]
pub enum AsmToken<'src> {
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token(",")]
    Comma,
    #[token(":")]
    Colon,
    #[token("-")]
    Minus,
    #[token("#")]
    Hash,
    #[token("'")]
    Tick,
    #[token("=")]
    Equals,
    #[regex(r"[a-zA-Z_.][a-zA-Z0-9_]*")]
    Ident(&'src str),
    #[regex(r"0x[0-9a-fA-F]+|[0-9]+", |lex| lex.slice().parse::<u32>().unwrap())]
    Number(u32),
    #[regex(r"\r?\n")]
    Newline,
    Error,
}

pub fn lex<'src>(input: &'src str) -> Vec<Spanned<AsmToken<'src>>> {
    AsmToken::lexer(input)
        .spanned()
        .map(|(tok, span)| match tok {
            Ok(tok) => Spanned {
                inner: tok,
                span: span.into(),
            },
            Err(_) => Spanned {
                inner: AsmToken::Error,
                span: span.into(),
            },
        })
        .collect()
}
