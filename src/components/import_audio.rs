use crate::engine::{extract_video_audio, is_video_path, AudioFile, AudioSourceKind};
use dioxus::prelude::*;
use std::path::PathBuf;

#[component]
pub fn ImportAudio(
    mut selected_audio: Signal<Option<AudioFile>>,
    mut output_name: Signal<String>,
    mut enhanced_path: Signal<Option<PathBuf>>,
) -> Element {
    let mut import_message = use_signal(String::new);
    let mut import_error = use_signal(|| false);
    let selected = selected_audio();
    let filename = selected
        .as_ref()
        .map(|file| file.name.clone())
        .unwrap_or_else(|| "No audio file selected".to_string());
    let metadata = selected
        .as_ref()
        .map(|file| format!("{} · {}", format_file_size(file.size_bytes), file.format))
        .unwrap_or_default();

    rsx! {
        section { class: "panel import-panel",
            div { class: "section-heading",
                div {
                    span { class: "step-number", "01" }
                    h3 { "Import audio" }
                }
                span { class: "muted-label", "AUDIO + VIDEO" }
            }
            label { class: "dropzone",
                span { class: "upload-icon", "↑" }
                span { class: "dropzone-copy",
                    strong { "Choose an audio or video file" }
                    span { "Video audio is extracted locally with FFmpeg." }
                }
                span { class: "browse-button", "Browse files" }
                input {
                    r#type: "file",
                    accept: ".wav,.mp3,.flac,.ogg,.mp4,.mov,.mkv,.webm,.avi,.m4v,.mpeg,.mpg,.wmv,.flv,.3gp,audio/*,video/*",
                    onchange: move |event| {
                        if let Some(file) = event.files().first() {
                            let name = file.name();
                            let size_bytes = file.size();
                            let source_path = file.path();
                            let is_video = is_video_path(&source_path);
                            selected_audio.set(None);
                            enhanced_path.set(None);
                            import_error.set(false);

                            if is_video {
                                import_message.set("Extracting audio from video with FFmpeg…".to_string());
                                spawn(async move {
                                    match extract_video_audio(source_path).await {
                                        Ok(audio_path) => {
                                            selected_audio.set(Some(AudioFile {
                                                name: name.clone(),
                                                size_bytes,
                                                format: "VIDEO → WAV".to_string(),
                                                audio_path,
                                                source_kind: AudioSourceKind::Video,
                                            }));
                                            output_name.set(output_filename(&name));
                                            import_message.set("Audio extracted as mono 48 kHz WAV.".to_string());
                                        }
                                        Err(error) => {
                                            import_error.set(true);
                                            import_message.set(error.to_string());
                                        }
                                    }
                                });
                            } else {
                                let format = name
                                    .rsplit_once('.')
                                    .map(|(_, extension)| extension.to_uppercase())
                                    .unwrap_or_else(|| "AUDIO".to_string());
                                selected_audio.set(Some(AudioFile {
                                    name: name.clone(),
                                    size_bytes,
                                    format,
                                    audio_path: source_path,
                                    source_kind: AudioSourceKind::Audio,
                                }));
                                output_name.set(output_filename(&name));
                                import_message.set("Audio file selected.".to_string());
                            }
                        }
                    }
                }
                if !import_message().is_empty() {
                    p {
                        class: if import_error() { "import-status import-error" } else { "import-status" },
                        "{import_message}"
                    }
                }
            }
            div { class: "file-summary",
                div { class: "file-icon", "♫" }
                div { class: "file-details",
                    span { class: "field-label", "SELECTED FILE" }
                    strong { class: "file-name", "{filename}" }
                    span { class: "file-meta", "{metadata}" }
                }
                if selected_audio().is_some() {
                    span { class: "file-state", "READY" }
                } else {
                    span { class: "file-state state-muted", "WAITING" }
                }
            }
        }
    }
}

fn output_filename(input: &str) -> String {
    match input.rsplit_once('.') {
        Some((stem, _extension)) if !stem.is_empty() => format!("{stem}_audio.wav"),
        _ => format!("{input}_audio.wav"),
    }
}

fn format_file_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;

    if bytes >= MIB {
        format!("{:.1} MB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}
