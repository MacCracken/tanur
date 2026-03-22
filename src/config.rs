//! Tanur configuration — connection settings and UI preferences.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Tanur application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TanurConfig {
    /// Connection to Irfan.
    pub connection: ConnectionConfig,

    /// UI preferences.
    pub ui: UiConfig,
}

/// How to connect to Irfan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    /// Unix socket path (default: /run/agnos/irfan.sock).
    pub socket_path: PathBuf,

    /// TCP fallback host:port for remote Irfan.
    pub tcp_fallback: Option<String>,

    /// Connection timeout in seconds.
    pub timeout_secs: u64,
}

/// UI preferences.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    /// Default panel to show on startup.
    pub default_panel: String,

    /// Show GPU telemetry in status bar.
    pub show_gpu_status: bool,

    /// Font size multiplier.
    pub font_scale: f32,
}

impl Default for TanurConfig {
    fn default() -> Self {
        Self {
            connection: ConnectionConfig {
                socket_path: PathBuf::from("/run/agnos/irfan.sock"),
                tcp_fallback: Some("127.0.0.1:8420".to_string()),
                timeout_secs: 5,
            },
            ui: UiConfig {
                default_panel: "models".to_string(),
                show_gpu_status: true,
                font_scale: 1.0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        let config = TanurConfig::default();
        assert_eq!(
            config.connection.socket_path,
            PathBuf::from("/run/agnos/irfan.sock")
        );
        assert_eq!(config.ui.default_panel, "models");
    }
}
