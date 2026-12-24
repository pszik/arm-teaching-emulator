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

use ratatui::style::Style;
use ratatui::symbols::border;
use ratatui::text::Line;
use ratatui::widgets::{
    Block, Cell, Padding, Row, Scrollbar, ScrollbarState, StatefulWidget, Table, TableState, Widget,
};

pub struct CodeView<'a> {
    source_text: &'a Vec<String>,
    y_scroll: u16,
    focus: bool,
}

impl<'a> CodeView<'a> {
    pub fn new(source_text: &'a Vec<String>, y_scroll: u16, focus: bool) -> CodeView<'a> {
        CodeView {
            source_text,
            y_scroll,
            focus,
        }
    }
}

impl<'a> Widget for &CodeView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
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

        let table_rows: Vec<Row<'_>> = self
            .source_text
            .iter()
            .enumerate()
            .map(|(line, src)| {
                let line = Cell::new(format!("{}", line + 1));
                let src = Cell::new(src.clone());
                Row::new(vec![line, src])
            })
            .collect();
        let table_row_count = table_rows.len();
        let table = Table::default()
            .header(
                Row::new(vec!["Line", "Source"])
                    .style(Style::default().bold())
                    .bottom_margin(1),
            )
            .rows(table_rows)
            .highlight_symbol("PC-> ")
            .row_highlight_style(Style::default().bold())
            .block(block);

        let mut table_state = TableState::new().with_selected(self.y_scroll as usize);
        StatefulWidget::render(&table, area, buf, &mut table_state);

        let scrollbar = Scrollbar::new(ratatui::widgets::ScrollbarOrientation::VerticalRight);
        let mut scrollbar_state =
            ScrollbarState::new(table_row_count).position(self.y_scroll as usize);
        scrollbar.render(area, buf, &mut scrollbar_state);
    }
}
