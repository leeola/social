//! Pure translations from [`AppState`] into the row data the Slint UI renders.
//!
//! Nothing here touches a window or a model handle, so the rules for what each row shows run in
//! unit tests without a UI.

use crate::{
    app_state::AppState,
    mock_data::{Author, Avatar, Chat, ChatKind, MediaKind, MessageBody},
    ui::{AvatarData, ChatRowData},
};
use slint::SharedString;

/// One row per chat, in list order, with the selected chat flagged.
pub fn chat_rows(state: &AppState) -> Vec<ChatRowData> {
    state
        .chats
        .iter()
        .map(|chat| ChatRowData {
            id: chat.id.0 as i32,
            name: chat.name.into(),
            avatar: avatar(&chat.avatar),
            online: matches!(chat.kind, ChatKind::Dm { online: true, .. }),
            muted: chat.muted,
            pinned: chat.pinned,
            typing: chat.typing,
            unread: chat.unread as i32,
            preview: last_message_preview(chat).into(),
            timestamp: row_timestamp(chat).into(),
            selected: chat.id == state.selected_chat_id,
        })
        .collect()
}

/// The initials and hues the UI draws an [`Avatar`] with.
///
/// An initials avatar repeats its hue, which the UI draws as a solid circle.
pub fn avatar(avatar: &Avatar) -> AvatarData {
    match avatar {
        Avatar::Initials { initials, hue } => AvatarData {
            initials: (*initials).into(),
            start_hue: *hue,
            end_hue: *hue,
        },
        Avatar::Gradient { start_hue, end_hue } => AvatarData {
            initials: SharedString::default(),
            start_hue: *start_hue,
            end_hue: *end_hue,
        },
    }
}

fn row_timestamp(chat: &Chat) -> &'static str {
    match chat.messages.last() {
        Some(msg) if msg.timestamp.day_label == "Today" => msg.timestamp.time,
        Some(msg) => msg.timestamp.day_label,
        None => "",
    }
}

fn last_message_preview(chat: &Chat) -> String {
    let Some(msg) = chat.messages.last() else {
        return String::new();
    };

    let body = match &msg.body {
        MessageBody::Text(text) => text.as_str(),
        MessageBody::Media {
            kind: MediaKind::Photo,
            ..
        } => "Photo",
        MessageBody::Media {
            kind: MediaKind::Video,
            ..
        } => "Video",
        MessageBody::System(text) => return text.to_string(),
    };

    match &msg.author {
        Author::Me => format!("You: {body}"),
        Author::Other { name } => match chat.kind {
            ChatKind::Group { .. } => format!("{name}: {body}"),
            _ => body.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{last_message_preview, row_timestamp};
    use crate::mock_data::{
        Author, Avatar, Chat, ChatId, ChatKind, MediaKind, Message, MessageBody, ReadState,
        Timestamp,
    };

    const DM: ChatKind = ChatKind::Dm {
        online: false,
        last_seen: "last seen recently",
    };
    const GROUP: ChatKind = ChatKind::Group {
        members: 3,
        online: 1,
    };
    const ANA: Author = Author::Other { name: "Ana" };

    #[test]
    fn preview_describes_the_last_message() {
        let previews = [
            chat(
                DM,
                Author::Me,
                MessageBody::Text("on my way".into()),
                "Today",
            ),
            chat(GROUP, ANA, MessageBody::Text("hi all".into()), "Today"),
            chat(DM, ANA, photo(), "Today"),
            chat(
                GROUP,
                Author::Me,
                MessageBody::System("Ana joined"),
                "Today",
            ),
        ]
        .map(|chat| last_message_preview(&chat));

        assert_eq!(
            previews,
            ["You: on my way", "Ana: hi all", "Photo", "Ana joined"]
        );
    }

    #[test]
    fn timestamp_is_the_time_today_and_the_day_label_otherwise() {
        let timestamps = ["Today", "Yesterday"]
            .map(|day| row_timestamp(&chat(DM, ANA, MessageBody::Text("hey".into()), day)));

        assert_eq!(timestamps, ["09:41", "Yesterday"]);
    }

    fn photo() -> MessageBody {
        MessageBody::Media {
            kind: MediaKind::Photo,
            caption: None,
        }
    }

    fn chat(kind: ChatKind, author: Author, body: MessageBody, day_label: &'static str) -> Chat {
        Chat {
            id: ChatId(1),
            kind,
            name: "Chat",
            avatar: Avatar::Initials {
                initials: "C",
                hue: 0.,
            },
            pinned: false,
            muted: false,
            unread: 0,
            typing: false,
            messages: vec![Message {
                id: 1,
                author,
                body,
                reply: None,
                timestamp: Timestamp {
                    day_label,
                    time: "09:41",
                },
                read_state: ReadState::Read,
            }],
        }
    }
}
