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

//! The source view displays the source text of the current program, and indicates the line
//! corresponding to the current PC value.

use ratatui::{
    layout::Constraint,
    style::Style,
    symbols::border,
    widgets::{
        Block, Padding, Row, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget,
        Table, TableState, Widget,
    },
};

pub struct SourceView<'a> {
    focus: bool,
    source: &'a Vec<String>,
    scroll_position: u32,
}

pub fn widget<'a>(focus: bool, source: &'a Vec<String>, scroll_position: u32) -> SourceView<'a> {
    SourceView {
        focus,
        source,
        scroll_position,
    }
}

impl<'a> Widget for &SourceView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let rows: Vec<Row<'_>> = self
            .source
            .iter()
            .enumerate()
            .map(|(i, line)| Row::new(vec![format!("{}", i + 1), line.clone()]))
            .collect();
        let row_count = rows.len();

        let block = Block::bordered()
            .title(" [1] Source ")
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

        let table_constraints = [Constraint::Fill(1), Constraint::Fill(4)];
        let table = Table::new(rows, table_constraints)
            .header(Row::new(vec!["Line", "Source"]).style(Style::default().bold()))
            .highlight_symbol("PC -> ")
            .row_highlight_style(Style::default().bold())
            .block(block);

        let mut table_state = TableState::new().with_selected(Some(self.scroll_position as usize));
        StatefulWidget::render(&table, area, buf, &mut table_state);

        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight);
        let mut scrollbar_state =
            ScrollbarState::new(row_count).position(self.scroll_position as usize);
        scrollbar.render(area, buf, &mut scrollbar_state);
    }
}
