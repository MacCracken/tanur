//! Models panel — browse, pull, and manage local models.

use serde::Deserialize;

/// A model from the Irfan API.
#[derive(Debug, Clone, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub format: String,
    pub size_bytes: u64,
    #[serde(default)]
    pub quantization: Option<String>,
    #[serde(default)]
    pub parameter_count: Option<u64>,
    #[serde(default)]
    pub architecture: Option<String>,
}

/// State for the models panel.
pub struct ModelsPanel {
    models: Vec<ModelInfo>,
    search_query: String,
    loading: bool,
}

impl ModelsPanel {
    pub fn new() -> Self {
        Self {
            models: vec![],
            search_query: String::new(),
            loading: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Models");
        ui.separator();

        // Search bar
        ui.horizontal(|ui| {
            ui.label("Search:");
            ui.text_edit_singleline(&mut self.search_query);
            if ui.button("Refresh").clicked() {
                self.loading = true;
                // TODO: Fetch models from Irfan API
            }
            if ui.button("Pull Model").clicked() {
                // TODO: Open pull dialog
            }
        });

        ui.separator();

        if self.loading {
            ui.spinner();
            ui.label("Loading models...");
            return;
        }

        if self.models.is_empty() {
            ui.label("No models found. Pull a model to get started.");
            return;
        }

        // Model list
        egui::ScrollArea::vertical().show(ui, |ui| {
            for model in &self.models {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(&model.name);
                        if let Some(quant) = &model.quantization {
                            ui.label(format!("[{}]", quant));
                        }
                        ui.label(format_size(model.size_bytes));
                    });
                    if let Some(arch) = &model.architecture {
                        ui.label(format!("Architecture: {}", arch));
                    }
                });
            }
        });
    }
}

fn format_size(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
    } else if bytes >= 1_000_000 {
        format!("{:.1} MB", bytes as f64 / 1_000_000.0)
    } else {
        format!("{} bytes", bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_size_gb() {
        assert_eq!(format_size(4_500_000_000), "4.5 GB");
    }

    #[test]
    fn format_size_mb() {
        assert_eq!(format_size(150_000_000), "150.0 MB");
    }
}
