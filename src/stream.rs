//! SSE stream handling for real-time events from Irfan.

use crate::error::TanurError;
use serde::Deserialize;

/// A streaming inference chunk.
#[derive(Debug, Clone, Deserialize)]
pub struct InferenceChunk {
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

/// A training progress event.
#[derive(Debug, Clone, Deserialize)]
pub struct TrainingProgress {
    pub job_id: String,
    pub status: String,
    pub current_step: u64,
    pub total_steps: u64,
    pub current_loss: Option<f64>,
    pub progress_percent: f32,
}

/// Parse an SSE data line into a typed event.
pub fn parse_sse_data<T: for<'de> Deserialize<'de>>(data: &str) -> Result<T, TanurError> {
    serde_json::from_str(data).map_err(|e| TanurError::Stream(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_inference_chunk() {
        let data = r#"{"text": "Hello", "done": false}"#;
        let chunk: InferenceChunk = parse_sse_data(data).unwrap();
        assert_eq!(chunk.text, "Hello");
        assert!(!chunk.done);
    }

    #[test]
    fn parse_training_progress() {
        let data = r#"{"job_id": "abc", "status": "running", "current_step": 50, "total_steps": 100, "current_loss": 0.5, "progress_percent": 50.0}"#;
        let progress: TrainingProgress = parse_sse_data(data).unwrap();
        assert_eq!(progress.current_step, 50);
        assert_eq!(progress.progress_percent, 50.0);
    }
}
