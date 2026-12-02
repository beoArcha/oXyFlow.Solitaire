//! Minimal 16-bit PCM mono WAV encoder with no external dependencies.

const RIFF_HEADER_AFTER_SIZE: u32 = 36;
const FMT_CHUNK_SIZE: u32 = 16;
const PCM_FORMAT: u16 = 1;
const CHANNELS: u16 = 1;
const BITS_PER_SAMPLE: u16 = 16;
const BYTES_PER_SAMPLE: u16 = BITS_PER_SAMPLE / 8;
const HEADER_BYTES: usize = 44;

pub(super) fn encode_wav_i16_mono(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let sample_bytes = samples.len().saturating_mul(usize::from(BYTES_PER_SAMPLE));
    let data_bytes = u32::try_from(sample_bytes).unwrap_or(u32::MAX - RIFF_HEADER_AFTER_SIZE);
    let riff_size = RIFF_HEADER_AFTER_SIZE.saturating_add(data_bytes);
    let byte_rate = sample_rate
        .saturating_mul(u32::from(CHANNELS))
        .saturating_mul(u32::from(BYTES_PER_SAMPLE));
    let block_align = CHANNELS * BYTES_PER_SAMPLE;

    let mut out = Vec::with_capacity(HEADER_BYTES.saturating_add(sample_bytes));
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&FMT_CHUNK_SIZE.to_le_bytes());
    out.extend_from_slice(&PCM_FORMAT.to_le_bytes());
    out.extend_from_slice(&CHANNELS.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&BITS_PER_SAMPLE.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    let scale = f32::from(i16::MAX);
    for &sample in samples {
        let quantized = (sample.clamp(-1.0, 1.0) * scale).round() as i16;
        out.extend_from_slice(&quantized.to_le_bytes());
    }
    out
}
