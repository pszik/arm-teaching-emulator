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

use std::{fmt::Display, time::Duration};

use crate::widgets::*;
use crossterm::event::{
    self,
    Event::{self, Key},
    KeyCode, KeyEvent, KeyEventKind,
};
use emulator::{ArmEmulator, EmuState};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    symbols::border,
    text::Line,
    widgets::{Block, Widget},
};

fn display_state(state: &EmuState) -> &str {
    match state {
        EmuState::Halted => "Halted",
        EmuState::Running => "Running",
        EmuState::Paused => "Paused",
        EmuState::AwaitingInput
        | EmuState::AwaitingNumOutput(_)
        | EmuState::AwaitingStrOutput(_) => "Awaiting I/O",
        EmuState::Terminated => "Terminated",
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum FocusTarget {
    CPU,
    Code,
    Memory,
    Terminal,
}

impl FocusTarget {
    fn next(&self) -> FocusTarget {
        match self {
            FocusTarget::CPU => FocusTarget::Code,
            FocusTarget::Code => FocusTarget::Memory,
            FocusTarget::Memory => FocusTarget::Terminal,
            FocusTarget::Terminal => FocusTarget::CPU,
        }
    }
}

struct AppState {
    focus: FocusTarget,
    terminal_buffer: Vec<u8>,
}

impl AppState {
    fn new() -> AppState {
        AppState {
            focus: FocusTarget::Terminal,
            terminal_buffer: Vec::new(),
        }
    }
}

pub struct UnarmedApp {
    running: bool,
    emulator: ArmEmulator,
    state: AppState,
}

impl UnarmedApp {
    pub fn new(emulator: ArmEmulator) -> UnarmedApp {
        UnarmedApp {
            running: false,
            emulator,
            state: AppState::new(),
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        self.running = true;
        while self.running {
            match self.emulator.state() {
                EmuState::AwaitingStrOutput(txt) => {
                    for mut c in txt.chars() {
                        if c < 32 as char || c > 126 as char {
                            c = '\u{fffd}';
                        }
                        let mut bs = [0u8; 6];
                        c.encode_utf8(&mut bs);
                        for b in bs {
                            self.state.terminal_buffer.push(b);
                        }
                    }
                    self.emulator.resume();
                }
                EmuState::AwaitingNumOutput(n) => {
                    let s = n.to_string();
                    for b in s.bytes() {
                        self.state.terminal_buffer.push(b);
                    }
                    self.emulator.resume();
                }
                _ => (),
            }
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
                if *self.emulator.state() == EmuState::Halted {
                    self.emulator.start();
                }
                if let Err(e) = self.emulator.step() {
                    println!("{e}");
                }
            }
            KeyCode::Char('R') => {
                if *self.emulator.state() == EmuState::Terminated {
                    self.emulator.reset();
                }
            }
            KeyCode::Tab => self.state.focus = self.state.focus.next(),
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

        let title_text = format!(" UNARMEd [{}] ", display_state(self.emulator.state()));
        let title = Line::from(title_text.bold());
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

        let regs = RegisterPane::new(
            snapshot.registers,
            snapshot.flags,
            self.state.focus == FocusTarget::CPU,
        );
        regs.render(cols[0], buf);

        let memview = MemoryView::new(snapshot.memory, self.state.focus == FocusTarget::Memory);
        memview.render(code_mem[1], buf);

        let terminal = Terminal::new(
            self.state.focus == FocusTarget::Terminal,
            &self.state.terminal_buffer,
        );
        terminal.render(rows[1], buf);

        let help = HelpRow::new(self.emulator.state().clone());
        help.render(rows[2], buf);

        block.render(area, buf);
    }
}
