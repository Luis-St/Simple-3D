//! The clipboard every window of the process shares.

use simple3d_core::clipboard::Clip;

/// The clipboard the windows share: one copy, wherever it was made.
#[derive(Clone, Default)]
pub struct SharedClip(std::sync::Arc<std::sync::Mutex<Option<Clip>>>);

impl SharedClip {
    /// What was copied last, if anything.
    pub fn get(&self) -> Option<Clip> {
        self.0.lock().map(|clip| clip.clone()).unwrap_or(None)
    }

    pub fn set(&self, clip: Clip) {
        if let Ok(mut held) = self.0.lock() {
            *held = Some(clip);
        }
    }

    pub fn is_some(&self) -> bool {
        self.0.lock().is_ok_and(|clip| clip.is_some())
    }
}
