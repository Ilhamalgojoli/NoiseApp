use crate::engine::export_audio_file;
use dioxus::prelude::*;
use std::path::PathBuf;

#[component]
pub fn ExportPanel(
    mut output_name: Signal<String>,
    mut export_format: Signal<String>,
    enhanced_path: Signal<Option<PathBuf>>,
    mut export_message: Signal<String>,
    mut is_exporting: Signal<bool>,
) -> Element {
    rsx! {
        section { class: "panel export-panel",
            div { class: "section-heading",
                div {
                    span { class: "step-number", "04" }
                    h3 { "Export" }
                }
                span { class: "settings-glyph", "↓" }
            }
            label { class: "setting-control",
                span { class: "setting-title", "Output filename" }
                input {
                    class: "text-input",
                    r#type: "text",
                    value: "{output_name}",
                    placeholder: "enhanced-recording.wav",
                    oninput: move |event| output_name.set(event.value())
                }
            }
            div { class: "setting-control",
                span { class: "setting-title", "Format" }
                div { class: "format-options",
                    for format in ["WAV", "FLAC", "MP3"] {
                        button {
                            class: if export_format() == format { "format-option selected" } else { "format-option" },
                            aria_pressed: export_format() == format,
                            onclick: move |_| {
                                export_format.set(format.to_string());
                                output_name.with_mut(|name| set_output_extension(name, format));
                            },
                            "{format}"
                        }
                    }
                }
            }
            div { class: "export-footer",
                span { "Output quality" }
                strong {
                    if export_format() == "MP3" { "320 kbps" }
                    else if export_format() == "FLAC" { "Lossless · 48 kHz" }
                    else { "24-bit · 48 kHz" }
                }
            }
            button {
                class: "secondary-button",
                disabled: enhanced_path().is_none() || is_exporting(),
                onclick: move |_| {
                    let Some(source) = enhanced_path() else {
                        return;
                    };
                    let filename = output_name();
                    let format = export_format();
                    let destination = rfd::FileDialog::new()
                        .set_file_name(&filename)
                        .save_file();
                    if let Some(destination) = destination {
                        is_exporting.set(true);
                        export_message.set("Saving enhanced audio…".to_string());
                        spawn(async move {
                            let result = tokio::task::spawn_blocking(move || {
                                export_audio_file(&source, &destination, &format)
                                    .map(|()| destination)
                            })
                            .await;
                            match result {
                                Ok(Ok(path)) => export_message.set(format!(
                                    "Saved to {}.",
                                    path.display()
                                )),
                                Ok(Err(error)) => export_message.set(format!(
                                    "Export failed: {error}"
                                )),
                                Err(error) => export_message.set(format!(
                                    "Export task failed: {error}"
                                )),
                            }
                            is_exporting.set(false);
                        });
                    }
                },
                if is_exporting() { "Saving…" } else { "↓  Save enhanced file" }
            }
            if !export_message().is_empty() {
                p { class: "process-message", "{export_message}" }
            } else if enhanced_path().is_none() {
                p { class: "disabled-caption", "Enhance an audio file before exporting." }
            }
        }
    }
}

fn set_output_extension(filename: &mut String, extension: &str) {
    if filename.is_empty() {
        return;
    }

    let stem = filename
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(filename);
    *filename = format!("{stem}.{}", extension.to_lowercase());
}
