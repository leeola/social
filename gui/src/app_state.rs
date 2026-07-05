use crate::mock_data::{self, Chat, ChatId};
use gpui::Context;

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

/// The single source of truth for the UI, held as a gpui entity that child
/// views read and update.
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

    pub fn select_chat(&mut self, id: ChatId, cx: &mut Context<'_, Self>) {
        self.selected_chat_id = id;
        cx.notify();
    }

    pub fn set_module(&mut self, module: Module, cx: &mut Context<'_, Self>) {
        self.active_module = module;
        cx.notify();
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
