use super::{
    dsp::{MODEL_AUDIO_SAMPLES, SAMPLE_RATE},
    EngineError, EnhancementOptions, EnhancementProgress, EnhancementStage, InferenceEngine,
};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempFile(Option<PathBuf>);

impl TempFile {
    fn new(suffix: &str) -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        Self(Some(std::env::temp_dir().join(format!(
            "clearnoise-{}-{counter}.{suffix}",
            std::process::id()
        ))))
    }

    fn path(&self) -> &Path {
        self.0.as_deref().expect("temporary path is available")
    }

    fn persist(mut self) -> PathBuf {
        self.0.take().expect("temporary path is available")
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            if let Err(error) = std::fs::remove_file(&path) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    eprintln!(
                        "Could not remove temporary audio {}: {error}",
                        path.display()
                    );
                }
            }
        }
    }
}

pub fn enhance_audio_file(
    source: &Path,
    engine: &impl InferenceEngine,
    options: EnhancementOptions,
    mut report_progress: impl FnMut(EnhancementProgress),
) -> Result<PathBuf, EngineError> {
    report_progress(EnhancementProgress {
        percent: 0,
        stage: EnhancementStage::Preparing,
    });
    let decoded = TempFile::new("wav");
    decode_audio(source, decoded.path())?;

    let reader = hound::WavReader::open(decoded.path()).map_err(|error| EngineError {
        message: format!("Could not read decoded audio: {error}"),
    })?;
    let spec = reader.spec();
    if spec.channels != 1 || spec.sample_rate != SAMPLE_RATE || spec.bits_per_sample != 16 {
        return Err(EngineError {
            message: format!(
                "FFmpeg returned unsupported audio format ({} channels, {} Hz, {}-bit).",
                spec.channels, spec.sample_rate, spec.bits_per_sample
            ),
        });
    }

    let output = TempFile::new("wav");
    let output_spec = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer =
        hound::WavWriter::create(output.path(), output_spec).map_err(|error| EngineError {
            message: format!("Could not create enhanced audio: {error}"),
        })?;
    let total_samples = reader.duration() as u64;
    let mut samples = reader.into_samples::<i16>();
    let mut processed_any = false;
    let mut processed_samples = 0_u64;
    report_progress(EnhancementProgress {
        percent: 0,
        stage: EnhancementStage::Enhancing,
    });

    loop {
        let mut chunk = Vec::with_capacity(MODEL_AUDIO_SAMPLES);
        while chunk.len() < MODEL_AUDIO_SAMPLES {
            match samples.next() {
                Some(Ok(sample)) => chunk.push(sample as f32),
                Some(Err(error)) => {
                    return Err(EngineError {
                        message: format!("Could not decode audio samples: {error}"),
                    });
                }
                None => break,
            }
        }
        if chunk.is_empty() {
            break;
        }

        let valid_samples = chunk.len();
        chunk.resize(MODEL_AUDIO_SAMPLES, 0.0);
        let enhanced = engine.enhance_chunk(&chunk, options)?;
        let wet_mix = mix_strength(options);
        for (original, processed) in chunk.iter().zip(enhanced).take(valid_samples) {
            let original_normalized = original / 32768.0;
            let enhanced_normalized = processed / 32768.0;
            let mixed = original_normalized * (1.0 - wet_mix) + enhanced_normalized * wet_mix;
            let pcm = (mixed.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            writer.write_sample(pcm).map_err(|error| EngineError {
                message: format!("Could not write enhanced audio: {error}"),
            })?;
        }
        processed_samples += valid_samples as u64;
        let percent = (processed_samples.saturating_mul(95) / total_samples.max(1)).min(95) as u8;
        report_progress(EnhancementProgress {
            percent,
            stage: EnhancementStage::Enhancing,
        });
        processed_any = true;
    }

    if !processed_any {
        return Err(EngineError {
            message: "The selected file contains no audio samples.".to_string(),
        });
    }

    report_progress(EnhancementProgress {
        percent: 95,
        stage: EnhancementStage::Finalizing,
    });
    writer.finalize().map_err(|error| EngineError {
        message: format!("Could not finalize enhanced audio: {error}"),
    })?;
    report_progress(EnhancementProgress {
        percent: 100,
        stage: EnhancementStage::Finalizing,
    });
    Ok(output.persist())
}

fn mix_strength(options: EnhancementOptions) -> f32 {
    let reduction = options.noise_reduction.clamp(0.0, 1.0);
    let preservation = options.speech_preservation.clamp(0.0, 1.0);
    match options.mode {
        super::ProcessingMode::Balanced => reduction * (1.0 - preservation * 0.35),
        super::ProcessingMode::MaximumReduction => reduction,
        super::ProcessingMode::VoicePreservation => reduction * (1.0 - preservation * 0.6),
    }
}

fn decode_audio(source: &Path, destination: &Path) -> Result<(), EngineError> {
    let output = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-i"])
        .arg(source)
        .args(["-vn", "-ac", "1", "-ar", "48000", "-c:a", "pcm_s16le"])
        .arg(destination)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| EngineError {
            message: format!("Could not start FFmpeg to decode audio: {error}"),
        })?;
    if !output.status.success() {
        return Err(EngineError {
            message: command_error("FFmpeg could not decode audio", &output),
        });
    }
    Ok(())
}

