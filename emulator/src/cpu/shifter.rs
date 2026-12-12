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

use common::bits::ExtractBits;

/// Logically shift the value `n` left by `size` places.
///
/// # Example
/// ```
/// # use emulator::cpu::shifter;
/// let n = 0b00010010;
/// let size = 3;
/// assert_eq!((0b10010000, false), shifter::lsl(n, size, false));
/// ```
pub fn lsl(n: u32, size: u8, carry: bool) -> (u32, bool) {
    match size {
        0 => (n, carry),
        1..=31 => (n << size, n.bit(32 - size as u32) == 1),
        32 => (0, n.bit(0) == 1),
        _ => (0, false),
    }
}

/// Logically shift the value `n` right by `size` places.
///
/// # Example
/// ```
/// # use emulator::cpu::shifter;
/// let n = 0b01110001;
/// let size = 5;
/// assert_eq!((0b00000011, true), shifter::lsr(n, size, false));
/// ```
pub fn lsr(n: u32, size: u8, carry: bool) -> (u32, bool) {
    match size {
        0 => (n, carry),
        1..=31 => (n >> size, n.bit(size as u32 - 1) == 1),
        32 => (0, n.bit(31) == 1),
        _ => (0, false),
    }
}

/// Arithmetically shift the value `n` right by `size` places.
///
/// An arithmetic shift preserves the 'sign bit' of the shiftee, unlike logical shift.
///
/// # Example
/// ```
/// # use emulator::cpu::shifter;
/// let n = 0xfffffffe;
/// let size = 1;
/// assert_eq!((0xffffffff, false), shifter::asr(n, size, false));
/// ```
pub fn asr(n: u32, size: u8, carry: bool) -> (u32, bool) {
    match size {
        0 => (n, carry),
        1..=31 => ((n as i32 >> size) as u32, n.bit(size as u32 - 1) == 1),
        _ => {
            if n.bit(31) == 1 {
                (0xffffffff, true)
            } else {
                (0, false)
            }
        }
    }
}

/// Rotates the value `n` right by `size` places.
///
/// # Example
/// ```
/// # use emulator::cpu::shifter;
/// let n = 0x12345678;
/// let size = 8;
/// assert_eq!((0x78123456, false), shifter::ror(n, size, false));
/// ```
pub fn ror(n: u32, size: u8, carry_in: bool) -> (u32, bool) {
    if size == 0 {
        return (n, carry_in);
    }

    let mod_size = size % 32;
    if mod_size == 0 {
        return (n, n.bit(31) == 1);
    }

    let carry_out = n.bit(mod_size as u32 - 1) == 1;
    (n.rotate_right(mod_size as u32), carry_out)
}

/// Shift the value `n` right by one place, and set bit 31 to the carry in value.
///
/// # Example
/// ```
/// # use emulator::cpu::shifter;
/// let n = 1;
/// let carry = true;
/// assert_eq!((0x80000000, true), shifter::rrx(n, carry));
/// ```
pub fn rrx(n: u32, carry_in: bool) -> (u32, bool) {
    let mut result = n >> 1;
    if carry_in {
        result |= 0x80000000;
    }

    let carry_out = n.bit(0) == 1;
    (result, carry_out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(0x80000001, 0, true, (0x80000001, true))]
    #[case(0x80000001, 0, false, (0x80000001, false))]
    #[case(0x80000000, 1, false, (0, true))]
    #[case(0x40000000, 1, true, (0x80000000, false))]
    #[case(1, 31, true, (0x80000000, false))]
    #[case(3, 31, true, (0x80000000, true))]
    #[case(0xf0000001, 4, false, (0x10, true))]
    #[case(1, 32, false, (0, true))]
    #[case(2, 32, true, (0, false))]
    #[case(0xffffffff, 33, true, (0, false))]
    #[case(0x12345678, 255, false, (0, false))]
    fn test_lsl(
        #[case] input: u32,
        #[case] shift: u8,
        #[case] carry: bool,
        #[case] expected: (u32, bool),
    ) {
        let result = lsl(input, shift, carry);
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(0x80000001, 0, true, (0x80000001, true))]
    #[case(1, 1, false, (0, true))]
    #[case(2, 1, true, (1, false))]
    #[case(0x80000000, 31, true, (1, false))]
    #[case(0xffffffff, 31, false, (1, true))]
    #[case(0x80000000, 32, false, (0, true))]
    #[case(0x7fffffff, 32, true, (0, false))]
    #[case(0xffffffff, 33, true, (0, false))]
    fn test_lsr(
        #[case] input: u32,
        #[case] shift: u8,
        #[case] carry: bool,
        #[case] expected: (u32, bool),
    ) {
        let result = lsr(input, shift, carry);
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(55, 0, false, (55, false))]
    #[case(0x80000001, 1, false, (0xc0000000, true))]
    #[case(0x80000000, 1, true, (0xc0000000, false))]
    #[case(0x7fffffff, 1, false, (0x3fffffff, true))]
    #[case(0x80000000, 31, true, (0xffffffff, false))]
    #[case(0x40000000, 31, false, (0, true))]
    #[case(0x80000000, 32, false, (0xffffffff, true))]
    #[case(0x7fffffff, 32, true, (0, false))]
    #[case(0x80000000, 255, false, (0xffffffff, true))]
    fn test_asr(
        #[case] input: u32,
        #[case] shift: u8,
        #[case] carry: bool,
        #[case] expected: (u32, bool),
    ) {
        let result = asr(input, shift, carry);
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(2048, 0, false, (2048, false))]
    #[case(1, 1, false, (0x80000000, true))]
    #[case(2, 1, true, (1, false))]
    #[case(0xf, 4, false, (0xf0000000, true))]
    #[case(0x80000000, 31, true, (1, false))]
    #[case(0xc0000000, 31, false, (0x80000001, true))]
    #[case(0x80000000, 32, false, (0x80000000, true))]
    #[case(1, 32, true, (1, false))]
    #[case(1, 33, false, (0x80000000, true))]
    #[case(0x80000000, 64, false, (0x80000000, true))]
    #[case(0x80000000, 255, true, (1, false))]
    fn test_ror(
        #[case] input: u32,
        #[case] shift: u8,
        #[case] carry: bool,
        #[case] expected: (u32, bool),
    ) {
        let result = ror(input, shift, carry);
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(1, false, (0, true))]
    #[case(0, true, (0x80000000, false))]
    #[case(0xffffffff, true, (0xffffffff, true))]
    #[case(2, false, (1, false))]
    fn test_rrx(#[case] input: u32, #[case] carry: bool, #[case] expected: (u32, bool)) {
        let result = rrx(input, carry);
        assert_eq!(result, expected);
    }
}
