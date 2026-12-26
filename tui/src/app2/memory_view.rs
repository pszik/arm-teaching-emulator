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
use ratatui::{
    layout::Constraint,
    style::Style,
    symbols::border,
    widgets::{
        Block, Padding, Row, Scrollbar, ScrollbarState, StatefulWidget, Table, TableState, Widget,
    },
};

pub struct MemoryView<'a> {
    focus: bool,
    memory: &'a Memory,
    scroll_position: u32,
}

pub fn widget<'a>(focus: bool, memory: &'a Memory, scroll_position: u32) -> MemoryView<'a> {
    MemoryView {
        focus,
        memory,
        scroll_position,
    }
}

impl<'a> Widget for &MemoryView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let total_rows = self.memory.memsize() / 8;
        let final_row_length = self.memory.memsize() % 8;
        let viewable_rows = area.height as u32 - 1;
        let (start, end) = if self.scroll_position < viewable_rows {
            (0, viewable_rows)
        } else if self.scroll_position >= total_rows - 3 {
            (total_rows - viewable_rows, total_rows)
        } else {
            (
                self.scroll_position - (viewable_rows - 3),
                self.scroll_position + 2,
            )
        };

        let rows: Vec<Row<'_>> = (start..=end)
            .map(|i| {
                let addr = i as usize * 8;

                let bytes = self.memory.bytes();
                let byte_string = format!(
                    "{:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} ",
                    bytes[addr + 0],
                    bytes[addr + 1],
                    bytes[addr + 2],
                    bytes[addr + 3],
                    bytes[addr + 4],
                    bytes[addr + 5],
                    bytes[addr + 6],
                    bytes[addr + 7],
                );

                Row::new(vec![format!("{addr:08x}"), byte_string])
            })
            .collect();

        let table_constraints = [
            Constraint::Fill(1),
            Constraint::Fill(2),
            Constraint::Fill(2),
        ];

        let block = Block::bordered()
            .title(" [2] Memory ")
            .padding(Padding {
                top: 0,
                bottom: 0,
                left: 1,
                right: 1,
            })
            .border_style(if self.focus {
                Style::default().bold()
            } else {
                Style::default()
            })
            .border_set(if self.focus {
                border::THICK
            } else {
                border::PLAIN
            });

        let table = Table::new(rows, table_constraints)
            .header(Row::new(vec!["Address", "Bytes", "ASCII"]).style(Style::new().bold()))
            .block(block);
        let mut table_state = TableState::new().with_offset(self.scroll_position as usize);
        StatefulWidget::render(&table, area, buf, &mut table_state);

        let scrollbar = Scrollbar::new(ratatui::widgets::ScrollbarOrientation::VerticalRight);
        let mut scrollbar_state =
            ScrollbarState::new(total_rows as usize).position(self.scroll_position as usize);
        scrollbar.render(area, buf, &mut scrollbar_state);
    }
}
