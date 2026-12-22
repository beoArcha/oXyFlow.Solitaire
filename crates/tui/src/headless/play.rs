//! Playing a move by its snapshot code, beside the ids of [`super::actions`].

use super::{Headless, draw_traced};
use crate::app::PlayRefusal;
use crate::clock::Clock;

impl Headless {
    /// Plays the move `code` of the running game as the player's own move and draws the frame it
    /// makes: `frame_id` advances by one, like a key. A refusal changes nothing and steps no frame,
    /// so the state, the frame counter and the text frame stay as they were.
    pub fn play(&mut self, code: &str) -> Result<(), PlayRefusal> {
        let rows_before = self.history_rows();
        self.sync_wall_ms();
        let prev = self.app.snapshot();
        let now = self.clock.now();
        self.app.play_code(code, now)?;
        self.stamp_new_rows(rows_before);
        let trace =
            (!self.app.should_quit()).then(|| draw_traced(&mut self.terminal, &mut self.app));
        self.record_frame(prev, trace);
        Ok(())
    }
}
