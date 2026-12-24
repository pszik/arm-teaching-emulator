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

use ratatui::{
    style::Style,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Scrollbar, ScrollbarState, StatefulWidget, Widget, Wrap},
};

pub struct Terminal<'a> {
    focus: bool,
    buffer: &'a str,
    y_scroll: u16,
}

impl<'a> Terminal<'a> {
    pub fn new(focus: bool, buffer: &'a str, y_scroll: u16) -> Terminal<'a> {
        Terminal {
            focus,
            buffer,
            y_scroll,
        }
    }
}

impl<'a> Widget for &Terminal<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let block_title = if self.focus {
            " [Terminal] "
        } else {
            " Terminal "
        };
        let border_style = if self.focus {
            border::THICK
        } else {
            border::PLAIN
        };
        let block_style = if self.focus {
            Style::default().bold()
        } else {
            Style::default()
        };

        let block = Block::bordered()
            .border_style(block_style)
            .border_set(border_style)
            .title(Line::from(block_title))
            .padding(ratatui::widgets::Padding {
                left: 1,
                right: 1,
                top: 0,
                bottom: 0,
            });

        let buf_lines: Vec<Line> = self.buffer.lines().map(Line::from).collect();
        let line_count = buf_lines.len();
        let content = Text::from(buf_lines);
        let content_display = Paragraph::new(content)
            .block(block)
            .scroll((self.y_scroll, 0))
            .wrap(Wrap { trim: true });
        content_display.render(area, buf);

        let scrollbar = Scrollbar::new(ratatui::widgets::ScrollbarOrientation::VerticalRight);
        let mut scrollbar_state = ScrollbarState::new(line_count).position(self.y_scroll as usize);
        scrollbar.render(area, buf, &mut scrollbar_state);
    }
}
