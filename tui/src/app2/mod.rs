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

mod register_view;
mod terminal_view;

use emulator::{ArmEmulator, EmuState, Snapshot};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    widgets::{ScrollbarState, StatefulWidget, Widget},
};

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

    fn prev(&self) -> FocusTarget {
        match self {
            FocusTarget::Cpu => FocusTarget::Terminal,
            FocusTarget::Code => FocusTarget::Cpu,
            FocusTarget::Memory => FocusTarget::Code,
            FocusTarget::Terminal => FocusTarget::Memory,
        }
    }
}

pub struct AppState<'a> {
    focus_target: FocusTarget,
    snapshot: Snapshot<'a>,
    terminal_buffer: String,
}

pub struct UnarmedApp<'a> {
    emulator: ArmEmulator,
    running: bool,
    state: AppState<'a>,
}

impl<'a> UnarmedApp<'a> {
    pub fn run(&'a mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while self.running {
            self.state.snapshot = self.emulator.snapshot();

            self.handle_events()?;
            terminal.draw(|frame| self.draw(frame))?;
        }

        Ok(())
    }

    fn handle_events(&self) -> std::io::Result<()> {
        todo!()
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

impl<'a> Widget for &UnarmedApp<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        // configure layout
        let main_layout =
            Layout::vertical([Constraint::Min(32), Constraint::Length(1)]).split(area);
        let data_terminal_rows =
            Layout::vertical([Constraint::Min(22), Constraint::Length(10)]).split(main_layout[0]);
        let cpu_sourcemem = Layout::horizontal([Constraint::Min(21), Constraint::Fill(1)])
            .split(data_terminal_rows[0]);
        let source_memory =
            Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(cpu_sourcemem[1]);

        register_view::widget(self.state.snapshot.registers, self.state.snapshot.flags)
            .render(cpu_sourcemem[0], buf);

        let mut terminal_scroll_state =
            ScrollbarState::new(self.state.terminal_buffer.lines().count());
        terminal_view::widget(&self.state.terminal_buffer).render(
            data_terminal_rows[1],
            buf,
            &mut terminal_scroll_state,
        );
    }
}
