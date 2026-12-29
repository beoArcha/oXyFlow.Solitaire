use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
use thiserror::Error;

use super::shared::NoticeKind;
use crate::library::LibraryError;

/// Maximum number of mono frames rendered per backend callback chunk.
const MONO_BLOCK_FRAMES: usize = 512;

/// Mono render callback executed by the audio thread without locks or allocations.
pub type RenderCallback = Box<dyn FnMut(&mut [f32]) + Send>;

/// Error notification callback executed by the audio backend without locks or allocations.
pub type ErrorCallback = Box<dyn Fn(NoticeKind, Option<&str>) + Send + Sync>;

/// Failure opening a sound output device or loading its audio library.
#[derive(Debug, Error)]
pub enum PlayerError {
    #[error("there is no default sound output device")]
    NoDevice,
    #[error("the sound output device has no usable configuration")]
    Config(#[source] cpal::Error),
    #[error("the sound output device uses the unsupported sample format {0:?}")]
    Format(SampleFormat),
    #[error("the sound output stream cannot be built")]
    Build(#[source] cpal::Error),
    #[error("the audio library failed to load")]
    Library(#[from] LibraryError),
}

impl PlayerError {
    pub(super) fn notice_kind(&self) -> NoticeKind {
        match self {
            Self::NoDevice => NoticeKind::DeviceNotAvailable,
            Self::Config(error) | Self::Build(error) => classify_cpal_error(error.kind()),
            Self::Format(_) => NoticeKind::UnsupportedConfig,
            Self::Library(_) => NoticeKind::Other,
        }
    }
}

/// Failure starting or pausing an already-opened stream.
#[derive(Debug, Error)]
pub enum StreamOpError {
    #[error("stream operation is not supported by this device")]
    Unsupported,
    #[error(transparent)]
    Cpal(#[from] cpal::Error),
}

impl StreamOpError {
    pub(super) const fn is_unsupported(&self) -> bool {
        matches!(self, Self::Unsupported)
    }

    pub(super) fn notice_kind(&self) -> NoticeKind {
        match self {
            Self::Unsupported => NoticeKind::UnsupportedOperation,
            Self::Cpal(err) => classify_cpal_error(err.kind()),
        }
    }
}

/// Output stream handle controlled from the interface thread.
pub trait AudioStream: Send {
    fn play(&self) -> Result<(), StreamOpError>;
    fn pause(&self) -> Result<(), StreamOpError>;
}

/// Opens an audio output stream at the device's preferred sample rate.
pub trait AudioOpener: Send + 'static {
    type Stream: AudioStream + 'static;

    fn open(
        &mut self,
        prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
        on_error: ErrorCallback,
    ) -> Result<(u32, Self::Stream), PlayerError>;
}

/// Maps a `cpal::ErrorKind` into the crate's backend-independent [`NoticeKind`].
pub const fn classify_cpal_error(kind: cpal::ErrorKind) -> NoticeKind {
    match kind {
        cpal::ErrorKind::DeviceChanged => NoticeKind::DeviceChanged,
        cpal::ErrorKind::Xrun => NoticeKind::Xrun,
        cpal::ErrorKind::RealtimeDenied => NoticeKind::RealtimeDenied,
        cpal::ErrorKind::DeviceBusy => NoticeKind::DeviceBusy,
        cpal::ErrorKind::DeviceNotAvailable => NoticeKind::DeviceNotAvailable,
        cpal::ErrorKind::HostUnavailable => NoticeKind::HostUnavailable,
        cpal::ErrorKind::InvalidInput => NoticeKind::InvalidInput,
        cpal::ErrorKind::PermissionDenied => NoticeKind::PermissionDenied,
        cpal::ErrorKind::ResourceExhausted => NoticeKind::ResourceExhausted,
        cpal::ErrorKind::StreamInvalidated => NoticeKind::StreamInvalidated,
        cpal::ErrorKind::UnsupportedConfig => NoticeKind::UnsupportedConfig,
        cpal::ErrorKind::UnsupportedOperation => NoticeKind::UnsupportedOperation,
        cpal::ErrorKind::BackendError => NoticeKind::BackendError,
        cpal::ErrorKind::Other | _ => NoticeKind::Other,
    }
}

#[derive(Debug, Default)]
pub struct CpalOpener;

pub struct CpalStream(cpal::Stream);

impl AudioStream for CpalStream {
    fn play(&self) -> Result<(), StreamOpError> {
        self.0.play().map_err(map_stream_error)
    }

    fn pause(&self) -> Result<(), StreamOpError> {
        self.0.pause().map_err(map_stream_error)
    }
}

fn map_stream_error(error: cpal::Error) -> StreamOpError {
    if error.kind() == cpal::ErrorKind::UnsupportedOperation {
        StreamOpError::Unsupported
    } else {
        StreamOpError::Cpal(error)
    }
}

impl AudioOpener for CpalOpener {
    type Stream = CpalStream;

    fn open(
        &mut self,
        prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
        on_error: ErrorCallback,
    ) -> Result<(u32, Self::Stream), PlayerError> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or(PlayerError::NoDevice)?;
        let supported = device
            .default_output_config()
            .map_err(PlayerError::Config)?;
        let format = supported.sample_format();
        let config = supported.config();
        if !is_supported_format(format) {
            return Err(PlayerError::Format(format));
        }
        let render = prepare(config.sample_rate)?;
        let stream = build_stream(&device, config, format, render, on_error)?;
        Ok((config.sample_rate, CpalStream(stream)))
    }
}

const fn is_supported_format(format: SampleFormat) -> bool {
    matches!(
        format,
        SampleFormat::F32 | SampleFormat::I16 | SampleFormat::U16 | SampleFormat::I32
    )
}

fn build_stream(
    device: &cpal::Device,
    config: StreamConfig,
    format: SampleFormat,
    render: RenderCallback,
    on_error: ErrorCallback,
) -> Result<cpal::Stream, PlayerError> {
    match format {
        SampleFormat::F32 => build::<f32>(device, config, render, on_error),
        SampleFormat::I16 => build::<i16>(device, config, render, on_error),
        SampleFormat::U16 => build::<u16>(device, config, render, on_error),
        SampleFormat::I32 => build::<i32>(device, config, render, on_error),
        other => Err(PlayerError::Format(other)),
    }
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mut render: RenderCallback,
    on_error: ErrorCallback,
) -> Result<cpal::Stream, PlayerError>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels).max(1);
    let mut mono = vec![0.0_f32; MONO_BLOCK_FRAMES];
    device
        .build_output_stream::<T, _, _>(
            config,
            move |data: &mut [T], _| write_frames(data, channels, &mut *render, &mut mono),
            move |error| on_error(classify_cpal_error(error.kind()), error.message()),
            None,
        )
        .map_err(PlayerError::Build)
}

fn write_frames<T>(
    data: &mut [T],
    channels: usize,
    render: &mut dyn FnMut(&mut [f32]),
    mono: &mut [f32],
) where
    T: SizedSample + FromSample<f32>,
{
    for frames in data.chunks_mut(channels * mono.len()) {
        let count = frames.len() / channels;
        let Some(samples) = mono.get_mut(..count) else {
            return;
        };
        render(samples);
        for (frame, sample) in frames.chunks_mut(channels).zip(samples.iter()) {
            frame.fill(T::from_sample(*sample));
        }
    }
}
