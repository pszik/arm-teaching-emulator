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

use crate::errors::*;

pub trait Bus {
    /// Returns the single byte at the specified address.
    fn read_byte(&self, addr: u32) -> EmuResult<u8>;
    /// Returns the four bytes beginning at the specified address as a 32-bit integer.
    ///
    /// This method assumes *little-endian* encoding.
    fn read_word(&self, addr: u32) -> EmuResult<u32>;
    /// Sets the value of the single byte at the specified address.
    fn write_byte(&mut self, addr: u32, value: u8) -> EmuResult<()>;
    /// Sets the four bytes beginning at the specified address based on the value of a 32-bit integer.
    ///
    /// This method assumes *little-endian* encoding.
    fn write_word(&mut self, addr: u32, value: u32) -> EmuResult<()>;
}

/// Represents an addressable region of memory.
#[derive(Debug, Clone)]
pub struct Memory {
    bytes: Box<[u8]>,
    memsize: u32,
}

impl Default for Memory {
    /// The default memory size is 4MB.
    fn default() -> Self {
        Self::new(4 * 1024 * 1024)
    }
}

impl Memory {
    /// Construct a new memory area.
    pub fn new(memsize: u32) -> Memory {
        Memory {
            bytes: vec![0u8; memsize as usize].into_boxed_slice(),
            memsize,
        }
    }

    /// Returns the actual bytes in memory.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns the total number of bytes in memory.
    pub fn memsize(&self) -> u32 {
        self.memsize
    }

    /// Overwrite all the bytes in memory with zeroes.
    pub fn reset(&mut self) {
        self.bytes.fill(0);
    }
}

impl Bus for Memory {
    fn read_byte(&self, addr: u32) -> EmuResult<u8> {
        if addr >= self.memsize {
            return Err(EmuError::AddrOutOfRange {
                addr,
                memsize: self.memsize,
            });
        }
        Ok(self.bytes[addr as usize])
    }

    fn write_byte(&mut self, addr: u32, byte: u8) -> EmuResult<()> {
        if addr >= self.memsize {
            return Err(EmuError::AddrOutOfRange {
                addr,
                memsize: self.memsize,
            });
        }
        self.bytes[addr as usize] = byte;
        Ok(())
    }

    fn read_word(&self, addr: u32) -> EmuResult<u32> {
        if addr >= self.memsize
            || addr + 1 >= self.memsize
            || addr + 2 >= self.memsize
            || addr + 3 >= self.memsize
        {
            return Err(EmuError::AddrOutOfRange {
                addr,
                memsize: self.memsize,
            });
        }

        let addr = addr as usize;
        let b0 = self.bytes[addr] as u32;
        let b1 = (self.bytes[addr + 1] as u32) << 8;
        let b2 = (self.bytes[addr + 2] as u32) << 16;
        let b3 = (self.bytes[addr + 3] as u32) << 24;
        Ok(b0 | b1 | b2 | b3)
    }

    fn write_word(&mut self, addr: u32, word: u32) -> EmuResult<()> {
        if addr >= self.memsize
            || addr + 1 >= self.memsize
            || addr + 2 >= self.memsize
            || addr + 3 >= self.memsize
        {
            return Err(EmuError::AddrOutOfRange {
                addr,
                memsize: self.memsize,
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
    fn memory() -> Memory {
        let mut bytes = [0u8; 32];
        for i in 0..32 {
            bytes[i] = i as u8;
        }
        Memory {
            bytes: Box::new(bytes),
            memsize: 32,
        }
    }

    #[rstest]
    fn test_read_byte_ok(memory: Memory) {
        let byte = memory.read_byte(4);
        assert_eq!(Ok(4), byte);
    }

    #[rstest]
    fn test_read_byte_nok(memory: Memory) {
        let byte = memory.read_byte(44);
        assert!(byte.is_err());
    }

    #[rstest]
    fn test_read_word_ok(memory: Memory) {
        let word = memory.read_word(4);
        assert_eq!(Ok(0x07060504), word);
    }

    #[rstest]
    fn test_read_word_nok(memory: Memory) {
        let mut word = memory.read_word(29);
        assert!(word.is_err());
        word = memory.read_word(30);
        assert!(word.is_err());
        word = memory.read_word(31);
        assert!(word.is_err());
        word = memory.read_word(32);
        assert!(word.is_err());
    }

    #[rstest]
    fn test_write_byte_ok(mut memory: Memory) {
        memory.write_byte(2, 0xab).expect("writing should not fail");
        assert_eq!(Ok(0xab), memory.read_byte(2));
    }

    #[rstest]
    fn test_write_byte_nok(mut memory: Memory) {
        let result = memory.write_byte(42, 0);
        assert!(result.is_err());
    }

    #[rstest]
    fn test_write_word_ok(mut memory: Memory) {
        memory
            .write_word(2, 0xaabbccdd)
            .expect("writing should not fail");
        assert_eq!(Ok(0xaabbccdd), memory.read_word(2));
    }

    #[rstest]
    fn test_write_word_nok(mut memory: Memory) {
        let mut result = memory.write_word(29, 0);
        assert!(result.is_err());
        result = memory.write_word(30, 0);
        assert!(result.is_err());
        result = memory.write_word(31, 0);
        assert!(result.is_err());
        result = memory.write_word(32, 0);
        assert!(result.is_err());
    }
}
