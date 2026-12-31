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

//! The help view shows a single-line summary of keyboard controls for the current state.

use emulator::EmuState;
use ratatui::{
    layout::HorizontalAlignment,
    widgets::{Paragraph, Widget},
};

pub struct HelpView<'a> {
    emu_state: &'a EmuState,
}

pub fn widget<'a>(emu_state: &'a EmuState) -> HelpView<'a> {
    HelpView { emu_state }
}

impl<'a> Widget for &HelpView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let text = match self.emu_state {
            EmuState::Halted => {
                "[r]un | [s]tep | [Tab] change focus | [\u{2191}\u{2193}] scroll | [q]uit"
            }
            EmuState::Running => {
                "[p]ause | [Tab] change focus | [\u{2191}\u{2193}] scroll | [h]alt | [q]uit"
            }
            EmuState::Paused => {
                "[r]esume | [s]tep | [Tab] change focus | [\u{2191}\u{2193}] scroll | [q]uit"
            }
            EmuState::AwaitingInput { prev: _ } => "<awaiting terminal input>",
            EmuState::AwaitingNumOutput { n: _, prev: _ }
            | EmuState::AwaitingStrOutput { s: _, prev: _ } => {
                "[Tab] change focus | [\u{2191}\u{2193}] scroll | [h]alt | [q]uit"
            }
            EmuState::Terminated => {
                "[R]eset | [Tab] change focus | [\u{2191}\u{2193}] scroll | [q]uit"
            }
        };
        Paragraph::new(text)
            .alignment(HorizontalAlignment::Center)
            .render(area, buf);
    }
}
