//! Tanur — Desktop LLM Studio
//!
//! A native GUI client for Irfan, the AGNOS LLM management server.
//! Tanur connects to Irfan over Unix socket for model management,
//! training, evaluation, and inference.

mod app;
mod connection;
mod stream;
mod panels;
mod widgets;
mod theme;
mod config;
mod error;

use eframe::NativeOptions;

fn main() -> eframe::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "tanur=info".into()),
        )
        .init();

    tracing::info!("starting tanur v{}", env!("CARGO_PKG_VERSION"));

    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Tanur — LLM Studio")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Tanur",
        options,
        Box::new(|cc| Ok(Box::new(app::TanurApp::new(cc)))),
    )
}
