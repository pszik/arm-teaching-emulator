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
    text::Line,
    widgets::{Block, Paragraph, Scrollbar, ScrollbarState, StatefulWidget, Widget, Wrap},
};

pub struct TerminalView<'a> {
    focus: bool,
    buffer: &'a str,
}

pub fn widget<'a>(focus: bool, buffer: &'a str) -> TerminalView<'a> {
    TerminalView { focus, buffer }
}

impl<'a> StatefulWidget for &TerminalView<'a> {
    type State = ScrollbarState;

    fn render(
        self,
        area: ratatui::prelude::Rect,
        buf: &mut ratatui::prelude::Buffer,
        state: &mut Self::State,
    ) {
        let content: Vec<Line> = self.buffer.lines().map(Line::from).collect();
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
            .scroll((state.get_position() as u16, 0))
            .wrap(Wrap::default())
            .render(area, buf);

        let scrollbar = Scrollbar::new(ratatui::widgets::ScrollbarOrientation::VerticalRight);
        scrollbar.render(area, buf, state);
    }
}
