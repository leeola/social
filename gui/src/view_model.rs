//! Pure translations from [`AppState`] into the row data the Slint UI renders.
//!
//! Nothing here touches a window or a model handle, so the rules for what each row shows run in
//! unit tests without a UI.

use crate::{
    app_state::AppState,
    mock_data::{Author, Avatar, Chat, ChatKind, MediaKind, Message, MessageBody, ReadState},
    ui::{AvatarData, ChatHeaderData, ChatRowData, MediaGlyph, MessageRowData, RowKind, TickState},
};
use slint::SharedString;

/// Length of `Theme.name-palette` in gui/ui/theme.slint, which name color indexes select from.
const NAME_PALETTE_LEN: u32 = 8;

/// A single row in the message list.
///
/// A chat's messages are flattened into rows with date separators spliced in
/// wherever the day changes, so the list element, its bottom-scroll
/// anchoring, and consecutive-message grouping all work on one flat index.
enum Row {
    Message(Message),
    DateSeparator(&'static str),
    System(&'static str),
}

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

/// The message pane header for `chat`.
///
/// The subtitle reads "typing" while the other party composes. Otherwise it shows presence for a
/// DM, member counts for a group, and the subscriber count for a channel. "typing" and "online"
/// draw in the accent color.
pub fn header(chat: &Chat) -> ChatHeaderData {
    let (subtitle, subtitle_accent): (SharedString, bool) = if chat.typing {
        ("typing".into(), true)
    } else {
        match &chat.kind {
            ChatKind::Dm { online: true, .. } => ("online".into(), true),
            ChatKind::Dm {
                online: false,
                last_seen,
            } => ((*last_seen).into(), false),
            ChatKind::Group { members, online } => {
                (format!("{members} members, {online} online").into(), false)
            },
            ChatKind::Channel { subscribers } => ((*subscribers).into(), false),
        }
    };

    ChatHeaderData {
        name: chat.name.into(),
        avatar: avatar(&chat.avatar),
        subtitle,
        subtitle_accent,
        typing: chat.typing,
    }
}

/// The message list for `chat`, oldest first.
///
/// A date separator opens each day and system events become pills. Consecutive messages from one
/// author form a run, marked by `first` on its opening row and `last` on its closing row.
pub fn message_rows(chat: &Chat) -> Vec<MessageRowData> {
    let is_group = matches!(chat.kind, ChatKind::Group { .. });
    let rows = build_rows(chat);

    rows.iter()
        .enumerate()
        .map(|(ix, row)| match row {
            Row::DateSeparator(label) => MessageRowData {
                kind: RowKind::DateSeparator,
                text: (*label).into(),
                ..MessageRowData::default()
            },
            Row::System(text) => MessageRowData {
                kind: RowKind::System,
                text: (*text).into(),
                ..MessageRowData::default()
            },
            Row::Message(message) => {
                let (first, last) = grouping(&rows, ix);
                message_row(message, first, last, is_group)
            },
        })
        .collect()
}

fn row_timestamp(chat: &Chat) -> &'static str {
    match chat.messages.last() {
        Some(msg) if msg.timestamp.day_label == "Today" => msg.timestamp.time,
        Some(msg) => msg.timestamp.day_label,
        None => "",
    }
}

/// The one-line summary of the chat's last message, shown under the chat name.
///
/// Line breaks become spaces because the row has room for one line, and Slint's `Text` still
/// breaks on '\n' when it elides.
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
        MessageBody::System(text) => return text.replace('\n', " "),
    };

    let preview = match &msg.author {
        Author::Me => format!("You: {body}"),
        Author::Other { name } => match chat.kind {
            ChatKind::Group { .. } => format!("{name}: {body}"),
            _ => body.to_string(),
        },
    };
    preview.replace('\n', " ")
}

fn message_row(message: &Message, first: bool, last: bool, is_group: bool) -> MessageRowData {
    let (incoming, sender) = match &message.author {
        Author::Me => (false, ""),
        Author::Other { name } => (true, *name),
    };

    let (text, media) = match &message.body {
        MessageBody::Text(text) => (text.as_str(), MediaGlyph::None),
        MessageBody::Media {
            kind: MediaKind::Photo,
            caption,
        } => (caption.unwrap_or_default(), MediaGlyph::Photo),
        MessageBody::Media {
            kind: MediaKind::Video,
            caption,
        } => (caption.unwrap_or_default(), MediaGlyph::Video),
        MessageBody::System(text) => (*text, MediaGlyph::None),
    };

    let (reply_sender, reply_excerpt) = message
        .reply
        .as_ref()
        .map_or(("", ""), |reply| (reply.sender_name, reply.excerpt));

    let tick = match message.read_state {
        ReadState::Sent => TickState::Sent,
        ReadState::Delivered => TickState::Delivered,
        ReadState::Read => TickState::Read,
    };

    MessageRowData {
        kind: RowKind::Message,
        text: text.into(),
        outgoing: !incoming,
        first,
        last,
        show_sender: is_group && first && incoming,
        show_avatar: is_group && last && incoming,
        sender: sender.into(),
        sender_initial: sender
            .chars()
            .next()
            .map(|initial| initial.to_uppercase().collect::<String>())
            .unwrap_or_default()
            .into(),
        sender_color_index: name_color_index(sender),
        has_reply: message.reply.is_some(),
        reply_sender: reply_sender.into(),
        reply_color_index: name_color_index(reply_sender),
        reply_excerpt: reply_excerpt.into(),
        media,
        media_hue: (message.id.wrapping_mul(53) % 360) as f32,
        time: message.timestamp.time.into(),
        tick,
    }
}

