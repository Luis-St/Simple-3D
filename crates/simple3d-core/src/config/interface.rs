//! How much of the program the window shows at once.

use serde::{Deserialize, Serialize};

/// Whether the window offers what fits what is selected, or everything there is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Interface {
    /// One row of tools that follows the selection, the shapes in the toolbar only, and the document's
    /// rarer settings folded away. What a new installation starts in.
    #[default]
    Simple,
    /// Every tool under its tab, and every panel.
    Advanced,
}

impl Interface {
    pub const ALL: [Interface; 2] = [Interface::Simple, Interface::Advanced];

    pub fn label(self) -> &'static str {
        match self {
            Interface::Simple => "Simple",
            Interface::Advanced => "Advanced",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Interface::Simple => "Only the tools that fit what is selected; the rest are under More",
            Interface::Advanced => "Every tool under its tab, and every panel",
        }
    }

    pub fn other(self) -> Interface {
        match self {
            Interface::Simple => Interface::Advanced,
            Interface::Advanced => Interface::Simple,
        }
    }

    /// What a settings file written before there was a choice reads as: the window its user knows.
    pub(crate) fn of_older_files() -> Interface {
        Interface::Advanced
    }
}
