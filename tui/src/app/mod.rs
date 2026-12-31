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

mod help_view;
mod memory_view;
mod register_view;
mod source_view;
mod terminal_view;

use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use emulator::{ArmEmulator, EmuState};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Alignment, Constraint, HorizontalAlignment, Layout},
    style::Style,
    symbols::border,
    widgets::{Block, Paragraph, Widget},
};

/// Returns `true` if the given key code can be entered into the terminal
fn is_terminal_key(code: KeyCode) -> bool {
    if code == KeyCode::Enter {
        return true;
    }
    match code.as_char() {
        None => false,
        Some(c) => (c as u8) >= 32 && (c as u8) < 127,
    }
}

fn display_state(state: &EmuState) -> &str {
    match state {
        EmuState::Halted => "Halted",
        EmuState::Running => "Running",
        EmuState::Paused => "Paused",
        EmuState::AwaitingInput { prev: _ }
        | EmuState::AwaitingNumOutput { n: _, prev: _ }
        | EmuState::AwaitingStrOutput { s: _, prev: _ } => "Awaiting I/O",
        EmuState::Terminated => "Terminated",
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum FocusTarget {
    Cpu,
    Source,
    Memory,
    Terminal,
}

impl FocusTarget {
    fn next(&self) -> FocusTarget {
        match self {
            FocusTarget::Cpu => FocusTarget::Source,
            FocusTarget::Source => FocusTarget::Memory,
            FocusTarget::Memory => FocusTarget::Terminal,
            FocusTarget::Terminal => FocusTarget::Cpu,
        }
    }

    fn prev(&self) -> FocusTarget {
        match self {
            FocusTarget::Cpu => FocusTarget::Terminal,
            FocusTarget::Source => FocusTarget::Cpu,
            FocusTarget::Memory => FocusTarget::Source,
            FocusTarget::Terminal => FocusTarget::Memory,
        }
    }
}

pub struct AppState {
    focus_target: FocusTarget,
    source_scroll: u32,
    memory_scroll: u32,
    terminal_scroll: u32,
    terminal_buffer: String,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            focus_target: FocusTarget::Terminal,
            source_scroll: 0,
            memory_scroll: 0,
            terminal_scroll: 0,
            terminal_buffer: String::new(),
        }
    }
}

pub struct UnarmedApp {
    emulator: ArmEmulator,
    running: bool,
    state: AppState,
    clock_speed_nanos: u64,
}

