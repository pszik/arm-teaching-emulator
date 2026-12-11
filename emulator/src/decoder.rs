use common::*;

/// Extracts the value of a specified bit or bit range from a 32-bit value.
///
/// # Examples
/// ```
/// # #[macro_use] extern crate emulator;
/// # fn main() {
/// let n: u32 = 0x12345678;
/// let bs = bits!(n, 4..=7);
/// assert_eq!(0x7, bs);
/// let b = bits!(n, 3);
/// assert_eq!(1, b);
/// # }
/// ```
#[macro_export]
macro_rules! bits {
    ($val:expr, $idx:literal) => {
        ($val >> $idx) & 1
    };
    ($val:expr, $lo:literal..=$hi:literal) => {
        ($val >> $lo) & (u32::MAX >> (31 - ($hi - $lo)))
    };
}

#[cfg(test)]
mod bits_tests {
    use rstest::*;

    #[rstest]
    fn test_bit_flag() {
        let n = 0b110010_u32;
        assert_eq!(1, bits!(n, 1));
        assert_eq!(0, bits!(n, 3));
    }

    #[rstest]
    fn test_bit_range() {
        let n = 0b10010110_u32;
        assert_eq!(0b110, bits!(n, 0..=2));
        assert_eq!(0b0101, bits!(n, 2..=5));
        assert_eq!(n, bits!(n, 0..=31));
        assert_eq!(0xf, bits!(0xf0000000, 28..=31))
    }
}

pub fn decode(code: u32) -> Option<Instr> {
    let cond = cond_code_from_bits(bits!(code, 28..=31))?;
    let determinant = bits!(code, 25..=27);
    let op = match determinant {
        0b000 => {
            if bits!(code, 22..=27) == 0 && bits!(code, 4..=7) == 0b1001 {
                decode_multiply(code)
            } else {
                todo!()
            }
        }
        0b101 => decode_branch(code),
        _ => todo!(),
    };
    Some(Instr { cc: cond, op })
}

fn cond_code_from_bits(bits: u32) -> Option<CondCode> {
    match bits {
        0b0000 => Some(CondCode::eq),
        0b0001 => Some(CondCode::ne),
        0b0010 => Some(CondCode::cs),
        0b0011 => Some(CondCode::cc),
        0b0100 => Some(CondCode::mi),
        0b0101 => Some(CondCode::pl),
        0b0110 => Some(CondCode::vs),
        0b0111 => Some(CondCode::vc),
        0b1000 => Some(CondCode::hi),
        0b1001 => Some(CondCode::ls),
        0b1010 => Some(CondCode::ge),
        0b1011 => Some(CondCode::lt),
        0b1100 => Some(CondCode::gt),
        0b1101 => Some(CondCode::le),
        0b1110 => Some(CondCode::al),
        _ => None,
    }
}

fn decode_branch(code: u32) -> Op {
    let link = bits!(code, 24) == 1;
    let target = bits!(code, 0..=23);
    Op::Branch { link, target }
}

fn decode_multiply(code: u32) -> Op {
    let s = bits!(code, 20) == 1;
    let a = bits!(code, 21) == 1;
    let rd = Reg::try_from(bits!(code, 16..=19)).expect("4 bits must map to a register");
    let rn = Reg::try_from(bits!(code, 12..=15)).expect("4 bits must map to a register");
    let rs = Reg::try_from(bits!(code, 8..=11)).expect("4 bits must map to a register");
    let rm = Reg::try_from(bits!(code, 0..=3)).expect("4 bits must map to a register");
    Op::Mul {
        op: if a { MulOp::mla } else { MulOp::mul },
        rd,
        rm,
        rs,
        rn: if a { Some(rn) } else { None },
    }
}
