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

/// Generates a parser function called `$name` with return type `$ret`.
#[macro_export]
macro_rules! asm_parser {
    (pub $name:ident -> $ret:ty $body:block) => {
        pub fn $name<'src, I>() -> impl Parser<'src, I, $ret, Err<'src>>
        where
            I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
        $body
    };
    ($name:ident -> $ret:ty $body:block) => {
        fn $name<'src, I>() -> impl Parser<'src, I, $ret, Err<'src>>
        where
            I: ValueInput<'src, Token = AsmToken<'src>, Span = SimpleSpan>,
        $body
    };
}
