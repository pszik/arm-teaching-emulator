use assembler::{lexer, parser::assembly_file};
use chumsky::prelude::*;

const SAMPLE_INPUT: &str = "
; sample file 1 
    add r0, r0, #5
foo:
    sub r2, r1, r3
    mov fp, sp 
    cmp fp, #0
    addeq r0, r1, r2
";

#[test]
fn test_parse_program_1() {
    let eoi = (SAMPLE_INPUT.len()..SAMPLE_INPUT.len()).into();

    let tokens = lexer::lex(SAMPLE_INPUT);
    let input = tokens.as_slice().map(eoi, |tok| (&tok.inner, &tok.span));

    let result = assembly_file().parse(input).into_result();
    match result {
        Err(es) => panic!("{:?}", es),
        Ok(_) => (),
    }
}
