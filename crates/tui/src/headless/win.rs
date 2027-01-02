//! Opening a win celebration screen by id without winning the running game.

use super::{Headless, draw_traced};
use crate::app::WinRefusal;
use crate::celebration::CelebrationId;
use crate::clock::Clock;

impl Headless {
    /// Opens the win celebration `id` over the running game and draws the frame it makes:
    /// `frame_id` advances by one. A refusal changes nothing and steps no frame.
    pub fn show_win(&mut self, id: CelebrationId) -> Result<(), WinRefusal> {
        self.sync_wall_ms();
        let prev = self.app.snapshot();
        let now = self.clock.now();
        self.app.show_win(id, now)?;
        let trace =
            (!self.app.should_quit()).then(|| draw_traced(&mut self.terminal, &mut self.app));
        self.record_frame(prev, trace);
        Ok(())
    }
}
