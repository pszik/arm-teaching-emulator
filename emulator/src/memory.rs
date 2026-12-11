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

/// Represents an addressable region of memory.
///
/// The constant `MEMSIZE` is the number of bytes in memory.
#[derive(Debug, Clone)]
pub struct Memory<const MEMSIZE: usize> {
    pub bytes: Box<[u8; MEMSIZE]>,
}

impl<const MEMSIZE: usize> Memory<MEMSIZE> {
    /// Construct a new memory area.
    pub fn new() -> Memory<MEMSIZE> {
        Memory {
            bytes: Box::new([0; MEMSIZE]),
        }
    }

    /// Returns the single byte at the specified address.
    ///
    /// # Panics
    /// If the given address is higher than the highest address in this memory.
    #[inline]
    pub fn read_byte(&self, addr: usize) -> u8 {
        assert!(addr < MEMSIZE, "address out of range");
        self.bytes[addr]
    }

    /// Sets the value of the single byte at the specified address.
    ///
    /// # Panics
    /// If the given address is higher than the highest address in this memory.
    #[inline]
    pub fn write_byte(&mut self, addr: usize, byte: u8) {
        assert!(addr < MEMSIZE, "address out of range");
        self.bytes[addr] = byte
    }

    /// Returns the four bytes beginning at the specified address as a 32-bit integer.
    ///
    /// This method assumes *little-endian* encoding.
    ///
    /// # Panics
    /// If any of the requested addresses are higher than the highest address in this memory.
    pub fn read_word(&self, addr: usize) -> u32 {
        assert!(addr + 3 < MEMSIZE, "address out of range");
        let b0 = self.bytes[addr] as u32;
        let b1 = (self.bytes[addr + 1] as u32) << 8;
        let b2 = (self.bytes[addr + 2] as u32) << 16;
        let b3 = (self.bytes[addr + 3] as u32) << 24;
        b0 | b1 | b2 | b3
    }

    /// Sets the four bytes beginning at the specified address based on the value of a 32-bit integer.
    ///
    /// This method assumes *little-endian* encoding.
    ///
    /// # Panics
    /// If any of the requested addresses are higher than the highest address in this memory.
    pub fn write_word(&mut self, addr: usize, word: u32) {
        assert!(addr + 3 < MEMSIZE, "address out of range");
        self.bytes[addr] = (word & 0xff) as u8;
        self.bytes[addr + 1] = ((word & 0xff00) >> 8) as u8;
        self.bytes[addr + 2] = ((word & 0xff0000) >> 16) as u8;
        self.bytes[addr + 3] = ((word & 0xff000000) >> 24) as u8;
    }
}
