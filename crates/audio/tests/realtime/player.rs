use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use oxysol_audio::player::device::{
    AudioOpener, AudioStream, ErrorCallback, RenderCallback, StreamOpError,
};
use oxysol_audio::{Loader, Player, PlayerError, Settings};

use super::counting_alloc::measure;
use super::{BLOCK_FRAMES, RATE, build_raw_test_library};

struct TestStream;
impl AudioStream for TestStream {
    fn play(&self) -> Result<(), StreamOpError> {
        Ok(())
    }
    fn pause(&self) -> Result<(), StreamOpError> {
        Ok(())
    }
}

struct TestOpener {
    slot: Arc<Mutex<Option<RenderCallback>>>,
}
impl AudioOpener for TestOpener {
    type Stream = TestStream;
    fn open(
        &mut self,
        prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
        _on_error: ErrorCallback,
    ) -> Result<(u32, Self::Stream), PlayerError> {
        let cb = prepare(RATE)?;
        *self.slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(cb);
        Ok((RATE, TestStream))
    }
}

#[test]
fn player_callback_does_not_allocate_or_free_including_overflow() {
    let cb_slot: Arc<Mutex<Option<RenderCallback>>> = Arc::new(Mutex::new(None));
    let loader: Loader = Box::new(|_rate| build_raw_test_library());
    let mut player = Player::start_with(
        TestOpener {
            slot: Arc::clone(&cb_slot),
        },
        loader,
        42,
    );
    assert!(player.is_running());

    player.configure(&Settings::default());
    player.scene(Some("in-game"));
    for _ in 0..80 {
        player.play("pick");
    }
    player.configure(&Settings {
        style: "retro".to_owned(),
        master: 80,
        fades_on_win: true,
        equalizer: oxysol_audio::EQ_FLAT,
        rules: BTreeMap::new(),
    });
    player.stop("board");
    player.audition(&[("pick", Duration::from_secs(1))]);

    let mut render = cb_slot
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
        .expect("callback captured");
    let mut out = [0.0_f32; BLOCK_FRAMES];

    let (allocs, deallocs) = measure(|| {
        render(&mut out);
        render(&mut out);
    });
    assert_eq!(allocs, 0, "player callback allocated {allocs} times");
    assert_eq!(deallocs, 0, "player callback freed {deallocs} times");
    drop(player);
}
