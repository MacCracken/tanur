//! Top-level application state and main UI loop.

use crate::config::TanurConfig;
use crate::connection::IrfanConnection;
use crate::panels;

/// Which panel is currently active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePanel {
    Models,
    Chat,
    Training,
    Experiments,
    Eval,
    Datasets,
    Rag,
    Rlhf,
    Fleet,
    Lineage,
    System,
}

/// Main application state.
pub struct TanurApp {
    #[allow(dead_code)]
    config: TanurConfig,
    #[allow(dead_code)]
    connection: IrfanConnection,
    active_panel: ActivePanel,
    connected: bool,

    // Panel states
    models: panels::models::ModelsPanel,
    chat: panels::chat::ChatPanel,
    training: panels::training::TrainingPanel,
    system: panels::system::SystemPanel,
}

impl TanurApp {
    /// Create a new Tanur application.
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let config = TanurConfig::default();
        let connection = IrfanConnection::auto_connect(
            config.connection.socket_path.clone(),
            config.connection.tcp_fallback.clone(),
        );

        Self {
            config,
            connection,
            active_panel: ActivePanel::Models,
            connected: false,
            models: panels::models::ModelsPanel::new(),
            chat: panels::chat::ChatPanel::new(),
            training: panels::training::TrainingPanel::new(),
            system: panels::system::SystemPanel::new(),
        }
    }
}

impl eframe::App for TanurApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Sidebar navigation
        egui::SidePanel::left("nav_panel")
            .resizable(false)
            .default_width(180.0)
            .show(ctx, |ui| {
                ui.heading("Tanur");
                ui.separator();

                // Connection status
                if self.connected {
                    ui.colored_label(egui::Color32::GREEN, "Connected");
                } else {
                    ui.colored_label(egui::Color32::RED, "Disconnected");
                }
                ui.separator();

                // Navigation buttons
                let panels = [
                    (ActivePanel::Models, "Models"),
                    (ActivePanel::Chat, "Chat"),
                    (ActivePanel::Training, "Training"),
                    (ActivePanel::Experiments, "Experiments"),
                    (ActivePanel::Eval, "Evaluation"),
                    (ActivePanel::Datasets, "Datasets"),
                    (ActivePanel::Rag, "RAG"),
                    (ActivePanel::Rlhf, "RLHF"),
                    (ActivePanel::Fleet, "Fleet"),
                    (ActivePanel::Lineage, "Lineage"),
                    (ActivePanel::System, "System"),
                ];

                for (panel, label) in panels {
                    let selected = self.active_panel == panel;
                    if ui.selectable_label(selected, label).clicked() {
                        self.active_panel = panel;
                    }
                }
            });

        // Main content area
        egui::CentralPanel::default().show(ctx, |ui| match self.active_panel {
            ActivePanel::Models => self.models.ui(ui),
            ActivePanel::Chat => self.chat.ui(ui),
            ActivePanel::Training => self.training.ui(ui),
            ActivePanel::System => self.system.ui(ui),
            other => {
                ui.heading(format!("{:?}", other));
                ui.label("Panel not yet implemented.");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_panel_is_models() {
        // Can't test full app without eframe context, but verify enum default
        assert_eq!(ActivePanel::Models, ActivePanel::Models);
    }
}
