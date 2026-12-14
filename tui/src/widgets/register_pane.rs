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
    text::{Line, Span, Text},
    widgets::{Block, Padding, Paragraph, Widget},
};

pub struct RegisterPane {
    registers: [u32; 16],
}

impl RegisterPane {}

impl From<[u32; 16]> for RegisterPane {
    fn from(registers: [u32; 16]) -> RegisterPane {
        RegisterPane { registers }
    }
}

impl Widget for &RegisterPane {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let mut lines = Vec::new();
        for i in 0..=15 {
            let label = Span::from(format!("R{i:02}:"));
            let value = Span::from(format!("{:08x}", self.registers[i]));
            lines.push(Line::from(vec![label, value]));
        }
        let text = Text::from(lines);
        let block = Block::bordered()
            .title(Span::from(" Registers"))
            .padding(Padding {
                left: 1,
                right: 1,
                top: 1,
                bottom: 0,
            });
        let pane = Paragraph::new(text).block(block);
        pane.render(area, buf);
    }
}
