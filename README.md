# ClearNoise

ClearNoise is a local-first audio noise-reduction desktop app built with Dioxus 0.7. Its interface follows the ClearNoise design system in `stitch_clearnoise_audio_studio/` and is styled for desktop and smaller screens.

## Requirements

- Windows, Rust, and the Dioxus CLI (`dx`)
- FFmpeg available on `PATH` for decoding audio/video and encoding exports
- The bundled `models/mossformer2_se_48k.onnx` model

On Windows, ONNX Runtime's DirectML binaries are fetched by the `ort` crate during the Cargo build. DirectML uses a compatible GPU (including NVIDIA GPUs) without requiring a separate CUDA/cuDNN installation. The app falls back to CPU if DirectML cannot initialize. Other platforms use CPU.

## Run

```powershell
dx serve --platform desktop
```

Select an audio or video file, wait for the ONNX runtime to load, then choose **Enhance audio**. The first build downloads the ONNX Runtime package and can take longer. On Windows, DirectML GPU acceleration is preferred and CPU fallback is reported in the UI when needed. A progress bar below the Enhance button reports preparation, per-chunk inference, and finalization progress. Once processing finishes, use **Save enhanced file** to export WAV, FLAC, or MP3.

## Architecture

- `src/components/` contains the separate Dioxus UI components.
- `src/engine/onnx.rs` loads the bundled model in ONNX Runtime, uses DirectML on Windows when available, and falls back to CPU if GPU initialization or its warm-up inference fails.
- `src/engine/dsp.rs` prepares 48 kHz Kaldi filterbank/delta features and applies the model's predicted STFT mask.
- `src/engine/audio_io.rs` decodes input through FFmpeg, processes fixed-size chunks, and exports audio-only files.
- `src/main.rs` composes the components, owns workspace state, and relays worker progress to the UI.

The current model graph has a fixed input shape of `[1, 1871, 180]` and output mask shape `[1, 1871, 961]`; the engine validates its input/output names and tensor sizes. Video import extracts mono 48 kHz audio, and enhancement/export are audio-only. Feature extraction and waveform reconstruction remain CPU-side; model inference uses DirectML GPU on Windows when available. Live waveform playback and model-driven per-frequency control sliders are not currently implemented.