/// Flatten a chat's messages into display rows, inserting a date separator
/// each time the day label changes.
fn build_rows(chat: &Chat) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut day: Option<&'static str> = None;

    for message in &chat.messages {
        let label = message.timestamp.day_label;
        if day != Some(label) {
            rows.push(Row::DateSeparator(label));
            day = Some(label);
        }
        match &message.body {
            MessageBody::System(text) => rows.push(Row::System(text)),
            _ => rows.push(Row::Message(message.clone())),
        }
    }

    rows
}

fn grouping(rows: &[Row], ix: usize) -> (bool, bool) {
    let author = match &rows[ix] {
        Row::Message(message) => &message.author,
        Row::DateSeparator(_) | Row::System(_) => return (true, true),
    };

    let same = |row: Option<&Row>| matches!(row, Some(Row::Message(m)) if &m.author == author);
    let first = ix == 0 || !same(rows.get(ix - 1));
    let last = !same(rows.get(ix + 1));
    (first, last)
}

/// Index into `Theme.name-palette` for a sender, stable per name so a person keeps one color.
fn name_color_index(name: &str) -> i32 {
    let hash = name.bytes().fold(0u32, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    (hash % NAME_PALETTE_LEN) as i32
}

#[cfg(test)]
mod tests {
    use super::{header, last_message_preview, message_rows, row_timestamp};
    use crate::{
        mock_data::{
            Author, Avatar, Chat, ChatId, ChatKind, MediaKind, Message, MessageBody, ReadState,
            Timestamp,
        },
        ui::RowKind,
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
            chat(DM, vec![message(Author::Me, text("on my way"), "Today")]),
            chat(GROUP, vec![message(ANA, text("hi all"), "Today")]),
            chat(DM, vec![message(ANA, photo(), "Today")]),
            chat(
                GROUP,
                vec![message(
                    Author::Me,
                    MessageBody::System("Ana joined"),
                    "Today",
                )],
            ),
            chat(DM, vec![message(Author::Me, text("hello\nx"), "Today")]),
        ]
        .map(|chat| last_message_preview(&chat));

        assert_eq!(
            previews,
            [
                "You: on my way",
                "Ana: hi all",
                "Photo",
                "Ana joined",
                "You: hello x"
            ]
        );
    }

    #[test]
    fn timestamp_is_the_time_today_and_the_day_label_otherwise() {
        let timestamps = ["Today", "Yesterday"]
            .map(|day| row_timestamp(&chat(DM, vec![message(ANA, text("hey"), day)])));

        assert_eq!(timestamps, ["09:41", "Yesterday"]);
    }

    #[test]
    fn message_rows_open_each_day_and_group_runs_by_author() {
        let chat = chat(
            GROUP,
            vec![
                message(
                    Author::Me,
                    MessageBody::System("Ana created the group"),
                    "Yesterday",
                ),
                message(ANA, text("hi"), "Yesterday"),
                message(ANA, text("anyone around?"), "Yesterday"),
                message(ANA, text("hello?"), "Yesterday"),
                message(Author::Me, text("here"), "Today"),
            ],
        );

        let shape: Vec<(RowKind, bool, bool)> = message_rows(&chat)
            .iter()
            .map(|row| (row.kind, row.first, row.last))
            .collect();

        assert_eq!(
            shape,
            [
                (RowKind::DateSeparator, false, false),
                (RowKind::System, false, false),
                (RowKind::Message, true, false),
                (RowKind::Message, false, false),
                (RowKind::Message, false, true),
                (RowKind::DateSeparator, false, false),
                (RowKind::Message, true, true),
            ]
        );
    }

    #[test]
    fn header_subtitle_follows_presence_kind_and_typing() {
        let mut typing = chat(DM, Vec::new());
        typing.typing = true;

        let headers = [
            chat(
                ChatKind::Dm {
                    online: true,
                    last_seen: "last seen recently",
                },
                Vec::new(),
            ),
            chat(DM, Vec::new()),
            chat(GROUP, Vec::new()),
            chat(
                ChatKind::Channel {
                    subscribers: "1.2K subscribers",
                },
                Vec::new(),
            ),
            typing,
        ]
        .map(|chat| header(&chat));
        let subtitles = headers.each_ref().map(|header| {
            (
                header.subtitle.as_str(),
                header.subtitle_accent,
                header.typing,
            )
        });

        assert_eq!(
            subtitles,
            [
                ("online", true, false),
                ("last seen recently", false, false),
                ("3 members, 1 online", false, false),
                ("1.2K subscribers", false, false),
                ("typing", true, true),
            ]
        );
    }

    fn text(body: &str) -> MessageBody {
        MessageBody::Text(body.into())
    }

    fn photo() -> MessageBody {
        MessageBody::Media {
            kind: MediaKind::Photo,
            caption: None,
        }
    }

    fn message(author: Author, body: MessageBody, day_label: &'static str) -> Message {
        Message {
            id: 1,
            author,
            body,
            reply: None,
            timestamp: Timestamp {
                day_label,
                time: "09:41",
            },
            read_state: ReadState::Read,
        }
    }

    fn chat(kind: ChatKind, messages: Vec<Message>) -> Chat {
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
            messages,
        }
    }
}
