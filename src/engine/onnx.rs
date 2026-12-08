use super::{
    dsp::{
        apply_mask, model_features, FEATURE_BINS, MODEL_AUDIO_SAMPLES, MODEL_FRAMES, SPECTRUM_BINS,
    },
    EngineError, ExecutionProvider, GpuProvider, InferenceEngine, MOSSFORMER2_MODEL_PATH,
};
use ort::{environment::Environment, session::Session, value::Tensor};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

pub struct MossformerEngine {
    _environment: Environment,
    session: Mutex<Session>,
    provider: ExecutionProvider,
    provider_warning: Option<String>,
}

impl MossformerEngine {
    pub fn load() -> Result<Self, EngineError> {
        let model_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(MOSSFORMER2_MODEL_PATH);
        if !model_path.is_file() {
            return Err(EngineError {
                message: format!("ONNX model not found at {}.", model_path.display()),
            });
        }

        let environment = ort::init()
            .with_name("ClearNoise")
            .build()
            .map_err(|error| ort_error("initialize ONNX Runtime", error))?;
        let thread_count = std::thread::available_parallelism()
            .map(usize::from)
            .unwrap_or(1)
            .max(1);
        #[cfg(target_os = "windows")]
        let (session, provider, provider_warning) = match Self::build_session(
            &environment,
            &model_path,
            thread_count,
            true,
        ) {
            Ok(session) => (session, ExecutionProvider::Gpu(GpuProvider::DirectMl), None),
            Err(gpu_error) => {
                let session =
                        Self::build_session(&environment, &model_path, thread_count, false)
                            .map_err(|cpu_error| EngineError {
                                message: format!(
                                    "DirectML GPU initialization failed ({gpu_error}); CPU fallback also failed: {cpu_error}"
                                ),
                            })?;
                (
                    session,
                    ExecutionProvider::Cpu,
                    Some(format!(
                        "DirectML GPU initialization failed; using CPU instead. {gpu_error}"
                    )),
                )
            }
        };
        #[cfg(not(target_os = "windows"))]
        let (session, provider, provider_warning) = (
            Self::build_session(&environment, &model_path, thread_count, false)?,
            ExecutionProvider::Cpu,
            None,
        );

        Ok(Self {
            _environment: environment,
            session: Mutex::new(session),
            provider,
            provider_warning,
        })
    }

    pub fn provider_warning(&self) -> Option<&str> {
        self.provider_warning.as_deref()
    }

    fn build_session(
        environment: &Environment,
        model_path: &Path,
        thread_count: usize,
        use_gpu: bool,
    ) -> Result<Session, EngineError> {
        let builder = Session::builder(environment)
            .map_err(|error| ort_error("create ONNX session", error))?;
        let mut builder = builder
            .with_intra_threads(thread_count)
            .map_err(|error| ort_error("configure ONNX session", error))?;

        #[cfg(target_os = "windows")]
        if use_gpu {
            builder = builder
                .with_execution_providers([ort::ep::DirectML::default()
                    .with_performance_preference(
                        ort::ep::directml::PerformancePreference::HighPerformance,
                    )
                    .build()
                    .error_on_failure()])
                .map_err(|error| ort_error("register DirectML GPU provider", error))?
                .with_parallel_execution(false)
                .map_err(|error| ort_error("configure DirectML execution", error))?
                .with_memory_pattern(false)
                .map_err(|error| ort_error("configure DirectML memory", error))?;
        }
        #[cfg(not(target_os = "windows"))]
        let _ = use_gpu;

        let mut session = builder
            .commit_from_file(model_path)
            .map_err(|error| ort_error("load ONNX model", error))?;
        Self::validate_graph(&session)?;

        #[cfg(target_os = "windows")]
        if use_gpu {
            let silence = vec![0.0; MODEL_AUDIO_SAMPLES];
            Self::run_inference(&mut session, &silence)?;
        }

        Ok(session)
    }

    fn validate_graph(session: &Session) -> Result<(), EngineError> {
        if session.inputs().len() != 1
            || session.outputs().len() != 1
            || session.inputs()[0].name() != "features"
            || session.outputs()[0].name() != "mask"
        {
            return Err(EngineError {
                message: format!(
                    "Unsupported ONNX graph: expected one `features` input and one `mask` output, got {} input(s) and {} output(s).",
                    session.inputs().len(),
                    session.outputs().len()
                ),
            });
        }
        Ok(())
    }

    fn run_inference(session: &mut Session, input: &[f32]) -> Result<Vec<f32>, EngineError> {
        if input.len() != MODEL_AUDIO_SAMPLES {
            return Err(EngineError {
                message: format!(
                    "Expected {MODEL_AUDIO_SAMPLES} samples for this model window, got {}.",
                    input.len()
                ),
            });
        }

        let features = model_features(input)?;
        if features.len() != MODEL_FRAMES * FEATURE_BINS {
            return Err(EngineError {
                message: "Prepared model features have an invalid size.".to_string(),
            });
        }
        let tensor = Tensor::<f32>::from_array((
            [1_usize, MODEL_FRAMES, FEATURE_BINS],
            features.into_boxed_slice(),
        ))
        .map_err(|error| ort_error("create ONNX input tensor", error))?;
        let outputs = session
            .run(ort::inputs![tensor])
            .map_err(|error| ort_error("run ONNX inference", error))?;
        let (_, mask) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|error| ort_error("read ONNX output tensor", error))?;

        if mask.len() != MODEL_FRAMES * SPECTRUM_BINS {
            return Err(EngineError {
                message: format!(
                    "Model returned an unexpected mask size: {} values.",
                    mask.len()
                ),
            });
        }
        apply_mask(input, mask)
    }
}

impl InferenceEngine for MossformerEngine {
    fn provider(&self) -> ExecutionProvider {
        self.provider
    }

    fn enhance_chunk(
        &self,
        input: &[f32],
        _options: super::EnhancementOptions,
    ) -> Result<Vec<f32>, EngineError> {
        let mut session = self.session.lock().map_err(|_| EngineError {
            message: "ONNX inference session lock was poisoned.".to_string(),
        })?;
        Self::run_inference(&mut session, input)
    }
}

fn ort_error(context: &str, error: impl std::fmt::Display) -> EngineError {
    EngineError {
        message: format!("Could not {context}: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_model_runs_with_configured_runtime() {
        let engine = MossformerEngine::load().expect("bundled model should load");
        println!("Inference provider selected: {:?}", engine.provider());
        #[cfg(target_os = "windows")]
        assert_eq!(
            engine.provider_warning().is_some(),
            matches!(engine.provider(), ExecutionProvider::Cpu)
        );
        #[cfg(not(target_os = "windows"))]
        assert_eq!(engine.provider(), ExecutionProvider::Cpu);

        let input = vec![0.0; MODEL_AUDIO_SAMPLES];
        let output = engine
            .enhance_chunk(
                &input,
                super::super::EnhancementOptions {
                    noise_reduction: 1.0,
                    speech_preservation: 0.0,
                    mode: super::super::ProcessingMode::MaximumReduction,
                },
            )
            .expect("ONNX inference should succeed");

        assert_eq!(output.len(), MODEL_AUDIO_SAMPLES);
        assert!(output.iter().all(|sample| sample.is_finite()));
    }
}
