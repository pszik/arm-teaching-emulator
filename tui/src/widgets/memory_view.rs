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

use emulator::memory::Memory;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Cell, Padding, Row, Table, Widget};

fn display_byte(b: u8) -> char {
    match b {
        32..127 => b as char,
        _ => '.',
    }
}

pub struct MemoryView<'a> {
    memory: &'a Memory,
}

impl<'a> MemoryView<'a> {
    pub fn new(memory: &'a Memory) -> MemoryView<'a> {
        MemoryView { memory }
    }
}

impl<'a> Widget for &MemoryView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let mut loc = 0;
        let mut rows = Vec::new();
        while loc + 8 < self.memory.memsize() {
            let mut cells = Vec::new();
            let addr_cell = Cell::from(format!("{loc:#010x}"));
            cells.push(addr_cell);

            let bytes_cell = Cell::from(format!(
                "{:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} ",
                self.memory.bytes[loc as usize],
                self.memory.bytes[loc as usize + 1],
                self.memory.bytes[loc as usize + 2],
                self.memory.bytes[loc as usize + 3],
                self.memory.bytes[loc as usize + 4],
                self.memory.bytes[loc as usize + 5],
                self.memory.bytes[loc as usize + 6],
                self.memory.bytes[loc as usize + 7]
            ));
            cells.push(bytes_cell);

            let ascii_cell = Cell::from(format!(
                "{} {} {} {} {} {} {} {} ",
                display_byte(self.memory.bytes[loc as usize]),
                display_byte(self.memory.bytes[loc as usize + 1]),
                display_byte(self.memory.bytes[loc as usize + 2]),
                display_byte(self.memory.bytes[loc as usize + 3]),
                display_byte(self.memory.bytes[loc as usize + 4]),
                display_byte(self.memory.bytes[loc as usize + 5]),
                display_byte(self.memory.bytes[loc as usize + 6]),
                display_byte(self.memory.bytes[loc as usize + 7])
            ));
            cells.push(ascii_cell);

            rows.push(Row::new(cells));
            loc += 8;
        }

        let block = Block::bordered()
            .title(Line::from(" Memory"))
            .padding(Padding {
                top: 0,
                left: 1,
                right: 1,
                bottom: 1,
            });
        let table = Table::default()
            .header(
                Row::new(vec!["Addr", "Bytes", "ASCII"])
                    .style(Style::new().bold())
                    .bottom_margin(1),
            )
            .rows(rows)
            .block(block);

        table.render(area, buf);
    }
}
