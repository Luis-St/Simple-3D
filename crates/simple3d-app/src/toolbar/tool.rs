//! What a group holds: a tool with its icon, and the entries of the dropdown under it.

use super::*;
use crate::icon::Glyph;
use simple3d_core::primitive::PrimitiveSpec;

/// One entry of a tool's dropdown.
pub(crate) enum Item {
    Pick(Pick),
    Separator,
    /// The shapes of a category, each opening its own forms.
    Shapes(&'static str, Vec<&'static PrimitiveSpec>),
    /// A shape's default and its presets, in place.
    Forms(&'static PrimitiveSpec),
    /// A submenu of entries of its own.
    Menu(String, Vec<Item>),
}

/// An entry that does something.
pub(crate) struct Pick {
    pub label: String,
    /// Shown dim at the right, such as a size or a key.
    pub detail: String,
    pub hint: String,
    /// For one of a set with one in force, whether it is this one.
    pub chosen: Option<bool>,
    pub enabled: bool,
    pub action: Action,
}

impl Pick {
    pub fn new(label: impl Into<String>, action: Action) -> Self {
        let label = label.into();
        Self { label, detail: String::new(), hint: String::new(), chosen: None, enabled: true, action }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = Some(chosen);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl From<Pick> for Item {
    fn from(pick: Pick) -> Item {
        Item::Pick(pick)
    }
}

/// One feature: an icon, and under it a dropdown if there are other ways to start it.
pub(crate) struct Tool {
    pub glyph: Glyph,
    pub label: String,
    /// The short name written under the icon.
    pub caption: String,
    pub hint: String,
    pub shortcut: String,
    /// What a click does; `None` for a tool that only opens its dropdown.
    pub action: Option<Action>,
    pub items: Vec<Item>,
    pub active: bool,
    pub enabled: bool,
}

/// Related tools under one name.
pub(crate) struct Group {
    pub name: &'static str,
    pub tools: Vec<Tool>,
}

impl Group {
    pub fn new(name: &'static str, tools: Vec<Tool>) -> Group {
        Group { name, tools }
    }
}

impl Tool {
    /// The tool as an entry of a dropdown: what a click does, or its own list as a submenu.
    pub fn into_item(self) -> Item {
        match self.action {
            Some(action) => {
                Pick::new(self.label, action).detail(self.shortcut).hint(self.hint).enabled(self.enabled).into()
            }
            None => Item::Menu(self.label, self.items),
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The tool with presets that need what the tool itself needs, so they dim together.
    pub fn presets(self, picks: Vec<Pick>) -> Self {
        let enabled = self.enabled;
        self.items(picks.into_iter().map(|pick| pick.enabled(enabled).into()))
    }

    /// The tooltip: the name, its shortcut, and what it does.
    pub(super) fn tooltip(&self) -> String {
        let head =
            if self.shortcut.is_empty() { self.label.clone() } else { format!("{}  {}", self.label, self.shortcut) };
        if self.hint.is_empty() {
            head
        } else {
            format!("{head}\n{}", self.hint)
        }
    }
}