pub fn export_audio_file(
    source: &Path,
    destination: &Path,
    format: &str,
) -> Result<(), EngineError> {
    let mut command = Command::new("ffmpeg");
    command
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-i"])
        .arg(source);
    match format {
        "WAV" => {
            command.args(["-c:a", "pcm_s24le"]);
        }
        "FLAC" => {
            command.args(["-c:a", "flac"]);
        }
        "MP3" => {
            command.args(["-c:a", "libmp3lame", "-b:a", "320k"]);
        }
        _ => {
            return Err(EngineError {
                message: format!("Unsupported export format: {format}."),
            });
        }
    }
    let output = command
        .arg(destination)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| EngineError {
            message: format!("Could not start FFmpeg to export audio: {error}"),
        })?;
    if !output.status.success() {
        return Err(EngineError {
            message: command_error("FFmpeg could not export audio", &output),
        });
    }
    Ok(())
}

fn command_error(context: &str, output: &std::process::Output) -> String {
    let details = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if details.is_empty() {
        format!("{context} (process exited with {}).", output.status)
    } else {
        format!("{context}: {details}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{MossformerEngine, ProcessingMode};

    #[test]
    #[ignore = "requires FFmpeg and the bundled ONNX model"]
    fn enhances_and_exports_audio_formats() {
        let directory = std::env::temp_dir().join(format!(
            "clearnoise-audio-e2e-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).expect("create isolated test directory");
        let source = directory.join("input.wav");

        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: SAMPLE_RATE,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&source, spec).expect("create test input wav");
        for sample_index in 0..SAMPLE_RATE {
            let sample =
                (sample_index as f32 * std::f32::consts::TAU * 220.0 / SAMPLE_RATE as f32).sin();
            writer
                .write_sample((sample * 8_000.0) as i16)
                .expect("write test audio sample");
        }
        writer.finalize().expect("finalize test input wav");

        let engine = MossformerEngine::load().expect("load bundled model");
        let mut progress_updates = Vec::new();
        let enhanced = enhance_audio_file(
            &source,
            &engine,
            EnhancementOptions {
                noise_reduction: 0.8,
                speech_preservation: 0.7,
                mode: ProcessingMode::Balanced,
            },
            |progress| progress_updates.push(progress),
        )
        .expect("enhance test audio");
        let wav_output = directory.join("export.wav");
        let flac_output = directory.join("export.flac");
        let mp3_output = directory.join("export.mp3");

        export_audio_file(&enhanced, &wav_output, "WAV").expect("export WAV");
        export_audio_file(&enhanced, &flac_output, "FLAC").expect("export FLAC");
        export_audio_file(&enhanced, &mp3_output, "MP3").expect("export MP3");
        assert!(std::fs::metadata(&wav_output).unwrap().len() > 44);
        assert!(std::fs::metadata(&flac_output).unwrap().len() > 0);
        assert!(std::fs::metadata(&mp3_output).unwrap().len() > 0);
        assert_eq!(progress_updates.first().unwrap().percent, 0);
        assert_eq!(progress_updates.last().unwrap().percent, 100);
        assert!(progress_updates
            .windows(2)
            .all(|updates| updates[0].percent <= updates[1].percent));

        for path in [source, enhanced, wav_output, flac_output, mp3_output] {
            std::fs::remove_file(path).expect("remove test audio file");
        }
        std::fs::remove_dir(directory).expect("remove isolated test directory");
    }
}
