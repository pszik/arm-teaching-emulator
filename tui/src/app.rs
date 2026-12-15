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

use std::time::Duration;

use crate::widgets::{HelpRow, MemoryView, RegisterPane};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use emulator::ArmEmulator;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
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
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(ke) => self.handle_key_event(ke)?,
                _ => (),
            }
        }

        Ok(())
    }

    fn handle_key_event(&mut self, event: KeyEvent) -> std::io::Result<()> {
        if event.kind != KeyEventKind::Press {
            return Ok(());
        }

        match event.code {
            KeyCode::Char('q') => {
                self.running = false;
            }
            KeyCode::Char('s') => {
                if let Err(e) = self.emulator.step() {
                    println!("{e}");
                }
            }
            _ => (),
        }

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

        let rows = Layout::vertical([
            Constraint::Min(22),
            Constraint::Length(10),
            Constraint::Length(1),
        ])
        .split(block.inner(area));

        let cols = Layout::horizontal([Constraint::Length(23), Constraint::Min(36)]).split(rows[0]);

        let code_mem = Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(cols[1]);

        let regs = RegisterPane::new(snapshot.registers, snapshot.flags);
        regs.render(cols[0], buf);

        let help = HelpRow {};
        help.render(rows[2], buf);

        let memview = MemoryView::new(snapshot.memory);
        memview.render(code_mem[1], buf);

        block.render(area, buf);
    }
}
