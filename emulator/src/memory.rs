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

use common::errors::*;

/// Represents an addressable region of memory.
///
/// The constant `MEMSIZE` is the number of bytes in memory, and so the address space
/// runs `0..=MEMSIZE-1`.
#[derive(Debug, Clone)]
pub struct Memory<const MEMSIZE: u32> {
    pub bytes: Box<[u8]>,
}

impl<const MEMSIZE: u32> Default for Memory<MEMSIZE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const MEMSIZE: u32> Memory<MEMSIZE> {
    /// Construct a new memory area.
    pub fn new() -> Memory<MEMSIZE> {
        Memory {
            bytes: vec![0u8; MEMSIZE as usize].into_boxed_slice(),
        }
    }

    /// Returns the single byte at the specified address.
    ///
    /// # Panics
    /// If the given address is higher than the highest address in this memory.
    #[inline]
    pub fn read_byte(&self, addr: u32) -> EmuResult<u8> {
        if addr >= MEMSIZE {
            return Err(EmuError::AddrOutOfRange {
                addr: addr as u32,
                memsize: MEMSIZE as u32,
            });
        }
        Ok(self.bytes[addr as usize])
    }

    /// Sets the value of the single byte at the specified address.
    ///
    /// # Panics
    /// If the given address is higher than the highest address in this memory.
    #[inline]
    pub fn write_byte(&mut self, addr: u32, byte: u8) -> EmuResult<()> {
        if addr >= MEMSIZE {
            return Err(EmuError::AddrOutOfRange {
                addr: addr as u32,
                memsize: MEMSIZE as u32,
            });
        }
        self.bytes[addr as usize] = byte;
        Ok(())
    }

    /// Returns the four bytes beginning at the specified address as a 32-bit integer.
    ///
    /// This method assumes *little-endian* encoding.
    ///
    /// # Panics
    /// If any of the requested addresses are higher than the highest address in this memory.
    pub fn read_word(&self, addr: u32) -> EmuResult<u32> {
        if addr + 3 >= MEMSIZE {
            return Err(EmuError::AddrOutOfRange {
                addr: addr as u32,
                memsize: MEMSIZE as u32,
            });
        }

        let addr = addr as usize;
        let b0 = self.bytes[addr] as u32;
        let b1 = (self.bytes[addr + 1] as u32) << 8;
        let b2 = (self.bytes[addr + 2] as u32) << 16;
        let b3 = (self.bytes[addr + 3] as u32) << 24;
        Ok(b0 | b1 | b2 | b3)
    }

    /// Sets the four bytes beginning at the specified address based on the value of a 32-bit integer.
    ///
    /// This method assumes *little-endian* encoding.
    ///
    /// # Panics
    /// If any of the requested addresses are higher than the highest address in this memory.
    pub fn write_word(&mut self, addr: u32, word: u32) -> EmuResult<()> {
        if addr >= MEMSIZE {
            return Err(EmuError::AddrOutOfRange {
                addr: addr as u32,
                memsize: MEMSIZE as u32,
            });
        }

        let addr = addr as usize;
        self.bytes[addr] = (word & 0xff) as u8;
        self.bytes[addr + 1] = ((word & 0xff00) >> 8) as u8;
        self.bytes[addr + 2] = ((word & 0xff0000) >> 16) as u8;
        self.bytes[addr + 3] = ((word & 0xff000000) >> 24) as u8;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[fixture]
    fn memory() -> Memory<32> {
        let mut bytes = [0u8; 32];
        for i in 0..32 {
            bytes[i] = i as u8;
        }
        Memory {
            bytes: Box::new(bytes),
        }
    }

    #[rstest]
    fn test_read_byte_ok(memory: Memory<32>) {
        let byte = memory.read_byte(4);
        assert_eq!(Ok(4), byte);
    }

    #[rstest]
    fn test_read_word_ok(memory: Memory<32>) {
        let word = memory.read_word(4);
        assert_eq!(Ok(0x07060504), word);
    }

    #[rstest]
    fn test_write_byte_ok(mut memory: Memory<32>) {
        memory.write_byte(2, 0xab).expect("writing should not fail");
        assert_eq!(Ok(0xab), memory.read_byte(2));
    }

    #[rstest]
    fn test_write_word_ok(mut memory: Memory<32>) {
        memory
            .write_word(2, 0xaabbccdd)
            .expect("writing should not fail");
        assert_eq!(Ok(0xaabbccdd), memory.read_word(2));
    }
}
