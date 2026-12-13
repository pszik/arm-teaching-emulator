use assembler::parser;

const SAMPLE_INPUT: &str = "
; sample file 1 
    add r0, r0, #5
foo:
    sub r2, r1, r3
    mov fn, sp 
    cmp fp, #0
    addeq r0, r1, r2
";

#[test]
fn test_parse_program_1() {
    let result = parser::parse_program("test1.s", SAMPLE_INPUT);
    match result {
        Err(es) => panic!("{:?}", es),
        Ok(_) => (),
    }
}
