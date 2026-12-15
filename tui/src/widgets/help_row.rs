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

use emulator::EmuState;
use ratatui::{text::Text, widgets::Widget};

pub struct HelpRow {
    state: EmuState,
}

impl HelpRow {
    pub fn new(state: EmuState) -> HelpRow {
        HelpRow { state }
    }
}

impl Widget for &HelpRow {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let help_text = match self.state {
            EmuState::AwaitingInput => "awaiting terminal input",
            EmuState::Terminated => "[R]eset | [Tab] focus | [\u{2191}\u{2193}] scroll | [q]uit",
            EmuState::Paused => "[s]tep | [r]un | [Tab] focus | [\u{2191}\u{2193}] scroll | [q]uit",
            _ => "[s]tep | [r]un | [Tab] focus | [\u{2191}\u{2193}] scroll | [q]uit",
        };
        let help = Text::from(help_text).centered();
        help.render(area, buf);
    }
}
