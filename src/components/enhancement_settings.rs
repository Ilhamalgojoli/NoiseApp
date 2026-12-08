use crate::engine::{EngineStatus, EnhancementProgress, ExecutionProvider, GpuProvider};
use dioxus::prelude::*;

#[component]
pub fn EnhancementSettings(
    engine_status: EngineStatus,
    mut reduction: Signal<u8>,
    mut preservation: Signal<u8>,
    mut mode: Signal<String>,
    audio_selected: bool,
    is_processing: bool,
    process_message: String,
    process_progress: Option<EnhancementProgress>,
    on_enhance: EventHandler<()>,
) -> Element {
    let runtime_label = match engine_status.provider {
        Some(ExecutionProvider::Cpu) => "CPU",
        Some(ExecutionProvider::Gpu(GpuProvider::Cuda)) => "CUDA GPU",
        Some(ExecutionProvider::Gpu(GpuProvider::DirectMl)) => "DirectML GPU",
        Some(ExecutionProvider::Gpu(GpuProvider::CoreMl)) => "Core ML GPU",
        None => "NOT CONFIGURED",
    };

    rsx! {
        section { class: "panel settings-panel",
            div { class: "section-heading",
                div {
                    span { class: "step-number", "03" }
                    h3 { "Enhancement settings" }
                }
                span { class: "settings-glyph", "⚙" }
            }

            div { class: "model-card",
                div { class: "model-card-icon", "AI" }
                div {
                    strong { "MossFormer2 SE" }
                    span { "Speech enhancement · 48 kHz" }
                }
                span {
                    class: if engine_status.provider.is_some() {
                        "model-indicator"
                    } else {
                        "model-indicator indicator-missing"
                    }
                }
            }
            p { class: "runtime-caption", "Execution: {runtime_label}" }

            label { class: "setting-control",
                span { class: "setting-title",
                    "Noise reduction"
                    span { class: "range-value", "{reduction}%" }
                }
                input {
                    r#type: "range",
                    min: "0",
                    max: "100",
                    value: "{reduction}",
                    oninput: move |event| {
                        if let Ok(value) = event.value().parse::<u8>() {
                            reduction.set(value.min(100));
                        }
                    }
                }
                span { class: "range-labels", span { "Subtle" } span { "Aggressive" } }
            }

            label { class: "setting-control",
                span { class: "setting-title",
                    "Speech preservation"
                    span { class: "range-value range-neutral", "{preservation}%" }
                }
                input {
                    r#type: "range",
                    min: "0",
                    max: "100",
                    value: "{preservation}",
                    oninput: move |event| {
                        if let Ok(value) = event.value().parse::<u8>() {
                            preservation.set(value.min(100));
                        }
                    }
                }
                span { class: "range-labels", span { "Natural" } span { "Preserve voice" } }
            }

            div { class: "setting-control",
                span { class: "setting-title", "Processing mode" }
                div { class: "mode-list",
                    for option in ["Balanced", "Maximum reduction", "Voice preservation"] {
                        button {
                            class: if mode() == option { "mode-option selected" } else { "mode-option" },
                            aria_pressed: mode() == option,
                            onclick: move |_| mode.set(option.to_string()),
                            span { class: "mode-radio" }
                            span { "{option}" }
                        }
                    }
                }
            }

            button {
                class: "primary-button",
                disabled: engine_status.provider.is_none() || !audio_selected || is_processing,
                onclick: move |_| on_enhance.call(()),
                if is_processing {
                    "◌  Enhancing on {runtime_label}…"
                } else {
                    "✦  Enhance audio"
                }
            }
            if let Some(progress) = process_progress {
                div { class: "enhancement-progress",
                    div { class: "progress-meta",
                        span { "{progress.stage.label()}" }
                        strong { "{progress.percent}%" }
                    }
                    div {
                        class: "progress-track",
                        role: "progressbar",
                        aria_label: "Audio enhancement progress",
                        aria_valuemin: "0",
                        aria_valuemax: "100",
                        aria_valuenow: "{progress.percent}",
                        div {
                            class: "progress-fill",
                            style: "width: {progress.percent}%;",
                        }
                    }
                }
            }
            if !process_message.is_empty() {
                p { class: "process-message", "{process_message}" }
            } else if engine_status.runtime_loading {
                p { class: "disabled-caption", "Loading DirectML GPU runtime…" }
            } else if let Some(error) = engine_status.runtime_error.as_ref() {
                p { class: "process-error", "{error}" }
            } else if engine_status.provider.is_none() {
                p { class: "disabled-caption", "The ONNX runtime is not ready." }
            } else if !audio_selected {
                p { class: "disabled-caption", "Select an audio or video file first." }
            } else if let Some(warning) = engine_status.runtime_warning.as_ref() {
                p { class: "process-error", "{warning}" }
            } else {
                p { class: "disabled-caption", "Processing runs locally on {runtime_label}." }
            }
        }
    }
}
