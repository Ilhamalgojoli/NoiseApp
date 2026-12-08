use std::path::PathBuf;

mod audio_io;
mod dsp;
mod media;
mod onnx;

pub use audio_io::{enhance_audio_file, export_audio_file};
pub use media::{extract_video_audio, is_video_path, MediaImportError};
pub use onnx::MossformerEngine;

pub const MOSSFORMER2_MODEL_PATH: &str = "models/mossformer2_se_48k.onnx";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioFile {
    pub name: String,
    pub size_bytes: u64,
    pub format: String,
    pub audio_path: PathBuf,
    pub source_kind: AudioSourceKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioSourceKind {
    Audio,
    Video,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuProvider {
    Cuda,
    DirectMl,
    CoreMl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionProvider {
    Cpu,
    Gpu(GpuProvider),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineStatus {
    pub model_available: bool,
    pub provider: Option<ExecutionProvider>,
    pub runtime_loading: bool,
    pub runtime_error: Option<String>,
    pub runtime_warning: Option<String>,
}

impl EngineStatus {
    pub fn detect() -> Self {
        let model_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(MOSSFORMER2_MODEL_PATH);

        Self {
            model_available: model_path.is_file(),
            provider: None,
            runtime_loading: false,
            runtime_error: None,
            runtime_warning: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnhancementStage {
    Preparing,
    Enhancing,
    Finalizing,
}

impl EnhancementStage {
    pub fn label(self) -> &'static str {
        match self {
            Self::Preparing => "Preparing audio",
            Self::Enhancing => "Enhancing audio",
            Self::Finalizing => "Finalizing output",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnhancementProgress {
    pub percent: u8,
    pub stage: EnhancementStage,
}

#[derive(Clone, Debug)]
pub struct AudioBuffer {
    pub samples: Vec<f32>,
    pub sample_rate_hz: u32,
    pub channels: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessingMode {
    Balanced,
    MaximumReduction,
    VoicePreservation,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnhancementOptions {
    pub noise_reduction: f32,
    pub speech_preservation: f32,
    pub mode: ProcessingMode,
}

#[derive(Debug)]
pub struct EngineError {
    pub message: String,
}

pub trait InferenceEngine {
    fn provider(&self) -> ExecutionProvider;

    fn enhance_chunk(
        &self,
        input: &[f32],
        options: EnhancementOptions,
    ) -> Result<Vec<f32>, EngineError>;
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for EngineError {}
