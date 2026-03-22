//! System panel — hardware info, health, GPU telemetry.

use serde::Deserialize;

/// System status from Irfan.
#[derive(Debug, Clone, Deserialize)]
pub struct SystemStatus {
    pub version: String,
    pub models_loaded: usize,
    pub backends_available: Vec<String>,
}

/// GPU device info.
#[derive(Debug, Clone, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub vram_total_mb: u64,
    pub vram_used_mb: u64,
    pub utilization_pct: f32,
    pub temperature_c: Option<f32>,
}

/// State for the system panel.
pub struct SystemPanel {
    status: Option<SystemStatus>,
    gpus: Vec<GpuInfo>,
    loading: bool,
}

impl SystemPanel {
    pub fn new() -> Self {
        Self {
            status: None,
            gpus: vec![],
            loading: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("System");
        ui.separator();

        if ui.button("Refresh").clicked() {
            self.loading = true;
            // TODO: Fetch from Irfan API
        }

        ui.separator();

        if self.loading {
            ui.spinner();
            return;
        }

        if let Some(status) = &self.status {
            ui.group(|ui| {
                ui.strong("Irfan Server");
                ui.label(format!("Version: {}", status.version));
                ui.label(format!("Models loaded: {}", status.models_loaded));
                ui.label(format!(
                    "Backends: {}",
                    status.backends_available.join(", ")
                ));
            });
        } else {
            ui.label("Not connected to Irfan.");
        }

        if !self.gpus.is_empty() {
            ui.separator();
            ui.strong("GPU Devices");
            for gpu in &self.gpus {
                ui.group(|ui| {
                    ui.label(&gpu.name);
                    let vram_pct = if gpu.vram_total_mb > 0 {
                        gpu.vram_used_mb as f32 / gpu.vram_total_mb as f32
                    } else {
                        0.0
                    };
                    ui.add(
                        egui::ProgressBar::new(vram_pct).text(format!(
                            "VRAM: {} / {} MB",
                            gpu.vram_used_mb, gpu.vram_total_mb
                        )),
                    );
                    ui.add(
                        egui::ProgressBar::new(gpu.utilization_pct / 100.0)
                            .text(format!("Utilization: {:.0}%", gpu.utilization_pct)),
                    );
                    if let Some(temp) = gpu.temperature_c {
                        ui.label(format!("Temperature: {:.0}°C", temp));
                    }
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_system_panel() {
        let panel = SystemPanel::new();
        assert!(panel.status.is_none());
        assert!(panel.gpus.is_empty());
    }
}
