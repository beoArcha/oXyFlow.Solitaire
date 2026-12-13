//! Playing a move by its snapshot code (P8-78), beside the ids of [`super::actions`].

use super::{Headless, draw_traced};
use crate::app::PlayRefusal;
use crate::clock::Clock;

impl Headless {
    /// Plays the move `code` of the running game as the player's own move and draws the frame it
    /// makes: `frame_id` advances by one, like a key. A refusal changes nothing and steps no frame,
    /// so the state, the frame counter and the text frame stay as they were.
    pub fn play(&mut self, code: &str) -> Result<(), PlayRefusal> {
        let prev = self.app.snapshot();
        let now = self.clock.now();
        self.app.play_code(code, now)?;
        let trace =
            (!self.app.should_quit()).then(|| draw_traced(&mut self.terminal, &mut self.app));
        self.record_frame(prev, trace);
        Ok(())
    }
}
