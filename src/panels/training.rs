//! Training panel — create and monitor training jobs.

use serde::Deserialize;

/// Training job status from Irfan.
#[derive(Debug, Clone, Deserialize)]
pub struct TrainingJob {
    pub id: String,
    pub base_model: String,
    pub method: String,
    pub status: String,
    pub current_step: u64,
    pub total_steps: u64,
    pub current_loss: Option<f64>,
    pub progress_percent: f32,
}

/// State for the training panel.
pub struct TrainingPanel {
    jobs: Vec<TrainingJob>,
    loading: bool,
}

impl TrainingPanel {
    pub fn new() -> Self {
        Self {
            jobs: vec![],
            loading: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Training");
        ui.separator();

        ui.horizontal(|ui| {
            if ui.button("New Training Job").clicked() {
                // TODO: Open job creation dialog
            }
            if ui.button("Refresh").clicked() {
                self.loading = true;
                // TODO: Fetch jobs from Irfan API
            }
        });

        ui.separator();

        if self.loading {
            ui.spinner();
            return;
        }

        if self.jobs.is_empty() {
            ui.label("No training jobs. Create one to get started.");
            return;
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for job in &self.jobs {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(&job.id);
                        ui.label(format!("[{}]", job.status));
                    });
                    ui.label(format!("Model: {} | Method: {}", job.base_model, job.method));
                    ui.add(
                        egui::ProgressBar::new(job.progress_percent / 100.0)
                            .text(format!(
                                "Step {}/{} ({:.0}%)",
                                job.current_step, job.total_steps, job.progress_percent
                            )),
                    );
                    if let Some(loss) = job.current_loss {
                        ui.label(format!("Loss: {:.4}", loss));
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_training_panel() {
        let panel = TrainingPanel::new();
        assert!(panel.jobs.is_empty());
    }
}
