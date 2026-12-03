use super::*;

#[cfg(feature = "audio")]
#[test]
fn a_failing_device_is_silent_and_reports_no_device() {
    use oxysol_audio::PlayerError;
    use oxysol_audio::player::device::{
        AudioOpener, AudioStream, ErrorCallback, RenderCallback, StreamOpError,
    };

    struct DummyStream;
    impl AudioStream for DummyStream {
        fn play(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
        fn pause(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
    }

    struct FailingOpener;
    impl AudioOpener for FailingOpener {
        type Stream = DummyStream;
        fn open(
            &mut self,
            _prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
            _on_error: ErrorCallback,
        ) -> Result<(u32, Self::Stream), PlayerError> {
            Err(PlayerError::NoDevice)
        }
    }

    let mut audio = with_opener(FailingOpener, 42);
    audio.set_in_game(true);
    audio.configure(&settings());
    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    assert_eq!(audio.status(), AudioStatus::NoDevice);
    assert!(!audio.available());
}

#[test]
fn the_device_reasons_are_checked_in_order() {
    for has_style in [false, true] {
        assert_eq!(
            device_status(false, false, has_style),
            AudioStatus::NoDevice
        );
        for running in [false, true] {
            assert_eq!(
                device_status(true, running, has_style),
                AudioStatus::StyleFailed
            );
        }
    }
    assert_eq!(device_status(false, true, false), AudioStatus::StyleFailed);
    assert_eq!(device_status(false, true, true), AudioStatus::Ready);
}
