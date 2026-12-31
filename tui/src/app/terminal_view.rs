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

//! The terminal view displays input and output.

use ratatui::{
    style::Style,
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Scrollbar, ScrollbarState, StatefulWidget, Widget, Wrap},
};

pub struct TerminalView<'a> {
    focus: bool,
    buffer: &'a str,
    scroll_position: u32,
}

pub fn widget<'a>(focus: bool, buffer: &'a str, scroll_position: u32) -> TerminalView<'a> {
    TerminalView {
        focus,
        buffer,
        scroll_position,
    }
}

impl<'a> Widget for &TerminalView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let content: Vec<Line> = self.buffer.lines().map(Line::from).collect();
        let content_len = content.len();

        let block = Block::bordered()
            .title(" [3] Terminal ")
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

        Paragraph::new(content)
            .block(block)
            .scroll((self.scroll_position as u16, 0))
            .wrap(Wrap::default())
            .render(area, buf);

        let scrollbar = Scrollbar::new(ratatui::widgets::ScrollbarOrientation::VerticalRight);
        let mut scrollbar_state =
            ScrollbarState::new(content_len).position(self.scroll_position as usize);
        scrollbar.render(area, buf, &mut scrollbar_state);
    }
}