impl UnarmedApp {
    pub fn new(emulator: ArmEmulator, clock_speed_nanos: u64) -> UnarmedApp {
        UnarmedApp {
            emulator,
            running: false,
            state: AppState::default(),
            clock_speed_nanos,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        self.running = true;
        while self.running {
            // app lifecycle
            match self.emulator.state() {
                EmuState::Running => {
                    if let Err(err) = self.emulator.step() {
                        let pc = self.emulator.snapshot().registers[15];
                        let msg = format!("\n{pc:08x}: {err}");
                        self.state.terminal_buffer.push_str(&msg);
                        self.emulator.halt();
                    }
                }
                EmuState::AwaitingNumOutput { n, prev: _ } => {
                    self.state.terminal_buffer.push_str(&n.to_string());
                    self.emulator.resume();
                }
                EmuState::AwaitingStrOutput { s, prev: _ } => {
                    self.state.terminal_buffer.push_str(s);
                    self.emulator.resume();
                }
                _ => (),
            }

            // update view
            self.handle_events()?;

            let snapshot = self.emulator.snapshot();
            let pc = snapshot.registers[15];
            if let Some(line) = snapshot.byte_map.line(pc) {
                self.state.source_scroll = line;
            }
            terminal.draw(|frame| self.draw(frame))?;
        }

        Ok(())
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        if event::poll(Duration::from_nanos(self.clock_speed_nanos))?
            && let Event::Key(ke) = event::read()?
        {
            self.handle_key_event(ke);
        }

        Ok(())
    }

    fn handle_key_event(&mut self, event: KeyEvent) {
        // we should always be able to quit or cycle focus even if awaiting input
        match event.code {
            KeyCode::Esc => {
                self.running = false;
                return;
            }
            KeyCode::Char('c') if event.modifiers.contains(KeyModifiers::CONTROL) => {
                self.running = false;
                return;
            }
            KeyCode::Tab => {
                if event.modifiers.contains(KeyModifiers::SHIFT) {
                    self.state.focus_target = self.state.focus_target.prev();
                } else {
                    self.state.focus_target = self.state.focus_target.next();
                }
                return;
            }
            KeyCode::BackTab => {
                self.state.focus_target = self.state.focus_target.prev();
                return;
            }
            _ => (), // contextual handling
        }

        // send printable ASCII or newline to the terminal if focused and awaiting input
        if self.state.focus_target == FocusTarget::Terminal
            && matches!(self.emulator.state(), EmuState::AwaitingInput { prev: _ })
            && is_terminal_key(event.code)
        {
            self.handle_key_event_awaiting_input(event);
            return;
        }

        match event.code {
            KeyCode::Char('q') => {
                self.running = false;
            }
            KeyCode::Char('0') => {
                self.state.focus_target = FocusTarget::Cpu;
            }
            KeyCode::Char('1') => {
                self.state.focus_target = FocusTarget::Source;
            }
            KeyCode::Char('2') => {
                self.state.focus_target = FocusTarget::Memory;
            }
            KeyCode::Char('3') => {
                self.state.focus_target = FocusTarget::Terminal;
            }
            KeyCode::Up => match self.state.focus_target {
                FocusTarget::Source => {
                    self.state.source_scroll = self.state.source_scroll.saturating_sub(1);
                }
                FocusTarget::Memory => {
                    self.state.memory_scroll = self.state.memory_scroll.saturating_sub(1)
                }
                FocusTarget::Terminal => {
                    self.state.terminal_scroll = self.state.terminal_scroll.saturating_sub(1)
                }
                _ => (),
            },
            KeyCode::Down => match self.state.focus_target {
                FocusTarget::Source => {
                    self.state.source_scroll = self.state.source_scroll.saturating_add(1);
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
                EmuState::Halted => self.handle_key_event_halted(event),
                EmuState::Running => self.handle_key_event_running(event),
                EmuState::Paused => self.handle_key_event_paused(event),
                EmuState::Terminated => self.handle_key_event_terminated(event),
                _ => (),
            },
        }
    }

    fn handle_key_event_halted(&mut self, event: KeyEvent) {
        match event.code {
            KeyCode::Char('r') => self.emulator.run(),
            KeyCode::Char('s') => match self.emulator.step() {
                Ok(_) => self.emulator.pause(),
                Err(err) => {
                    let pc = self.emulator.snapshot().registers[15];
                    let msg = format!("\n{pc:08x}: {err}");
                    self.state.terminal_buffer.push_str(&msg);
                    self.emulator.halt();
                }
            },
            KeyCode::Char('p') => self.emulator.pause(),
            _ => (),
        }
    }

    fn handle_key_event_running(&mut self, event: KeyEvent) {
        match event.code {
            KeyCode::Char('p') => self.emulator.pause(),
            KeyCode::Char('h') => self.emulator.halt(),
            _ => (),
        }
    }

    fn handle_key_event_paused(&mut self, event: KeyEvent) {
        match event.code {
            KeyCode::Char('r') => self.emulator.run(),
            KeyCode::Char('s') => match self.emulator.step() {
                Ok(_) => self.emulator.pause(),
                Err(err) => {
                    let pc = self.emulator.snapshot().registers[15];
                    let msg = format!("\n{pc:08x}: {err}");
                    self.state.terminal_buffer.push_str(&msg);
                    self.emulator.halt();
                }
            },
            KeyCode::Char('h') => self.emulator.halt(),
            _ => (),
        }
    }

    fn handle_key_event_awaiting_input(&mut self, event: KeyEvent) {
        if let Some(c) = event.code.as_char() {
            self.state.terminal_buffer.push(c);
            self.emulator.provide_input(c);
        } else if let KeyCode::Enter = event.code {
            self.state.terminal_buffer.push('\n');
            self.emulator.provide_input('\n');
        }
    }

    fn handle_key_event_terminated(&mut self, event: KeyEvent) {
        if let KeyCode::Char('R') = event.code {
            self.state.terminal_buffer.clear();
            self.emulator.reset();
        }
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

impl Widget for &UnarmedApp {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        if area.width < 80 || area.height < 36 {
            Paragraph::new("UNARMEd needs terminal to be at least 80x36")
                .block(
                    Block::bordered()
                        .title(" UNARMEd ")
                        .title_alignment(Alignment::Center),
                )
                .alignment(HorizontalAlignment::Center)
                .render(area, buf);
            return;
        }

        let snapshot = self.emulator.snapshot();

        // configure layout
        let outer_title = format!(" UNARMEd [{}] ", display_state(self.emulator.state()));
        let outer_border = Block::bordered()
            .title(outer_title)
            .title_alignment(Alignment::Center)
            .border_style(Style::default().bold())
            .border_set(border::THICK);
        let main_layout = Layout::vertical([Constraint::Min(30), Constraint::Length(1)])
            .split(outer_border.inner(area));
        let data_terminal_rows =
            Layout::vertical([Constraint::Min(22), Constraint::Length(10)]).split(main_layout[0]);
        let cpu_sourcemem = Layout::horizontal([Constraint::Length(21), Constraint::Min(50)])
            .split(data_terminal_rows[0]);
        let source_memory =
            Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(cpu_sourcemem[1]);

        register_view::widget(
            self.state.focus_target == FocusTarget::Cpu,
            snapshot.registers,
            snapshot.cpsr,
        )
        .render(cpu_sourcemem[0], buf);

        source_view::widget(
            self.state.focus_target == FocusTarget::Source,
            snapshot.program_text,
            self.state.source_scroll,
        )
        .render(source_memory[0], buf);

        memory_view::widget(
            self.state.focus_target == FocusTarget::Memory,
            snapshot.memory,
            self.state.memory_scroll,
        )
        .render(source_memory[1], buf);

        terminal_view::widget(
            self.state.focus_target == FocusTarget::Terminal,
            &self.state.terminal_buffer,
            self.state.terminal_scroll,
        )
        .render(data_terminal_rows[1], buf);

        help_view::widget(self.emulator.state()).render(main_layout[1], buf);

        outer_border.render(area, buf);
    }
}
