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
/// assert_eq!((0b10010000, false), shifter::lsl(n, size));
/// ```
pub fn lsl(n: u32, size: u8) -> (u32, bool) {
    if size == 0 {
        return (n, false);
    }

    let carry = n.bit(32 - size as u32) == 1;
    let out = n << size;
    (out, carry)
}

/// Logically shift the value `n` right by `size` places.
///
/// # Example
/// ```
/// # use emulator::cpu::shifter;
/// let n = 0b01110001;
/// let size = 5;
/// assert_eq!((0b00000011, true), shifter::lsr(n, size));
/// ```
pub fn lsr(n: u32, size: u8) -> (u32, bool) {
    if size == 0 {
        return (0, n.bit(31) == 1);
    }

    let carry = n.bit(size as u32 - 1) == 1;
    let out = n >> size;
    (out, carry)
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
/// assert_eq!((0xffffffff, false), shifter::asr(n, size));
/// ```
pub fn asr(n: u32, size: u8) -> (u32, bool) {
    if size == 0 {
        let carry = n.bit(31) == 1;
        return if carry {
            (0xffffffff, true)
        } else {
            (0, false)
        };
    }

    let carry = n.bit(size as u32 - 1) == 1;
    let out = (n as i32) >> size;
    (out as u32, carry)
}

/// Rotates the value `n` right by `size` places.
///
/// If the size is 0, `n` is shifted right one place and then bit 31 is set to the
/// value of `carry_in`.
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
        let result = (carry_in as u32) << 31 | (n >> 1);
        let carry_out = (n & 1) == 1;
        return (result, carry_out);
    }

    let carry_out = n.bit(size as u32 - 1) == 1;
    (n.rotate_right(size as u32), carry_out)
}
