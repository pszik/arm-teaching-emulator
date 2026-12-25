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

use crate::widgets::*;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use emulator::{ArmEmulator, EmuState, errors::EmuError};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};
use std::time::Duration;

fn display_state(state: &EmuState) -> &str {
    match state {
        EmuState::Halted => "Halted",
        EmuState::Running => "Running",
        EmuState::Paused { prev: _ } => "Paused",
        EmuState::AwaitingInput { prev: _ }
        | EmuState::AwaitingNumOutput { n: _, prev: _ }
        | EmuState::AwaitingStrOutput { s: _, prev: _ } => "Awaiting I/O",
        EmuState::Terminated => "Terminated",
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum FocusTarget {
    Cpu,
    Code,
    Memory,
    Terminal,
}

impl FocusTarget {
    fn next(&self) -> FocusTarget {
        match self {
            FocusTarget::Cpu => FocusTarget::Code,
            FocusTarget::Code => FocusTarget::Memory,
            FocusTarget::Memory => FocusTarget::Terminal,
            FocusTarget::Terminal => FocusTarget::Cpu,
        }
    }
}

struct AppState {
    focus: FocusTarget,
    terminal_buffer: String,
    code_scroll: u16,
    memory_scroll: u16,
    terminal_scroll: u16,
}

impl AppState {
    fn new() -> AppState {
        AppState {
            focus: FocusTarget::Terminal,
            terminal_buffer: String::new(),
            code_scroll: 0,
            memory_scroll: 0,
            terminal_scroll: 0,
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
            let snapshot = self.emulator.snapshot();
            let pc = snapshot.registers[15];
            let pc_line = snapshot
                .byte_map
                .line(pc)
                .unwrap_or(self.state.code_scroll as u32);
            self.state.code_scroll = pc_line as u16;

            match self.emulator.state() {
                EmuState::AwaitingStrOutput { s, prev: _ } => {
                    for mut c in s.chars() {
                        if c != '\n' && c != '\t' && (c < 32 as char || c > 126 as char) {
                            c = '\u{fffd}';
                        }
                        self.state.terminal_buffer.push(c);
                    }
                    self.emulator.resume();
                }
                EmuState::AwaitingNumOutput { n, prev: _ } => {
                    let s = n.to_string();
                    self.state.terminal_buffer.push_str(&s);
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
        if event::poll(Duration::from_micros(33333 /* approx 30fps */))? {
            match event::read()? {
                Event::Key(ke) => self.handle_key_event(ke)?,
                Event::Mouse(_) => (),
                _ => (),
            }
        }

        Ok(())
    }

    fn handle_key_event(&mut self, event: KeyEvent) -> std::io::Result<()> {
        if event.code == KeyCode::Char('c') && event.modifiers.contains(KeyModifiers::CONTROL) {
            // SIGINT
            self.running = false;
            return Ok(());
        }

        if event.kind != KeyEventKind::Press {
            return Ok(());
        }

        if let EmuState::AwaitingInput { prev: _ } = self.emulator.state() {
            return self.handle_key_event_awaiting_input(event);
        }

        match event.code {
            KeyCode::Char('q') => {
                self.running = false;
            }
            KeyCode::Tab => {
                self.state.focus = self.state.focus.next();
            }
            KeyCode::Up => match self.state.focus {
                FocusTarget::Code => {
                    self.state.code_scroll = self.state.code_scroll.saturating_sub(1)
                }
                FocusTarget::Memory => {
                    self.state.memory_scroll = self.state.memory_scroll.saturating_sub(1)
                }
                FocusTarget::Terminal => {
                    self.state.terminal_scroll = self.state.terminal_scroll.saturating_sub(1)
                }
                _ => (),
            },
            KeyCode::Down => match self.state.focus {
                FocusTarget::Code => {
                    self.state.code_scroll = self.state.code_scroll.saturating_add(1)
                }
                FocusTarget::Memory => {
                    self.state.memory_scroll = self.state.memory_scroll.saturating_add(1)
                }
                FocusTarget::Terminal => {
                    self.state.terminal_scroll = self.state.terminal_scroll.saturating_add(1)
                }
                _ => (),
            },
            _ => match self.emulator.state() {
                EmuState::Halted => self.handle_key_event_halted(event)?,
                EmuState::Running => self.handle_key_event_running(event)?,
                EmuState::Paused { prev: _ } => self.handle_key_event_paused(event)?,
                EmuState::AwaitingInput { prev: _ } => {
                    self.handle_key_event_awaiting_input(event)?
                }
                EmuState::Terminated => self.handle_key_event_terminated(event)?,
                _ => (), // no unique key events when awaiting output
            },
        }

        Ok(())
    }

    fn handle_key_event_halted(&mut self, event: KeyEvent) -> std::io::Result<()> {
        match event.code {
            KeyCode::Char('r') => {
                self.emulator.start();
                if let Err(err) = self.emulator.run() {
                    self.write_error_to_terminal(err);
                }
            }
            KeyCode::Char('s') => {
                self.emulator.start();
                if let Err(err) = self.emulator.step() {
                    self.write_error_to_terminal(err);
                }
            }
            _ => (),
        }
        Ok(())
    }

    fn handle_key_event_running(&mut self, event: KeyEvent) -> std::io::Result<()> {
        match event.code {
            KeyCode::Char('h') => {
                self.emulator.halt();
            }
            KeyCode::Char('p') => {
                self.emulator.pause();
            }
            KeyCode::Char('s') => {
                if let Err(e) = self.emulator.step() {
                    self.write_error_to_terminal(e);
                }
            }
            _ => (),
        }
        Ok(())
    }

    fn handle_key_event_paused(&mut self, event: KeyEvent) -> std::io::Result<()> {
        match event.code {
            KeyCode::Char('h') => {
                self.emulator.halt();
            }
            KeyCode::Char('r') => {
                self.emulator.resume();
                if let Err(err) = self.emulator.run() {
                    self.write_error_to_terminal(err);
                }
            }
            KeyCode::Char('s') => {
                self.emulator.resume();
                if let Err(e) = self.emulator.step() {
                    self.write_error_to_terminal(e);
                }
            }
            _ => (),
        }
        Ok(())
    }

    fn handle_key_event_awaiting_input(&mut self, event: KeyEvent) -> std::io::Result<()> {
        if let Some(c) = event.code.as_char() {
            self.state.terminal_buffer.push(c);
            self.emulator.provide_input(c);
            self.emulator.resume();
        } else if let KeyCode::Enter = event.code {
            self.state.terminal_buffer.push('\n');
            self.emulator.provide_input('\n');
            self.emulator.resume();
        }

        Ok(())
    }

    fn handle_key_event_terminated(&mut self, event: KeyEvent) -> std::io::Result<()> {
        if event.code == KeyCode::Char('R') {
            self.emulator.reset();
            self.state.terminal_buffer.clear();
        }
        Ok(())
    }

    fn write_error_to_terminal(&mut self, err: EmuError) {
        let snapshot = self.emulator.snapshot();
        let msg = format!("\n{:010x}: {err}", snapshot.registers[15]);
        self.state.terminal_buffer.push_str(&msg);
        self.emulator.halt();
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

        if area.width < 61 || area.height < 35 {
            let txt = Paragraph::new("UNARMEd requires terminal size to be at least 61x35!".bold());
            txt.block(block).render(area, buf);
            return;
        }

        let rows = Layout::vertical([
            Constraint::Min(22),
            Constraint::Length(10),
            Constraint::Length(1),
        ])
        .split(block.inner(area));

        let cols = Layout::horizontal([Constraint::Length(23), Constraint::Min(36)]).split(rows[0]);

        let regs = RegisterPane::new(
            snapshot.registers,
            snapshot.flags,
            self.state.focus == FocusTarget::Cpu,
        );
        regs.render(cols[0], buf);

        let code_mem = Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(cols[1]);

        let codeview = CodeView::new(
            snapshot.program_text,
            self.state.code_scroll,
            self.state.focus == FocusTarget::Code,
        );
        codeview.render(code_mem[0], buf);

        let memview = MemoryView::new(
            snapshot.memory,
            self.state.memory_scroll as usize,
            self.state.focus == FocusTarget::Memory,
        );
        memview.render(code_mem[1], buf);

        let terminal = Terminal::new(
            self.state.focus == FocusTarget::Terminal,
            &self.state.terminal_buffer,
            self.state.terminal_scroll,
        );
        terminal.render(rows[1], buf);

        let help = HelpRow::new(self.emulator.state().clone());
        help.render(rows[2], buf);

        block.render(area, buf);
    }
}
