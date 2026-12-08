use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::atomic::{AtomicU64, Ordering},
};
use tokio::process::Command;

static OUTPUT_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum MediaImportError {
    FfmpegUnavailable(String),
    ExtractionFailed(String),
    OutputUnavailable(String),
}

impl std::fmt::Display for MediaImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FfmpegUnavailable(details) => write!(
                formatter,
                "FFmpeg is required to import video and could not be started: {details}"
            ),
            Self::ExtractionFailed(details) => {
                write!(
                    formatter,
                    "FFmpeg could not extract the video's audio: {details}"
                )
            }
            Self::OutputUnavailable(details) => {
                write!(formatter, "Extracted audio is unavailable: {details}")
            }
        }
    }
}

impl std::error::Error for MediaImportError {}

pub fn is_video_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "3gp"
                    | "avi"
                    | "flv"
                    | "m4v"
                    | "mkv"
                    | "mov"
                    | "mp4"
                    | "mpeg"
                    | "mpg"
                    | "webm"
                    | "wmv"
            )
        })
        .unwrap_or(false)
}

pub async fn extract_video_audio(video_path: PathBuf) -> Result<PathBuf, MediaImportError> {
    let counter = OUTPUT_COUNTER.fetch_add(1, Ordering::Relaxed);
    let output_path = std::env::temp_dir().join(format!(
        "clearnoise-video-{}-{counter}.wav",
        std::process::id()
    ));

    let output = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-i"])
        .arg(&video_path)
        .args(["-vn", "-ac", "1", "-ar", "48000", "-c:a", "pcm_s16le"])
        .arg(&output_path)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|error| MediaImportError::FfmpegUnavailable(error.to_string()))?;

    if !output.status.success() {
        let details = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let details = if details.is_empty() {
            format!("process exited with {}", output.status)
        } else {
            details
        };
        if output_path.exists() {
            std::fs::remove_file(&output_path).map_err(|error| {
                MediaImportError::ExtractionFailed(format!(
                    "{details}; could not remove partial output: {error}"
                ))
            })?;
        }
        return Err(MediaImportError::ExtractionFailed(details));
    }

    let metadata = std::fs::metadata(&output_path)
        .map_err(|error| MediaImportError::OutputUnavailable(error.to_string()))?;
    if metadata.len() <= 44 {
        return Err(MediaImportError::OutputUnavailable(
            "the extracted WAV contains no audio samples".to_string(),
        ));
    }

    Ok(output_path)
}

#[cfg(test)]
mod tests {
    use super::is_video_path;
    use std::path::Path;

    #[test]
    fn recognizes_common_video_extensions_case_insensitively() {
        for path in ["take.mp4", "clip.MOV", "film.mkv", "screen recording.webm"] {
            assert!(is_video_path(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn does_not_treat_audio_files_as_video() {
        for path in ["voice.wav", "music.flac", "episode.mp3"] {
            assert!(!is_video_path(Path::new(path)), "{path}");
        }
    }
}
