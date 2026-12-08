mod components;
pub mod engine;

use components::{AudioPreview, EnhancementSettings, ExportPanel, Header, ImportAudio};
use dioxus::prelude::*;
use engine::{
    enhance_audio_file, AudioFile, EngineStatus, EnhancementOptions, EnhancementProgress,
    EnhancementStage, ExecutionProvider, GpuProvider, InferenceEngine, MossformerEngine,
    ProcessingMode,
};
use std::{path::PathBuf, sync::Arc, time::Duration};

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let selected_audio = use_signal(|| None::<AudioFile>);
    let output_name = use_signal(String::new);
    let reduction = use_signal(|| 78_u8);
    let preservation = use_signal(|| 85_u8);
    let mode = use_signal(|| "Balanced".to_string());
    let export_format = use_signal(|| "WAV".to_string());
    let mut enhanced_path = use_signal(|| None::<PathBuf>);
    let mut is_processing = use_signal(|| false);
    let mut enhancement_progress = use_signal(|| None::<EnhancementProgress>);
    let is_exporting = use_signal(|| false);
    let mut process_message = use_signal(String::new);
    let export_message = use_signal(String::new);
    let selected_audio_for_effect = selected_audio;
    let mut progress_for_effect = enhancement_progress;
    use_effect(move || {
        let _selected_audio = selected_audio_for_effect();
        progress_for_effect.set(None);
    });

    let engine_resource = use_resource(|| async {
        match tokio::task::spawn_blocking(MossformerEngine::load).await {
            Ok(Ok(engine)) => Ok(Arc::new(engine)),
            Ok(Err(error)) => Err(error.to_string()),
            Err(error) => Err(format!("Could not start ONNX loader: {error}")),
        }
    });
    let runtime = engine_resource();
    let mut engine_status = EngineStatus::detect();
    engine_status.runtime_loading = runtime.is_none();
    if let Some(result) = runtime.as_ref() {
        match result {
            Ok(engine) => {
                engine_status.provider = Some(engine.provider());
                engine_status.runtime_warning = engine.provider_warning().map(str::to_string);
            }
            Err(error) => engine_status.runtime_error = Some(error.clone()),
        }
    }
    let loaded_engine = runtime
        .as_ref()
        .and_then(|result| result.as_ref().ok())
        .cloned();

    let on_enhance = move |_| {
        let Some(audio) = selected_audio() else {
            process_message.set("Select an audio or video file first.".to_string());
            return;
        };
        let Some(engine) = loaded_engine.clone() else {
            process_message.set("The ONNX runtime is not ready.".to_string());
            return;
        };
        let selected_mode = match mode().as_str() {
            "Maximum reduction" => ProcessingMode::MaximumReduction,
            "Voice preservation" => ProcessingMode::VoicePreservation,
            _ => ProcessingMode::Balanced,
        };
        let options = EnhancementOptions {
            noise_reduction: reduction() as f32 / 100.0,
            speech_preservation: preservation() as f32 / 100.0,
            mode: selected_mode,
        };

        is_processing.set(true);
        process_message.set(format!(
            "Enhancing on {}. Longer recordings may take a while…",
            provider_label(engine.provider())
        ));
        enhanced_path.set(None);
        enhancement_progress.set(Some(EnhancementProgress {
            percent: 0,
            stage: EnhancementStage::Preparing,
        }));
        let mut processing_state = is_processing;
        let mut message = process_message;
        let mut result_path = enhanced_path;
        let mut progress_state = enhancement_progress;
        spawn(async move {
            let (progress_sender, progress_receiver) =
                tokio::sync::watch::channel(EnhancementProgress {
                    percent: 0,
                    stage: EnhancementStage::Preparing,
                });
            let worker = tokio::task::spawn_blocking(move || {
                enhance_audio_file(&audio.audio_path, engine.as_ref(), options, |progress| {
                    progress_sender.send_replace(progress);
                })
            });
            let mut last_progress = None;
            while !worker.is_finished() {
                let progress = *progress_receiver.borrow();
                if last_progress != Some(progress) {
                    progress_state.set(Some(progress));
                    last_progress = Some(progress);
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let result = worker.await;
            let progress = *progress_receiver.borrow();
            if last_progress != Some(progress) {
                progress_state.set(Some(progress));
            }
            match result {
                Ok(Ok(path)) => {
                    result_path.set(Some(path));
                    message.set("Enhancement complete. You can now save the audio.".to_string());
                }
                Ok(Err(error)) => message.set(format!("Enhancement failed: {error}")),
                Err(error) => message.set(format!("Enhancement task failed: {error}")),
            }
            processing_state.set(false);
        });
    };

    rsx! {
        document::Title { "ClearNoise — Audio Workspace" }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        div { class: "app-shell",
            Header { engine_status: engine_status.clone() }
            main { class: "workspace",
                section { class: "main-column",
                    div { class: "page-heading",
                        div {
                            p { class: "eyebrow", "AUDIO WORKSPACE" }
                            h2 { "Clean up your recording" }
                            p { class: "subtitle", "Import a track and configure local noise reduction." }
                        }
                        span { class: "model-chip", "MOSSFORMER2 · 48 KHZ" }
                    }
                    ImportAudio {
                        selected_audio,
                        output_name,
                        enhanced_path,
                    }
                    AudioPreview {}
                    div { class: "notice",
                        span { class: "notice-icon", "i" }
                        p {
                            if engine_status.runtime_loading {
                                strong { "Loading the ONNX model. " }
                                "Trying DirectML GPU acceleration first."
                            } else if let Some(error) = engine_status.runtime_error.as_ref() {
                                strong { "ONNX runtime could not load. " }
                                "{error}"
                            } else if let Some(warning) = engine_status.runtime_warning.as_ref() {
                                strong { "GPU unavailable; using CPU fallback. " }
                                "{warning}"
                            } else if matches!(engine_status.provider, Some(ExecutionProvider::Gpu(_))) {
                                strong { "GPU acceleration is active. " }
                                "Model inference uses DirectML on this device."
                            } else {
                                strong { "Local CPU inference is ready. " }
                                "GPU acceleration was not selected; enhancement runs on this device."
                            }
                        }
                    }
                }

                aside { class: "settings-column",
                    EnhancementSettings {
                        engine_status: engine_status.clone(),
                        reduction,
                        preservation,
                        mode,
                        audio_selected: selected_audio().is_some(),
                        is_processing: is_processing(),
                        process_message: process_message(),
                        process_progress: enhancement_progress(),
                        on_enhance,
                    }

                    ExportPanel {
                        output_name,
                        export_format,
                        enhanced_path,
                        export_message,
                        is_exporting,
                    }
                }

            }
            footer { class: "app-footer",
                span { "ClearNoise Studio" }
                span { "Local-first audio enhancement" }
                span { "No audio leaves your device" }
            }
        }

    }
}

fn provider_label(provider: ExecutionProvider) -> &'static str {
    match provider {
        ExecutionProvider::Cpu => "CPU",
        ExecutionProvider::Gpu(GpuProvider::Cuda) => "CUDA GPU",
        ExecutionProvider::Gpu(GpuProvider::DirectMl) => "DirectML GPU",
        ExecutionProvider::Gpu(GpuProvider::CoreMl) => "Core ML GPU",
    }
}
