use std::collections::{BTreeMap, HashMap};

use assembler;
use common::Image;

const TEST_INPUT: &str = "
    defb 10, 20, 30, 40, 50
    align

    entry 
    adds r0, r1, r2
foo:
    moveq r0, r1, lsr #2
";

#[test]
fn test_assemble() {
    let expected_bytes = BTreeMap::from([(0, vec![10, 20, 30, 40, 50])]);
    let expected_symbols = HashMap::from([(String::from("foo"), 12)]);
    let expected_code = BTreeMap::from([
        (8, 0b1110_00_0_0100_1_0001_0000_00000000_0010),
        (12, 0b0000_00_0_1101_0_0000_0000_00010_01_0_0001),
    ]);
    let expected = Image {
        bytes: expected_bytes,
        code: expected_code,
        symbols: expected_symbols,
        entry: 8,
    };

    let image = match assembler::assemble_program(TEST_INPUT, 50) {
        Err(err) => panic!("{:?}", err),
        Ok(program_data) => program_data.image,
    };

    assert_eq!(expected, image);
}
