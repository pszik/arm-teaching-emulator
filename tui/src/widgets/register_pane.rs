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

use emulator::cpu::Flags;
use ratatui::{
    style::Style,
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Widget},
};

pub struct RegisterPane<'a> {
    registers: &'a [u32; 16],
    flags: &'a Flags,
    focus: bool,
}

impl<'a> RegisterPane<'a> {
    pub fn new(registers: &'a [u32; 16], flags: &'a Flags, focus: bool) -> RegisterPane<'a> {
        RegisterPane {
            registers,
            flags,
            focus,
        }
    }
}

impl<'a> Widget for &RegisterPane<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let mut lines = Vec::new();

        #[allow(clippy::needless_range_loop)]
        for i in 0..16 {
            let reg_label = match i {
                11 => Span::styled("R11 (FP) ", Style::default().bold()),
                13 => Span::styled("R13 (SP) ", Style::default().bold()),
                14 => Span::styled("R14 (LR) ", Style::default().bold()),
                15 => Span::styled("R15 (PC) ", Style::default().bold()),
                _ => Span::styled(format!("R{i:02}      "), Style::default().bold()),
            };
            let reg_value = Span::from(format!("{:08x}", self.registers[i]));
            lines.push(Line::from(vec![reg_label, reg_value]));
        }

        lines.push(Line::from(""));

        let nzcv_label = Span::styled("N Z C V ", Style::default().bold());
        let nzcv_value = Span::from(format!(
            "  {} {} {} {} ",
            self.flags.n as u8, self.flags.z as u8, self.flags.c as u8, self.flags.v as u8
        ));
        lines.push(Line::from(vec![nzcv_label, nzcv_value]));

        let block_style = if self.focus {
            Style::default().bold()
        } else {
            Style::default()
        };
        let block_title = if self.focus { " [CPU] " } else { " CPU " };
        let block = Block::bordered()
            .padding(Padding {
                top: 1,
                left: 2,
                right: 2,
                bottom: 1,
            })
            .title(Line::from(block_title))
            .border_style(block_style);

        Paragraph::new(lines).block(block).render(area, buf);
    }
}
