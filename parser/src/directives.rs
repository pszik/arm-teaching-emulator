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

use crate::Err;
use crate::{asm_parser, lexer::AsmToken};
use chumsky::{input::ValueInput, prelude::*};
use common::ast::Directive;

asm_parser!(defb_element -> Vec<u8> {
    let num = select! { AsmToken::Number(n) => n }.try_map(|n, span| {
        if n > u8::MAX as u32 {
            return Err(Rich::custom(span, format!("{n:02x} is too large to be a byte value")));
        }
        Ok(n as u8)
    });
    let cs = select!{ AsmToken::Str(s) => s.into_bytes() };
    choice((num.map(|n| vec![n]), cs))
});

asm_parser!(pub defb -> Directive {
    just(AsmToken::Ident("defb"))
        .ignore_then(
            defb_element()
            .separated_by(just(AsmToken::Comma)).at_least(1)
            .collect::<Vec<_>>()
            .map(|nss| nss.concat())
        )
        .map(Directive::Defb)
});

asm_parser!(pub defw -> Directive {
    just(AsmToken::Ident("defw"))
        .ignore_then(
            select!{AsmToken::Number(n) => n}
            .separated_by(just(AsmToken::Comma)).at_least(1)
            .collect::<Vec<_>>()
        )
        .map(Directive::Defw)
});

asm_parser!(pub align -> Directive {
    just(AsmToken::Ident("align")).to(Directive::Align)
});

asm_parser!(pub entry -> Directive {
    just(AsmToken::Ident("entry")).to(Directive::Entry)
});

asm_parser!(pub defs -> Directive {
    just(AsmToken::Ident("defs")).ignore_then(select!{AsmToken::Number(n) => n}).map(Directive::Defs)
});

asm_parser!(pub origin -> Directive {
    just(AsmToken::Ident("origin")).ignore_then(select!{AsmToken::Number(n) => n}).map(Directive::Origin)
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;
    use rstest::*;

    #[rstest]
    fn parse_defb() {
        let text = "defb 10, 20, 30, 40, 50";
        let eoi = (text.len()..text.len()).into();

        let tokens = lexer::lex(text);
        let input = tokens.as_slice().map(eoi, |tok| (&tok.inner, &tok.span));

        let result = defb().parse(input).into_result();
        match result {
            Err(e) => panic!("{:?}", e),
            Ok(d) => assert_eq!(Directive::Defb(vec![10, 20, 30, 40, 50]), d),
        }
    }

    #[rstest]
    fn parse_defw() {
        let text = "defw 1000, 0x2000, 3000";
        let eoi = (text.len()..text.len()).into();

        let tokens = lexer::lex(text);
        let input = tokens.as_slice().map(eoi, |tok| (&tok.inner, &tok.span));

        let result = defw().parse(input).into_result();
        match result {
            Err(e) => panic!("{:?}", e),
            Ok(d) => assert_eq!(Directive::Defw(vec![1000, 0x2000, 3000]), d),
        }
    }
}
