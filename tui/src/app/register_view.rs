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

//! The register view displays the current values of the 16 general registers,
//! CPSR register, and the four flags.

use emulator::cpu::cpsr::CPSR;
use ratatui::{
    style::{Style, Stylize},
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Widget},
};

pub struct RegisterView<'a> {
    focus: bool,
    registers: &'a [u32; 16],
    cpsr: &'a CPSR,
}

pub fn widget<'a>(focus: bool, registers: &'a [u32; 16], cpsr: &'a CPSR) -> RegisterView<'a> {
    RegisterView {
        focus,
        registers,
        cpsr,
    }
}

impl<'a> Widget for &RegisterView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let mut register_values = Vec::new();
        for i in 0..16 {
            let row = match i {
                11 => Line::from(vec![
                    "R11 (FP) ".bold(),
                    Span::from(format!("{:08x}", self.registers[11])),
                ]),
                13 => Line::from(vec![
                    "R13 (SP) ".bold(),
                    Span::from(format!("{:08x}", self.registers[13])),
                ]),
                14 => Line::from(vec![
                    "R14 (LR) ".bold(),
                    Span::from(format!("{:08x}", self.registers[14])),
                ]),
                15 => Line::from(vec![
                    "R15 (PC) ".bold(),
                    Span::from(format!("{:08x}", self.registers[15])),
                ]),
                _ => Line::from(vec![
                    Span::from(format!("R{:02}      ", i)).bold(),
                    Span::from(format!("{:08x}", self.registers[i])),
                ]),
            };
            register_values.push(row);
        }
        register_values.push(Line::from(vec![
            "CPSR     ".bold(),
            Span::from(format!("{:08x}", **self.cpsr)),
        ]));
        register_values.push(Line::from(""));
        register_values.push(Line::from(vec![
            "N Z C V ".bold(),
            Span::from(format!(
                "  {} {} {} {}",
                self.cpsr.n() as u8,
                self.cpsr.z() as u8,
                self.cpsr.c() as u8,
                self.cpsr.v() as u8,
            )),
        ]));

        let block = Block::bordered()
            .title(" [0] CPU ")
            .padding(Padding {
                top: 1,
                bottom: 1,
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
        Paragraph::new(register_values)
            .block(block)
            .render(area, buf);
    }
}
