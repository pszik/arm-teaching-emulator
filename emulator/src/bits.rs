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

pub trait ExtractBits {
    fn bit(&self, idx: Self) -> Self;
    fn bits(&self, hi: Self, lo: Self) -> Self;
}

impl ExtractBits for u32 {
    #[inline]
    fn bit(&self, idx: u32) -> u32 {
        (self >> idx) & 1
    }

    #[inline]
    fn bits(&self, hi: u32, lo: u32) -> u32 {
        (self >> lo) & (u32::MAX >> (31 - (hi - lo)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_bits_u32_single() {
        assert_eq!(1, 0b1101.bit(2));
    }

    #[test]
    fn test_extract_bits_u32_multiple() {
        assert_eq!(0b111, 0b00111100.bits(4, 2));
    }
}
