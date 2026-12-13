//! Which in-window popup menu is open, if any.

use rune::PopupMenuRequest;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    InspectorTarget,
    InspectorCompatibility,
    ArtworkSource,
}

#[derive(Default)]
pub struct MenuState {
    pub request: Option<PopupMenuRequest>,
    open_for: Option<Menu>,
}

impl MenuState {
    pub fn open(&mut self, menu: Menu) {
        self.open_for = Some(menu);
    }

    pub fn close(&mut self) {
        self.open_for = None;
        self.request = None;
    }

    pub fn is_open(&self, menu: Menu) -> bool {
        self.open_for == Some(menu)
    }
}
