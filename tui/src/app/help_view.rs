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

use ratatui::{
    layout::HorizontalAlignment,
    widgets::{Paragraph, Widget},
};

pub struct HelpView {}

pub fn widget() -> HelpView {
    HelpView {}
}

impl Widget for &HelpView {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        Paragraph::new(
            "[r]un | [s]tep | [Tab] change focus | [\u{2191}\u{2193}] scroll | [h]alt | [q]uit",
        )
        .alignment(HorizontalAlignment::Center)
        .render(area, buf);
    }
}
