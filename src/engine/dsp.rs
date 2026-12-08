use crate::engine::EngineError;
use kaldi_fbank::{compute_fbank, FbankOptions, WindowType};
use rustfft::{num_complex::Complex32, FftPlanner};

pub const SAMPLE_RATE: u32 = 48_000;
pub const FRAME_LENGTH: usize = 1_920;
pub const FRAME_SHIFT: usize = 384;
pub const FFT_SIZE: usize = 1_920;
pub const MEL_BINS: usize = 60;
pub const FEATURE_BINS: usize = MEL_BINS * 3;
pub const SPECTRUM_BINS: usize = FFT_SIZE / 2 + 1;
pub const MODEL_FRAMES: usize = 1_871;
pub const MODEL_AUDIO_SAMPLES: usize = (MODEL_FRAMES - 1) * FRAME_SHIFT + FRAME_LENGTH;

pub fn model_features(samples: &[f32]) -> Result<Vec<f32>, EngineError> {
    if samples.len() != MODEL_AUDIO_SAMPLES {
        return Err(EngineError {
            message: format!(
                "Model input must contain {MODEL_AUDIO_SAMPLES} samples, got {}.",
                samples.len()
            ),
        });
    }

    let mut options = FbankOptions::default();
    options.frame_opts.samp_freq = SAMPLE_RATE as f32;
    options.frame_opts.frame_length_ms = 40.0;
    options.frame_opts.frame_shift_ms = 8.0;
    options.frame_opts.dither = 1.0;
    options.frame_opts.window_type = WindowType::Hamming;
    options.mel_opts.num_bins = MEL_BINS as i32;

    let mut frames = compute_fbank(&options, samples);
    if frames.len() != MODEL_FRAMES || frames.iter().any(|frame| frame.len() != MEL_BINS) {
        return Err(EngineError {
            message: format!(
                "Audio feature extraction returned an unexpected shape: {} frames.",
                frames.len()
            ),
        });
    }

    let delta = compute_deltas(&frames);
    let delta_delta = compute_deltas(&delta);
    let mut features = Vec::with_capacity(MODEL_FRAMES * FEATURE_BINS);
    for frame_index in 0..MODEL_FRAMES {
        features.extend_from_slice(&frames[frame_index]);
        features.extend_from_slice(&delta[frame_index]);
        features.extend_from_slice(&delta_delta[frame_index]);
    }
    frames.clear();

    Ok(features)
}

pub fn apply_mask(samples: &[f32], mask: &[f32]) -> Result<Vec<f32>, EngineError> {
    if samples.len() != MODEL_AUDIO_SAMPLES || mask.len() != MODEL_FRAMES * SPECTRUM_BINS {
        return Err(EngineError {
            message: format!(
                "Unexpected mask or audio shape (audio: {}, mask: {}).",
                samples.len(),
                mask.len()
            ),
        });
    }

    let window: Vec<f32> = (0..FFT_SIZE)
        .map(|index| {
            0.54 - 0.46 * (std::f32::consts::TAU * index as f32 / (FFT_SIZE - 1) as f32).cos()
        })
        .collect();
    let mut planner = FftPlanner::<f32>::new();
    let forward = planner.plan_fft_forward(FFT_SIZE);
    let inverse = planner.plan_fft_inverse(FFT_SIZE);
    let mut spectrum = vec![Complex32::default(); FFT_SIZE];
    let mut output = vec![0.0_f32; MODEL_AUDIO_SAMPLES];
    let mut window_norm = vec![0.0_f32; MODEL_AUDIO_SAMPLES];

    for frame_index in 0..MODEL_FRAMES {
        let start = frame_index * FRAME_SHIFT;
        for sample_index in 0..FFT_SIZE {
            spectrum[sample_index] =
                Complex32::new(samples[start + sample_index] * window[sample_index], 0.0);
        }
        forward.process(&mut spectrum);

        let frame_mask = &mask[frame_index * SPECTRUM_BINS..(frame_index + 1) * SPECTRUM_BINS];
        for bin in 0..SPECTRUM_BINS {
            spectrum[bin] *= frame_mask[bin];
        }
        for bin in 1..(FFT_SIZE / 2) {
            spectrum[FFT_SIZE - bin] = spectrum[bin].conj();
        }
        inverse.process(&mut spectrum);

        for sample_index in 0..FFT_SIZE {
            let window_value = window[sample_index];
            output[start + sample_index] +=
                spectrum[sample_index].re / FFT_SIZE as f32 * window_value;
            window_norm[start + sample_index] += window_value * window_value;
        }
    }

    for (sample, norm) in output.iter_mut().zip(window_norm) {
        if norm > f32::EPSILON {
            *sample /= norm;
        }
    }
    Ok(output)
}

fn compute_deltas(input: &[Vec<f32>]) -> Vec<Vec<f32>> {
    const WINDOW: isize = 2;
    const DENOMINATOR: f32 = 10.0;
    let mut output = vec![vec![0.0; MEL_BINS]; input.len()];

    for (frame_index, output_frame) in output.iter_mut().enumerate() {
        for offset in 1..=WINDOW {
            let left = frame_index.saturating_sub(offset as usize);
            let right = (frame_index + offset as usize).min(input.len() - 1);
            for bin in 0..MEL_BINS {
                output_frame[bin] +=
                    offset as f32 * (input[right][bin] - input[left][bin]) / DENOMINATOR;
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_features_match_fixed_graph_shape() {
        let samples = vec![0.0; MODEL_AUDIO_SAMPLES];
        let features = model_features(&samples).expect("features should be extracted");
        assert_eq!(features.len(), MODEL_FRAMES * FEATURE_BINS);
    }

    #[test]
    fn identity_mask_reconstructs_audio() {
        let samples: Vec<f32> = (0..MODEL_AUDIO_SAMPLES)
            .map(|index| (index as f32 * 0.01).sin())
            .collect();
        let mask = vec![1.0; MODEL_FRAMES * SPECTRUM_BINS];
        let reconstructed = apply_mask(&samples, &mask).expect("mask should apply");
        let max_error = samples
            .iter()
            .zip(reconstructed)
            .map(|(input, output)| (input - output).abs())
            .fold(0.0_f32, f32::max);
        assert!(max_error < 0.0001, "max error was {max_error}");
    }
}
