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
use ratatui::symbols::border;
use ratatui::text::Line;
use ratatui::widgets::{
    Block, Cell, Padding, Row, Scrollbar, ScrollbarState, StatefulWidget, Table, TableState, Widget,
};

fn display_byte(b: u8) -> char {
    match b {
        32..127 => b as char,
        _ => '.',
    }
}

pub struct MemoryView<'a> {
    memory: &'a Memory,
    y_scroll: usize,
    focus: bool,
}

impl<'a> MemoryView<'a> {
    pub fn new(memory: &'a Memory, y_scroll: usize, focus: bool) -> MemoryView<'a> {
        MemoryView {
            memory,
            y_scroll,
            focus,
        }
    }
}

impl<'a> Widget for &MemoryView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let mut loc = 0_usize;
        let mut rows = Vec::new();
        while loc + 8 < self.memory.memsize() as usize {
            let mut cells = Vec::new();
            let addr_cell = Cell::from(format!("{loc:#010x}"));
            cells.push(addr_cell);

            let bytes = self.memory.bytes();
            let bytes_cell = Cell::from(format!(
                "{:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x}",
                bytes[loc],
                bytes[loc + 1],
                bytes[loc + 2],
                bytes[loc + 3],
                bytes[loc + 4],
                bytes[loc + 5],
                bytes[loc + 6],
                bytes[loc + 7]
            ));
            cells.push(bytes_cell);

            let ascii_cell = Cell::from(format!(
                "{} {} {} {} {} {} {} {}",
                display_byte(bytes[loc]),
                display_byte(bytes[loc + 1]),
                display_byte(bytes[loc + 2]),
                display_byte(bytes[loc + 3]),
                display_byte(bytes[loc + 4]),
                display_byte(bytes[loc + 5]),
                display_byte(bytes[loc + 6]),
                display_byte(bytes[loc + 7])
            ));
            cells.push(ascii_cell);

            rows.push(Row::new(cells));
            loc += 8;
        }
        let row_count = rows.len();

        let block_style = if self.focus {
            Style::default().bold()
        } else {
            Style::default()
        };
        let border_style = if self.focus {
            border::THICK
        } else {
            border::PLAIN
        };

        let block_title = if self.focus { " [Memory] " } else { " Memory " };
        let block = Block::bordered()
            .title(Line::from(block_title))
            .border_set(border_style)
            .border_style(block_style)
            .padding(Padding {
                top: 0,
                left: 1,
                right: 1,
                bottom: 1,
            });
        let table = Table::default()
            .header(
                Row::new(vec!["Address", "Hex", "ASCII"])
                    .style(Style::new().bold())
                    .bottom_margin(1),
            )
            .rows(rows)
            .block(block);

        let mut table_state = TableState::default().with_offset(self.y_scroll);
        StatefulWidget::render(&table, area, buf, &mut table_state);

        let scrollbar = Scrollbar::new(ratatui::widgets::ScrollbarOrientation::VerticalRight);
        let mut scrollbar_state = ScrollbarState::new(row_count).position(self.y_scroll as usize);
        scrollbar.render(area, buf, &mut scrollbar_state);
    }
}
