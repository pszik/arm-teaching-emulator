//! The lexer converts program text into a sequence of tokens.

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

use chumsky::prelude::*;
use logos::Logos;

/// Tokens that can be encountered in an assembly file.
#[derive(Logos, Debug, Copy, Clone, PartialEq)]
#[logos(skip r"[ \t]+")]
#[logos(skip r"[;@][^\n]*?")]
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
    #[regex(r"0[xX][0-9a-fA-F]+|[0-9]+", |lex| lex_to_number(lex.slice()))]
    Number(u32),
    #[regex(r"\r?\n")]
    Newline,
    Error,
}

fn lex_to_number(lex: &str) -> Option<u32> {
    match lex.strip_prefix("0x").or_else(|| lex.strip_prefix("0X")) {
        Some(h) => u32::from_str_radix(h, 16).ok(),
        None => lex.parse().ok(),
    }
}

/// Turns the input text into a vector of tokens.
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
