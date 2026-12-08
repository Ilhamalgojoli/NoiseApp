use dioxus::prelude::*;

#[component]
pub fn AudioPreview() -> Element {
    rsx! {
        section { class: "panel preview-panel",
            div { class: "section-heading",
                div {
                    span { class: "step-number", "02" }
                    h3 { "Audio preview" }
                }
                div { class: "comparison-tabs",
                    button { class: "comparison-tab active", disabled: true, "Original" }
                    button { class: "comparison-tab", disabled: true, "Enhanced" }
                }
            }
            div { class: "waveform-empty",
                div { class: "waveform-icon", "〰" }
                strong { "Your waveform will appear here" }
                p { "Audio can be extracted from video, but playback and enhancement need the processing pipeline." }
            }
            div { class: "transport",
                button { class: "play-button", disabled: true, "▶" }
                span { class: "timecode", "00:00" }
                div { class: "timeline-track",
                    div { class: "timeline-progress" }
                }
                span { class: "timecode time-muted", "--:--" }
                span { class: "transport-note", "Preview unavailable" }
            }
        }
    }
}
