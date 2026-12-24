//! What the search can find, by which words, and in which order.

use crate::app::App;
use crate::toolbar::{groups_of, Action, Item, Ribbon, Tab, Tool};
use simple3d_core::keymap::Command;
use simple3d_core::primitive;
use simple3d_core::scene::GroupOp;

pub(crate) struct Entry {
    pub(crate) label: String,
    pub(crate) key: String,
    /// Other words it is found by.
    words: &'static str,
    pub(crate) enabled: bool,
    pub(crate) action: Action,
}

/// The commands the search leaves out: keys that only mean something while held or pressed again and
/// again, and the search itself.
fn is_key_only(command: Command) -> bool {
    use Command::*;
    matches!(
        command,
        SnapToGeometry
            | AddWithSettings
            | ZoomToPointer
            | NudgeLeft
            | NudgeRight
            | NudgeUp
            | NudgeDown
            | NudgeAway
            | NudgeToward
            | CommandSearch
    )
}

/// What other programs, and everyday language, call it.
fn words(action: &Action) -> &'static str {
    use Command::*;
    match action {
        Action::Run(command) => match command {
            HoleTool => "bore screw countersink counterbore",
            RoundEdges => "fillet chamfer smooth corner",
            ModePushPull => "extrude extend",
            ModeRevolve => "lathe turn spin",
            Sketch => "draw outline 2d line",
            ToggleNegative => "hole subtract cut",
            CutOnFace => "slice halve split",
            SplitIntoPieces => "divide",
            Pattern => "array repeat copies circular linear",
            Duplicate => "copy clone",
            Mirror => "flip reflect symmetry",
            AlignDistribute => "centre center line up space",
            OntoFace => "place attach",
            MeasureTool => "distance ruler length angle",
            ToggleSection => "inside clip cross",
            ModeResize => "size stretch dimensions",
            ModeScale => "size factor bigger smaller",
            ModeRotate => "turn angle",
            ModeBrush => "sculpt",
            SimplifyMesh => "reduce decimate triangles",
            Export => "stl 3mf obj ply print slicer",
            Import => "stl 3mf obj ply load",
            FrameAll => "zoom fit center",
            FrameSelection => "zoom fit",
            AddWorkplane => "construction plane grid",
            _ => "",
        },
        Action::Combine(GroupOp::Union) => "join merge add combine boolean",
        Action::Combine(GroupOp::Difference) => "subtract cut remove boolean",
        Action::Combine(GroupOp::Intersection) => "common overlap boolean",
        Action::AddPrimitive(type_id, _) => match *type_id {
            "box" => "cube block",
            "cylinder" => "rod",
            "sphere" => "ball",
            "torus" => "donut",
            "tube" => "pipe",
            "wedge" => "ramp",
            "threaded_rod" => "screw bolt thread",
            "hex_nut" => "bolt",
            _ => "",
        },
        _ => "",
    }
}

/// Everything the search can run, each once.
pub(crate) fn entries(app: &App) -> Vec<Entry> {
    let ribbon = Ribbon::new(app);
    let mut out: Vec<Entry> = Vec::new();
    let mut add = |label: String, key: String, enabled: bool, action: Action| {
        if !out.iter().any(|entry| entry.action == action) {
            out.push(Entry { label, key, words: words(&action), enabled, action });
        }
    };
    for tab in Tab::ALL {
        for tool in groups_of(&ribbon, tab).into_iter().flat_map(|group| group.tools) {
            let Tool { label, shortcut, enabled, action, items, .. } = tool;
            match action {
                // The shapes come after the tools, from the registry, which has all of them.
                Some(Action::AddPrimitive(..)) => {}
                Some(action) => add(label, shortcut, enabled, action),
                // A tool that is only a list, such as the snap mode, is found by its choices.
                None => {
                    for item in items {
                        if let Item::Pick(pick) = item {
                            add(format!("{label}: {}", pick.label), String::new(), pick.enabled, pick.action);
                        }
                    }
                }
            }
        }
    }
    for spec in primitive::REGISTRY {
        let key = app.keymap.primitive_shortcut_text(spec.type_id);
        add(format!("Add: {}", spec.label), key, true, Action::AddPrimitive(spec.type_id, None));
    }
    for &command in Command::ALL.iter().filter(|&&command| !is_key_only(command)) {
        add(command.label().to_string(), app.keymap.shortcut_text(command), true, Action::Run(command));
    }
    out
}

/// The entries every word of `text` is found in, the closest first: words of the name before other
/// words, whole beginnings before middles, and what can run now before what cannot.
pub(crate) fn matching<'a>(entries: &'a [Entry], text: &str) -> Vec<&'a Entry> {
    let wanted: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    let mut found: Vec<(u32, &Entry)> =
        entries.iter().filter_map(|entry| Some((distance(entry, &wanted)?, entry))).collect();
    // Of equals the shorter name, which the words are more of. Without words, the toolbar's order.
    let length = |entry: &Entry| if wanted.is_empty() { 0 } else { entry.label.len() };
    found.sort_by_key(|(distance, entry)| (*distance, !entry.enabled, length(entry)));
    found.into_iter().map(|(_, entry)| entry).collect()
}

/// How far the entry is from the words, or `None` if one of them is not in it.
fn distance(entry: &Entry, wanted: &[String]) -> Option<u32> {
    let label = entry.label.to_lowercase();
    let starts = |text: &str, word: &str| text.split(|c: char| !c.is_alphanumeric()).any(|part| part.starts_with(word));
    wanted.iter().try_fold(0, |sum, word| {
        let step = if starts(&label, word) {
            0
        } else if starts(entry.words, word) {
            1
        } else if label.contains(word.as_str()) {
            2
        } else {
            return None;
        };
        Some(sum + step)
    })
}
