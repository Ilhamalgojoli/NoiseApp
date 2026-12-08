use crate::engine::{EngineStatus, ExecutionProvider};
use dioxus::prelude::*;

#[component]
pub fn Header(engine_status: EngineStatus) -> Element {
    let (status_class, status_text) = match engine_status.provider {
        Some(ExecutionProvider::Cpu) if engine_status.runtime_warning.is_some() => {
            ("status-present", "CPU fallback active")
        }
        Some(ExecutionProvider::Cpu) => ("status-present", "CPU runtime ready"),
        Some(ExecutionProvider::Gpu(_)) => ("status-present", "GPU runtime ready"),
        None if engine_status.runtime_loading => ("status-missing", "Loading GPU runtime…"),
        None if engine_status.runtime_error.is_some() => {
            ("status-missing", "Runtime failed to load")
        }
        None if engine_status.model_available => {
            ("status-missing", "Model found · runtime unavailable")
        }
        None => ("status-missing", "Model file not found"),
    };

    rsx! {
        header { class: "topbar",
            div { class: "brand",
                div { class: "brand-mark", "⌁" }
                div {
                    h1 { "ClearNoise" }
                    p { "LOCAL AUDIO WORKSPACE" }
                }
            }
            div { class: "topbar-right",
                span { class: "status-pill {status_class}",
                    span { class: "status-dot" }
                    "{status_text}"
                }
                span { class: "offline-tag", "OFFLINE" }
            }
        }
    }
}
