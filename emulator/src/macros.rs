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

/// Extracts the value of a specified bit or bit range from a 32-bit value.
///
/// # Examples
/// ```
/// # #[macro_use] extern crate emulator;
/// # fn main() {
/// let n: u32 = 0x12345678;
/// let bs = bits!(n, 7:4);
/// assert_eq!(0x7, bs);
/// let b = bits!(n, 3);
/// assert_eq!(1, b);
/// # }
/// ```
#[macro_export]
macro_rules! bits {
    ($val:expr, $hi:literal:$lo:literal) => {
        (($val) >> $lo) & (u32::MAX >> (31 - ($hi - $lo)))
    };
    ($val:expr, $idx:expr) => {
        (($val) >> ($idx)) & 1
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
        assert_eq!(0b110, bits!(n, 2:0));
        assert_eq!(0b0101, bits!(n, 5:2));
        assert_eq!(n, bits!(n, 31:0));
        assert_eq!(0xf, bits!(0xf0000000, 31:28))
    }
}
