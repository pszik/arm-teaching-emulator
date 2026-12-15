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

use crate::widgets::RegisterPane;
use crossterm::event::{self, Event, KeyEventKind};
use emulator::ArmEmulator;
use ratatui::{
    DefaultTerminal, Frame,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::Line,
    widgets::{Block, Widget},
};

pub struct UnarmedApp {
    running: bool,
    emulator: ArmEmulator,
}

impl UnarmedApp {
    pub fn new(emulator: ArmEmulator) -> UnarmedApp {
        UnarmedApp {
            running: false,
            emulator,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        match event::read()? {
            Event::Key(event) if event.kind == KeyEventKind::Press => {
                self.running = false;
            }
            _ => (),
        };
        Ok(())
    }
}

impl Widget for &UnarmedApp {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let snapshot = self.emulator.snapshot();

        let title = Line::from(" UNARMEd ".bold());
        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);
        block.render(area, buf);

        let regs = RegisterPane::from(*snapshot.registers);
        regs.render(Rect::new(1, 1, 16, 19), buf);
    }
}
