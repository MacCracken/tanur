//! Chat panel — conversation interface with streaming inference.

/// A single message in a conversation.
#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// A conversation (list of messages with a model).
#[derive(Debug, Clone)]
pub struct Conversation {
    pub id: String,
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub system_prompt: Option<String>,
}

/// State for the chat panel.
pub struct ChatPanel {
    conversations: Vec<Conversation>,
    active_conversation: Option<usize>,
    input_text: String,
    streaming: bool,
}

impl ChatPanel {
    pub fn new() -> Self {
        Self {
            conversations: vec![],
            active_conversation: None,
            input_text: String::new(),
            streaming: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Chat");
        ui.separator();

        // Conversation selector
        ui.horizontal(|ui| {
            if ui.button("New Conversation").clicked() {
                let conv = Conversation {
                    id: uuid::Uuid::new_v4().to_string(),
                    model: "default".to_string(),
                    messages: vec![],
                    system_prompt: None,
                };
                self.conversations.push(conv);
                self.active_conversation = Some(self.conversations.len() - 1);
            }
        });

        ui.separator();

        if let Some(idx) = self.active_conversation {
            if let Some(conv) = self.conversations.get(idx) {
                // Message history
                egui::ScrollArea::vertical()
                    .max_height(ui.available_height() - 60.0)
                    .show(ui, |ui| {
                        for msg in &conv.messages {
                            let label = if msg.role == "user" { "You" } else { "Model" };
                            ui.group(|ui| {
                                ui.strong(label);
                                ui.label(&msg.content);
                            });
                        }
                    });

                // Input area
                ui.separator();
                ui.horizontal(|ui| {
                    let response = ui.text_edit_singleline(&mut self.input_text);
                    let send = ui.button("Send").clicked()
                        || (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));

                    if send && !self.input_text.is_empty() && !self.streaming {
                        // TODO: Send to Irfan API via connection
                        let _msg = self.input_text.clone();
                        self.input_text.clear();
                    }
                });
            }
        } else {
            ui.label("Start a new conversation to begin chatting.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_chat_panel() {
        let panel = ChatPanel::new();
        assert!(panel.conversations.is_empty());
        assert!(panel.active_conversation.is_none());
    }
}
