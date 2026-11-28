use crate::mock_data::{self, Author, Chat, ChatId, Message, MessageBody, ReadState, Timestamp};

/// The app modules reachable from the left rail.
///
/// Only [`Module::Chat`] is built out. The others resolve to a placeholder
/// view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Module {
    Chat,
    Gifs,
    Wiki,
    Calendar,
}

impl Module {
    /// Every module, in the order the rail lists them.
    pub const ALL: [Module; 4] = [Module::Chat, Module::Gifs, Module::Wiki, Module::Calendar];

    /// Human-readable title for the rail and the placeholder view.
    pub fn title(&self) -> &'static str {
        match self {
            Module::Chat => "Chat",
            Module::Gifs => "GIF Library",
            Module::Wiki => "Wiki",
            Module::Calendar => "Calendar",
        }
    }

    /// Name of the embedded icon representing this module.
    pub fn icon_name(&self) -> &'static str {
        match self {
            Module::Chat => "chat",
            Module::Gifs => "gif",
            Module::Wiki => "wiki",
            Module::Calendar => "calendar",
        }
    }
}

/// The single source of truth for the UI.
///
/// It holds no UI-toolkit handles, so the mutators change state without
/// redrawing anything. Callers must refresh any views that read it after
/// each change.
///
/// The chat list is always non-empty (built from [`mock_data::chats`]), so
/// [`AppState::selected_chat`] always resolves to a chat.
pub struct AppState {
    pub active_module: Module,
    pub selected_chat_id: ChatId,
    pub chats: Vec<Chat>,
}

impl AppState {
    pub fn new() -> Self {
        let chats = mock_data::chats();
        let selected_chat_id = chats
            .first()
            .expect("mock data always has at least one chat")
            .id;
        Self {
            active_module: Module::Chat,
            selected_chat_id,
            chats,
        }
    }

    /// The chat currently shown in the message pane.
    pub fn selected_chat(&self) -> &Chat {
        let selected = self.selected_chat_id;
        self.chats
            .iter()
            .find(|chat| chat.id == selected)
            .or_else(|| self.chats.first())
            .expect("mock data always has at least one chat")
    }

    pub fn select_chat(&mut self, id: ChatId) {
        self.selected_chat_id = id;
    }

    pub fn set_module(&mut self, module: Module) {
        self.active_module = module;
    }

    /// Append `text` to the selected chat as an outgoing message.
    ///
    /// Surrounding whitespace is trimmed, and nothing is sent when no text
    /// remains. The return value reports whether a message was appended, so
    /// the caller can keep its draft when nothing went out.
    ///
    /// The message is stamped "Today" at 12:04, a fixed mock time, and starts
    /// in [`ReadState::Sent`].
    pub fn send_message(&mut self, text: &str) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return false;
        }

        // Resolving through `selected_chat` keeps its fallback, so the message
        // lands in the chat the message pane shows.
        let chat_id = self.selected_chat().id;
        let chat = self
            .chats
            .iter_mut()
            .find(|chat| chat.id == chat_id)
            .expect("selected_chat returns a chat from the list");

        let id = chat.messages.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        chat.messages.push(Message {
            id,
            author: Author::Me,
            body: MessageBody::Text(text.to_owned()),
            reply: None,
            timestamp: Timestamp {
                day_label: "Today",
                time: "12:04",
            },
            read_state: ReadState::Sent,
        });

        true
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{AppState, Module};
    use crate::mock_data::{Author, MessageBody};

    #[test]
    fn select_chat_changes_selected_chat() {
        let mut state = AppState::new();
        let target = state.chats[2].id;

        state.select_chat(target);

        assert_eq!(state.selected_chat().id, target);
    }

    #[test]
    fn send_message_appends_trimmed_text_to_selected_chat() {
        let mut state = AppState::new();
        state.select_chat(state.chats[2].id);
        let previous_max = {
            let messages = &state.selected_chat().messages;
            messages.iter().map(|m| m.id).max().unwrap_or(0)
        };

        assert!(state.send_message("  hi \n"));
        assert_eq!(last_message(&state), (previous_max + 1, Author::Me, "hi"));
    }

    #[test]
    fn whitespace_only_message_is_not_sent() {
        let mut state = AppState::new();
        let count = state.selected_chat().messages.len();

        assert!(!state.send_message("   "));
        assert_eq!(state.selected_chat().messages.len(), count);
    }

    #[test]
    fn set_module_changes_active_module() {
        let mut state = AppState::new();

        state.set_module(Module::Wiki);

        assert_eq!(state.active_module, Module::Wiki);
    }

    fn last_message(state: &AppState) -> (u32, Author, &str) {
        let message = state
            .selected_chat()
            .messages
            .last()
            .expect("selected chat has a message");
        let MessageBody::Text(text) = &message.body else {
            panic!("last message body is {:?}, not text", message.body);
        };
        (message.id, message.author.clone(), text.as_str())
    }
}
