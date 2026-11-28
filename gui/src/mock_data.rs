//! Hardcoded fake state for the UI mockup.
//!
//! Nothing here talks to a network or disk. [`chats`] returns a fresh set of
//! conversations covering the states the UI must render (unread counts,
//! muted and pinned chats, a chat mid-typing, media, replies, and multi-day
//! histories that exercise date separators and consecutive-message
//! grouping). The only runtime mutation is the composer appending an
//! outgoing [`Message`] to a chat's `messages`.

/// A conversation in the chat list.
#[derive(Clone, Debug)]
pub struct Chat {
    pub id: ChatId,
    pub kind: ChatKind,
    pub name: &'static str,
    pub avatar: Avatar,
    /// Pinned chats sort to the top and show a pin marker.
    pub pinned: bool,
    /// Muted chats render their unread badge gray instead of accent.
    pub muted: bool,
    /// Unread message count for the badge. Zero hides it.
    pub unread: u32,
    /// Whether the other party is currently composing, driving the animated
    /// typing indicator in the header and the list-row preview.
    pub typing: bool,
    pub messages: Vec<Message>,
}

/// Stable identity for a [`Chat`], used as the selection key in app state.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ChatId(pub u32);

/// What kind of conversation a [`Chat`] is, carrying the facts its subtitle
/// line is built from.
#[derive(Clone, Debug)]
pub enum ChatKind {
    /// A one-to-one chat. `last_seen` is shown as the subtitle while offline.
    Dm {
        online: bool,
        last_seen: &'static str,
    },
    /// A group chat. The subtitle reads "N members, M online".
    Group { members: u32, online: u32 },
    /// A broadcast channel. The subtitle reads a subscriber count.
    Channel { subscribers: &'static str },
}

/// How a chat's avatar is drawn.
///
/// Colors are stored as hues in degrees rather than resolved colors so this
/// module stays free of UI-toolkit types. The avatar renderer maps hue to a
/// concrete color at a fixed saturation and lightness.
#[derive(Clone, Debug)]
pub enum Avatar {
    /// A colored circle with one or two initials.
    Initials { initials: &'static str, hue: f32 },
    /// A two-stop gradient standing in for a profile photo.
    Gradient { start_hue: f32, end_hue: f32 },
}

/// A single message in a [`Chat`].
#[derive(Clone, Debug)]
pub struct Message {
    pub id: u32,
    pub author: Author,
    pub body: MessageBody,
    /// A quoted reply shown above the body, when this message replies to another.
    pub reply: Option<Reply>,
    pub timestamp: Timestamp,
    /// Delivery state for outgoing messages, driving the tick marks. Ignored
    /// for incoming messages.
    pub read_state: ReadState,
}

/// Who sent a [`Message`].
///
/// [`Author::Me`] marks an outgoing message. Equality is what the renderer
/// groups consecutive messages by, so a run from one person collapses into a
/// single avatar-and-name group.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Author {
    Me,
    Other { name: &'static str },
}

/// The content of a [`Message`].
#[derive(Clone, Debug)]
pub enum MessageBody {
    Text(String),
    /// A media placeholder with an optional caption. No real media is loaded.
    Media {
        kind: MediaKind,
        caption: Option<&'static str>,
    },
    /// A chat event shown as a centered pill rather than a bubble, such as a
    /// member being added or the chat photo changing.
    System(&'static str),
}

/// Which media affordance a placeholder bubble shows.
#[derive(Clone, Copy, Debug)]
pub enum MediaKind {
    Photo,
    Video,
}

/// A quoted excerpt of the message being replied to.
#[derive(Clone, Debug)]
pub struct Reply {
    pub sender_name: &'static str,
    pub excerpt: &'static str,
}

/// A message time, split into a preformatted day label and clock time.
///
/// The day label ("Today", "Yesterday", "June 30") is authored directly so
/// date separators and grouping are reproducible without reading a clock.
#[derive(Clone, Copy, Debug)]
pub struct Timestamp {
    pub day_label: &'static str,
    pub time: &'static str,
}

/// Delivery state of an outgoing message, shown as tick marks.
#[derive(Clone, Copy, Debug)]
pub enum ReadState {
    Sent,
    Delivered,
    Read,
}

impl Message {
    fn incoming(id: u32, name: &'static str, at: Timestamp, text: &str) -> Self {
        Self {
            id,
            author: Author::Other { name },
            body: MessageBody::Text(text.to_owned()),
            reply: None,
            timestamp: at,
            read_state: ReadState::Read,
        }
    }

    fn outgoing(id: u32, at: Timestamp, text: &str, read: ReadState) -> Self {
        Self {
            id,
            author: Author::Me,
            body: MessageBody::Text(text.to_owned()),
            reply: None,
            timestamp: at,
            read_state: read,
        }
    }

    fn incoming_media(
        id: u32,
        name: &'static str,
        at: Timestamp,
        kind: MediaKind,
        caption: Option<&'static str>,
    ) -> Self {
        Self {
            id,
            author: Author::Other { name },
            body: MessageBody::Media { kind, caption },
            reply: None,
            timestamp: at,
            read_state: ReadState::Read,
        }
    }

    fn outgoing_media(
        id: u32,
        at: Timestamp,
        kind: MediaKind,
        caption: Option<&'static str>,
        read: ReadState,
    ) -> Self {
        Self {
            id,
            author: Author::Me,
            body: MessageBody::Media { kind, caption },
            reply: None,
            timestamp: at,
            read_state: read,
        }
    }

    fn reply_to(mut self, sender_name: &'static str, excerpt: &'static str) -> Self {
        self.reply = Some(Reply {
            sender_name,
            excerpt,
        });
        self
    }

    fn system(id: u32, at: Timestamp, text: &'static str) -> Self {
        Self {
            id,
            author: Author::Me,
            body: MessageBody::System(text),
            reply: None,
            timestamp: at,
            read_state: ReadState::Read,
        }
    }
}

/// The full set of mock conversations, freshly built.
pub fn chats() -> Vec<Chat> {
    vec![
        mom(),
        ana(),
        priya(),
        weekend_hikers(),
        design_crew(),
        aya(),
        booklub(),
        rust_releases(),
        marcus(),
        server_status(),
    ]
}

fn ts(day_label: &'static str, time: &'static str) -> Timestamp {
    Timestamp { day_label, time }
}

fn mom() -> Chat {
    use ReadState::{Delivered, Read};
    Chat {
        id: ChatId(1),
        kind: ChatKind::Dm {
            online: true,
            last_seen: "last seen recently",
        },
        name: "Mom",
        avatar: Avatar::Initials {
            initials: "M",
            hue: 205.,
        },
        pinned: true,
        muted: false,
        unread: 1,
        typing: false,
        messages: vec![
            Message::incoming(
                1,
                "Mom",
                ts("Yesterday", "08:02"),
                "Morning love, did you sleep ok?",
            ),
            Message::outgoing(
                2,
                ts("Yesterday", "08:40"),
                "Morning! yeah slept fine, long week though",
                Read,
            ),
            Message::incoming(
                3,
                "Mom",
                ts("Yesterday", "08:41"),
                "You work too hard. Are you eating properly?",
            ),
            Message::outgoing(
                4,
                ts("Yesterday", "08:42"),
                "yes mom I promise, three meals and everything",
                Read,
            ),
            Message::incoming(
                5,
                "Mom",
                ts("Yesterday", "08:43"),
                "Good. Dad fixed the fence finally",
            ),
            Message::incoming(
                6,
                "Mom",
                ts("Yesterday", "08:43"),
                "Only took him three weekends",
            ),
            Message::outgoing(
                7,
                ts("Yesterday", "09:01"),
                "haha amazing. send a photo?",
                Read,
            ),
            Message::incoming(
                8,
                "Mom",
                ts("Yesterday", "09:15"),
                "I will when the paint dries",
            ),
            Message::incoming(
                9,
                "Mom",
                ts("Today", "07:55"),
                "Are you still coming Sunday?",
            ),
            Message::outgoing(
                10,
                ts("Today", "08:30"),
                "Wouldn't miss it. Should I bring anything?",
                Read,
            ),
            Message::incoming(
                11,
                "Mom",
                ts("Today", "08:33"),
                "Just yourself. Maybe that bread you like",
            ),
            Message::outgoing(
                12,
                ts("Today", "08:34"),
                "done, I'll grab a loaf on the way",
                Delivered,
            ),
            Message::incoming(13, "Mom", ts("Today", "08:36"), "Perfect. Love you"),
        ],
    }
}

fn ana() -> Chat {
    use ReadState::{Delivered, Read, Sent};
    Chat {
        id: ChatId(2),
        kind: ChatKind::Dm {
            online: true,
            last_seen: "last seen recently",
        },
        name: "Ana Reyes",
        avatar: Avatar::Initials {
            initials: "AR",
            hue: 344.,
        },
        pinned: false,
        muted: false,
        unread: 0,
        typing: false,
        messages: vec![
            Message::incoming(
                1,
                "Ana",
                ts("June 30", "18:22"),
                "ok the tapas place was a mistake, I've eaten my weight in croquetas",
            ),
            Message::outgoing(
                2,
                ts("June 30", "18:40"),
                "no such thing as a croqueta mistake",
                Read,
            ),
            Message::incoming(
                3,
                "Ana",
                ts("June 30", "18:41"),
                "spoken like someone who wasn't there",
            ),
            Message::incoming(
                4,
                "Ana",
                ts("June 30", "18:41"),
                "you would've loved it though",
            ),
            Message::outgoing(
                5,
                ts("June 30", "19:03"),
                "next time. how was the rest of the trip?",
                Read,
            ),
            Message::incoming(
                6,
                "Ana",
                ts("June 30", "19:20"),
                "honestly incredible. the coast near Cadiz is unreal",
            ),
            Message::incoming(
                7,
                "Ana",
                ts("June 30", "19:21"),
                "I'll dump photos on you when I'm back",
            ),
            Message::outgoing(8, ts("June 30", "19:22"), "please do", Read),
            Message::incoming(
                9,
                "Ana",
                ts("Yesterday", "11:10"),
                "back on solid ground. jetlag is brutal",
            ),
            Message::outgoing(
                10,
                ts("Yesterday", "11:34"),
                "welcome home! coffee this week?",
                Read,
            ),
            Message::incoming(11, "Ana", ts("Yesterday", "11:36"), "yes please. thursday?"),
            Message::outgoing(
                12,
                ts("Yesterday", "11:37"),
                "thursday works, the usual spot at 4",
                Read,
            ),
            Message::incoming(
                13,
                "Ana",
                ts("Yesterday", "11:38"),
                "perfect, I might actually be awake by then",
            ),
            Message::incoming(
                14,
                "Ana",
                ts("Today", "09:47"),
                "wait did you see they redid the whole menu",
            ),
            Message::outgoing(15, ts("Today", "09:50"), "no?? since when", Read),
            Message::incoming(
                16,
                "Ana",
                ts("Today", "09:51"),
                "last month apparently. still does the almond thing though",
            ),
            Message::outgoing(17, ts("Today", "09:52"), "ok crisis averted", Delivered),
            Message::incoming(18, "Ana", ts("Today", "09:53"), "see you thursday!"),
            Message::outgoing(19, ts("Today", "09:55"), "see you then", Sent),
        ],
    }
}

fn priya() -> Chat {
    use ReadState::{Delivered, Read};
    Chat {
        id: ChatId(3),
        kind: ChatKind::Dm {
            online: true,
            last_seen: "last seen recently",
        },
        name: "Priya Nair",
        avatar: Avatar::Initials {
            initials: "PN",
            hue: 268.,
        },
        pinned: false,
        muted: false,
        unread: 2,
        typing: true,
        messages: vec![
            Message::incoming(
                1,
                "Priya",
                ts("Yesterday", "14:03"),
                "did the staging deploy actually go out?",
            ),
            Message::outgoing(
                2,
                ts("Yesterday", "14:20"),
                "yeah went green about an hour ago",
                Read,
            ),
            Message::incoming(
                3,
                "Priya",
                ts("Yesterday", "14:21"),
                "ok good. the login bug is gone on my end",
            ),
            Message::outgoing(
                4,
                ts("Yesterday", "14:22"),
                "nice. that one was cursed",
                Read,
            ),
            Message::incoming(
                5,
                "Priya",
                ts("Yesterday", "14:23"),
                "genuinely. two days for a missing await",
            ),
            Message::outgoing(6, ts("Yesterday", "14:24"), "the classics never die", Read),
            Message::incoming(
                7,
                "Priya",
                ts("Yesterday", "16:40"),
                "are we still demoing friday?",
            ),
            Message::outgoing(
                8,
                ts("Yesterday", "16:55"),
                "think so, let me confirm with Noah",
                Read,
            ),
            Message::incoming(
                9,
                "Priya",
                ts("Yesterday", "16:56"),
                "cool. I'll polish the settings screen either way",
            ),
            Message::outgoing(10, ts("Today", "10:12"), "confirmed, friday 2pm", Read),
            Message::incoming(11, "Priya", ts("Today", "10:30"), "perfect"),
            Message::incoming(
                12,
                "Priya",
                ts("Today", "10:31"),
                "one thing about the empty states though",
            ),
            Message::incoming(
                13,
                "Priya",
                ts("Today", "10:31"),
                "can we talk through them before I build?",
            ),
            Message::outgoing(
                14,
                ts("Today", "10:33"),
                "yeah for sure, call in 10?",
                Delivered,
            ),
        ],
    }
}

fn weekend_hikers() -> Chat {
    use ReadState::Read;
    Chat {
        id: ChatId(4),
        kind: ChatKind::Group {
            members: 6,
            online: 2,
        },
        name: "Weekend Hikers",
        avatar: Avatar::Gradient {
            start_hue: 150.,
            end_hue: 192.,
        },
        pinned: false,
        muted: false,
        unread: 5,
        typing: false,
        messages: vec![
            Message::system(
                50,
                ts("June 28", "20:10"),
                "Sam created the group Weekend Hikers",
            ),
            Message::incoming(
                1,
                "Sam",
                ts("June 28", "20:11"),
                "so are we thinking Eagle Ridge or the coast trail this weekend?",
            ),
            Message::incoming(
                2,
                "Tara",
                ts("June 28", "20:14"),
                "coast trail is closed for maintenance til the 5th",
            ),
            Message::incoming(3, "Sam", ts("June 28", "20:15"), "eagle ridge it is then"),
            Message::outgoing(
                4,
                ts("June 28", "20:30"),
                "how long is eagle ridge again?",
                Read,
            ),
            Message::incoming(
                5,
                "Diego",
                ts("June 28", "20:31"),
                "about 14k, decent climb in the middle third",
            ),
            Message::incoming(
                6,
                "Diego",
                ts("June 28", "20:32"),
                "4-5 hours at a relaxed pace",
            ),
            Message::incoming(
                7,
                "Tara",
                ts("June 28", "20:40"),
                "bring more water than you think you need, no springs up there",
            ),
            Message::outgoing(
                8,
                ts("Yesterday", "09:03"),
                "what time are we starting?",
                Read,
            ),
            Message::incoming(
                9,
                "Sam",
                ts("Yesterday", "09:12"),
                "trailhead at 7:30 so we beat the heat",
            )
            .reply_to("You", "what time are we starting?"),
            Message::incoming(
                10,
                "Tara",
                ts("Yesterday", "09:14"),
                "7:30 is aggressive for a saturday but fine",
            ),
            Message::incoming(
                11,
                "Diego",
                ts("Yesterday", "09:20"),
                "I can drive, room for 3",
            ),
            Message::outgoing(
                12,
                ts("Yesterday", "09:25"),
                "put me down for a seat, thanks Diego",
                Read,
            ),
            Message::system(51, ts("Yesterday", "12:30"), "Tara changed the group photo"),
            Message::incoming(
                13,
                "Sam",
                ts("Yesterday", "18:02"),
                "found this from last time, the view is worth the 7:30",
            ),
            Message::incoming_media(
                14,
                "Sam",
                ts("Yesterday", "18:02"),
                MediaKind::Photo,
                Some("summit, last October"),
            ),
            Message::incoming(15, "Tara", ts("Yesterday", "18:05"), "ok that settles it"),
            Message::outgoing(
                16,
                ts("Today", "07:41"),
                "packed and caffeinated, see everyone at 7:30 sat",
                Read,
            ),
            Message::incoming(
                17,
                "Diego",
                ts("Today", "07:50"),
                "weather looks clear all weekend, fingers crossed",
            ),
            Message::incoming(
                18,
                "Sam",
                ts("Today", "08:15"),
                "someone remind me to bring the first aid kit this time",
            ),
            Message::incoming(
                19,
                "Tara",
                ts("Today", "08:16"),
                "bring the first aid kit, Sam",
            )
            .reply_to("Sam", "someone remind me to bring the first aid kit"),
            Message::incoming(20, "Sam", ts("Today", "08:17"), "ha, thank you"),
        ],
    }
}

fn design_crew() -> Chat {
    use ReadState::{Delivered, Read};
    Chat {
        id: ChatId(5),
        kind: ChatKind::Group {
            members: 9,
            online: 4,
        },
        name: "Design Crew",
        avatar: Avatar::Gradient {
            start_hue: 280.,
            end_hue: 330.,
        },
        pinned: false,
        muted: false,
        unread: 0,
        typing: false,
        messages: vec![
            Message::incoming(
                1,
                "Noah",
                ts("June 30", "13:00"),
                "new icon set is in Figma, feedback by EOD thurs please",
            ),
            Message::incoming(
                2,
                "Lin",
                ts("June 30", "13:15"),
                "the stroke weight feels heavy at 16px, everything else is spot on",
            ),
            Message::incoming(
                3,
                "Noah",
                ts("June 30", "13:20"),
                "agreed, I'll take it down to 1.5",
            ),
            Message::outgoing(
                4,
                ts("June 30", "13:45"),
                "can we get a filled variant for active nav states?",
                Read,
            ),
            Message::incoming(5, "Noah", ts("June 30", "13:47"), "good call, adding those"),
            Message::incoming(
                6,
                "Priya",
                ts("June 30", "14:10"),
                "will the filled ones ship this sprint or next?",
            ),
            Message::incoming(
                7,
                "Noah",
                ts("June 30", "14:12"),
                "next, this sprint is just the outline set",
            ),
            Message::incoming(
                8,
                "Lin",
                ts("Yesterday", "10:05"),
                "pushed the color token doc, please stop hardcoding hex",
            ),
            Message::outgoing(
                9,
                ts("Yesterday", "10:30"),
                "guilty. migrating my screens today",
                Read,
            ),
            Message::incoming(
                10,
                "Priya",
                ts("Yesterday", "10:32"),
                "same, the semantic names are so much nicer",
            ),
            Message::incoming(
                11,
                "Noah",
                ts("Yesterday", "15:20"),
                "reminder: no new components without a dark variant",
            ),
            Message::incoming(
                12,
                "Lin",
                ts("Yesterday", "15:22"),
                "dark first honestly, light is the afterthought now",
            ),
            Message::outgoing(
                13,
                ts("Today", "09:10"),
                "the new empty states look great btw",
                Read,
            ),
            Message::incoming(
                14,
                "Priya",
                ts("Today", "09:12"),
                "thanks! still tweaking the copy",
            ),
            Message::incoming(
                15,
                "Noah",
                ts("Today", "09:30"),
                "standup in 30, bring the icon feedback",
            ),
            Message::outgoing(16, ts("Today", "09:31"), "on it", Delivered),
        ],
    }
}

fn aya() -> Chat {
    use ReadState::{Read, Sent};
    Chat {
        id: ChatId(6),
        kind: ChatKind::Dm {
            online: false,
            last_seen: "last seen 3 hours ago",
        },
        name: "Aya Tanaka",
        avatar: Avatar::Gradient {
            start_hue: 205.,
            end_hue: 250.,
        },
        pinned: false,
        muted: false,
        unread: 0,
        typing: false,
        messages: vec![
            Message::incoming(
                1,
                "Aya",
                ts("June 29", "12:30"),
                "the studio came together, wanna see?",
            ),
            Message::outgoing(2, ts("June 29", "12:41"), "obviously", Read),
            Message::incoming_media(
                3,
                "Aya",
                ts("June 29", "12:42"),
                MediaKind::Photo,
                Some("finally hung the shelves"),
            ),
            Message::incoming_media(
                4,
                "Aya",
                ts("June 29", "12:42"),
                MediaKind::Photo,
                Some("corner desk setup"),
            ),
            Message::outgoing(
                5,
                ts("June 29", "12:50"),
                "this looks incredible, the light is so good",
                Read,
            ),
            Message::incoming(
                6,
                "Aya",
                ts("June 29", "12:52"),
                "morning sun hits until about 11, it's unreal to work in",
            ),
            Message::outgoing(
                7,
                ts("June 29", "12:53"),
                "jealous. mine faces a brick wall",
                Read,
            ),
            Message::incoming(
                8,
                "Aya",
                ts("June 29", "12:55"),
                "took a quick clip of the space, sound on",
            ),
            Message::incoming_media(
                9,
                "Aya",
                ts("June 29", "12:55"),
                MediaKind::Video,
                Some("studio walkthrough"),
            ),
            Message::outgoing(
                10,
                ts("Yesterday", "19:10"),
                "watched it twice. that plant wall though",
                Read,
            ),
            Message::incoming(
                11,
                "Aya",
                ts("Yesterday", "19:30"),
                "the plants are fake, don't tell anyone",
            ),
            Message::outgoing(12, ts("Yesterday", "19:31"), "secret's safe with me", Read),
            Message::incoming(
                13,
                "Aya",
                ts("Yesterday", "19:33"),
                "you should come by and shoot here sometime",
            ),
            Message::outgoing(
                14,
                ts("Yesterday", "19:40"),
                "yes. let's find a date next week",
                Read,
            ),
            Message::incoming(
                15,
                "Aya",
                ts("Today", "08:20"),
                "sent you a couple test shots from the corner",
            ),
            Message::incoming_media(16, "Aya", ts("Today", "08:20"), MediaKind::Photo, None),
            Message::incoming_media(
                17,
                "Aya",
                ts("Today", "08:21"),
                MediaKind::Photo,
                Some("same spot, softbox on"),
            ),
            Message::outgoing(18, ts("Today", "08:45"), "the second one, no contest", Sent),
            Message::outgoing_media(
                19,
                ts("Today", "08:46"),
                MediaKind::Photo,
                Some("my desk, for contrast"),
                Sent,
            ),
        ],
    }
}

fn booklub() -> Chat {
    use ReadState::Read;
    Chat {
        id: ChatId(7),
        kind: ChatKind::Group {
            members: 8,
            online: 1,
        },
        name: "Booklub",
        avatar: Avatar::Initials {
            initials: "BK",
            hue: 42.,
        },
        pinned: false,
        muted: false,
        unread: 3,
        typing: false,
        messages: vec![
            Message::incoming(
                1,
                "Grace",
                ts("June 27", "21:00"),
                "reminder we're on part two for next week, chapters 9-16",
            ),
            Message::incoming(
                2,
                "Owen",
                ts("June 27", "21:05"),
                "no spoilers but chapter 12 broke me",
            ),
            Message::incoming(3, "Grace", ts("June 27", "21:06"), "OWEN"),
            Message::incoming(
                4,
                "Owen",
                ts("June 27", "21:06"),
                "I said no spoilers! that WAS the no-spoiler version",
            ),
            Message::outgoing(
                5,
                ts("June 27", "21:20"),
                "I'm on chapter 10, going in scared now",
                Read,
            ),
            Message::incoming(
                6,
                "Mira",
                ts("June 27", "21:22"),
                "you should be. bring tissues",
            )
            .reply_to("You", "I'm on chapter 10, going in scared now"),
            Message::incoming(
                7,
                "Grace",
                ts("Yesterday", "12:15"),
                "hot take: the narrator is unreliable and I'll die on this hill",
            ),
            Message::incoming(
                8,
                "Owen",
                ts("Yesterday", "12:20"),
                "it's not a hot take if we all agree with you",
            ),
            Message::incoming(
                9,
                "Mira",
                ts("Yesterday", "12:22"),
                "I don't though. I think he's just wrong, not lying",
            ),
            Message::incoming(
                10,
                "Grace",
                ts("Yesterday", "12:25"),
                "that's the same thing wearing a hat",
            )
            .reply_to("Mira", "I think he's just wrong, not lying"),
            Message::outgoing(
                11,
                ts("Yesterday", "12:40"),
                "this is the most heated we've been since the ending debate",
                Read,
            ),
            Message::incoming(
                12,
                "Owen",
                ts("Yesterday", "12:41"),
                "never bring up that ending again",
            ),
            Message::incoming(
                13,
                "Mira",
                ts("Today", "11:00"),
                "where are we meeting thursday?",
            ),
            Message::incoming(
                14,
                "Grace",
                ts("Today", "11:03"),
                "my place, I'll do the tea and someone else brings snacks",
            ),
            Message::outgoing(15, ts("Today", "11:10"), "I've got snacks covered", Read),
            Message::incoming(16, "Owen", ts("Today", "11:12"), "define snacks")
                .reply_to("You", "I've got snacks covered"),
            Message::outgoing(17, ts("Today", "11:13"), "you'll find out thursday", Read),
        ],
    }
}

fn rust_releases() -> Chat {
    Chat {
        id: ChatId(8),
        kind: ChatKind::Channel {
            subscribers: "12.4k subscribers",
        },
        name: "Rust Release Notes",
        avatar: Avatar::Initials {
            initials: "RR",
            hue: 18.,
        },
        pinned: false,
        muted: false,
        unread: 247,
        typing: false,
        messages: vec![
            Message::incoming(
                1,
                "Rust Release Notes",
                ts("June 26", "16:00"),
                "1.79.0 is out. Highlights: inline const expressions stabilized, associated type bounds, and a leaner borrow checker diagnostic.",
            ),
            Message::incoming(
                2,
                "Rust Release Notes",
                ts("June 26", "16:00"),
                "Full notes: inline const, bounds in associated type position, and 30+ stabilized APIs.",
            ),
            Message::incoming(
                3,
                "Rust Release Notes",
                ts("June 26", "16:05"),
                "Cargo now warns on unused workspace dependencies by default.",
            ),
            Message::incoming(
                4,
                "Rust Release Notes",
                ts("Yesterday", "10:00"),
                "Nightly: the new trait solver is now the default for coherence checking. Report regressions.",
            ),
            Message::incoming(
                5,
                "Rust Release Notes",
                ts("Yesterday", "10:30"),
                "Blog: a deep dive on the async closures MVP and what stabilizes next.",
            ),
            Message::incoming(
                6,
                "Rust Release Notes",
                ts("Yesterday", "14:00"),
                "Security advisory: RUSTSEC-2024-0000 affects a popular TLS crate. Update to the patched line.",
            ),
            Message::incoming(
                7,
                "Rust Release Notes",
                ts("Today", "09:00"),
                "1.80.0 beta branched. Test your crates and file beta regressions before the release cut.",
            ),
            Message::incoming(
                8,
                "Rust Release Notes",
                ts("Today", "09:15"),
                "LazyCell and LazyLock are on track to stabilize in 1.80.",
            ),
            Message::incoming(
                9,
                "Rust Release Notes",
                ts("Today", "12:00"),
                "Poll: which 2024-edition change are you most looking forward to? Vote in the thread.",
            ),
        ],
    }
}

fn marcus() -> Chat {
    use ReadState::Read;
    Chat {
        id: ChatId(9),
        kind: ChatKind::Dm {
            online: false,
            last_seen: "last seen 2 hours ago",
        },
        name: "Marcus Bell",
        avatar: Avatar::Initials {
            initials: "MB",
            hue: 230.,
        },
        pinned: false,
        muted: true,
        unread: 0,
        typing: false,
        messages: vec![
            Message::incoming(
                1,
                "Marcus",
                ts("June 30", "15:00"),
                "hey, do you still have that moving truck contact?",
            ),
            Message::outgoing(
                2,
                ts("June 30", "15:30"),
                "yeah one sec, digging it up",
                Read,
            ),
            Message::outgoing(
                3,
                ts("June 30", "15:35"),
                "it's Rivera Moving, ask for Sal, tell him I sent you",
                Read,
            ),
            Message::incoming(
                4,
                "Marcus",
                ts("June 30", "15:50"),
                "you're a lifesaver, thanks",
            ),
            Message::outgoing(5, ts("June 30", "15:51"), "when's the big move?", Read),
            Message::incoming(
                6,
                "Marcus",
                ts("June 30", "16:20"),
                "two weeks. still can't believe we found a place",
            ),
            Message::outgoing(
                7,
                ts("June 30", "16:22"),
                "so happy for you both. need hands that day?",
                Read,
            ),
            Message::incoming(
                8,
                "Marcus",
                ts("Yesterday", "11:00"),
                "if you're offering... saturday the 13th?",
            ),
            Message::outgoing(
                9,
                ts("Yesterday", "11:15"),
                "I'm in. put me on box duty",
                Read,
            ),
            Message::incoming(
                10,
                "Marcus",
                ts("Yesterday", "11:16"),
                "pizza and drinks on me obviously",
            ),
            Message::outgoing(
                11,
                ts("Yesterday", "11:17"),
                "then it's basically a party with cardboard",
                Read,
            ),
            Message::incoming(12, "Marcus", ts("Yesterday", "11:18"), "that's the spirit"),
            Message::incoming(
                13,
                "Marcus",
                ts("Today", "08:00"),
                "Sal quoted us a great rate, thank you again",
            ),
            Message::outgoing(14, ts("Today", "08:20"), "told you. see you the 13th", Read),
        ],
    }
}

fn server_status() -> Chat {
    Chat {
        id: ChatId(10),
        kind: ChatKind::Channel {
            subscribers: "internal",
        },
        name: "Server Status",
        avatar: Avatar::Initials {
            initials: "SS",
            hue: 4.,
        },
        pinned: false,
        muted: true,
        unread: 12,
        typing: false,
        messages: vec![
            Message::incoming(
                1,
                "statusbot",
                ts("Yesterday", "02:14"),
                "[api] elevated p99 latency in eu-west-1. Investigating.",
            ),
            Message::incoming(
                2,
                "statusbot",
                ts("Yesterday", "02:31"),
                "[api] latency recovered. Cause: a slow downstream dependency. No action needed.",
            ),
            Message::incoming(
                3,
                "statusbot",
                ts("Yesterday", "09:00"),
                "[deploy] api v2.8.1 rolled out to production. 0 failed health checks.",
            ),
            Message::incoming(
                4,
                "statusbot",
                ts("Yesterday", "13:45"),
                "[db] scheduled failover drill completed in 41s. Within SLO.",
            ),
            Message::incoming(
                5,
                "statusbot",
                ts("Yesterday", "22:10"),
                "[cdn] cache hit rate dipped to 88%. Auto-scaled edge nodes.",
            ),
            Message::incoming(
                6,
                "statusbot",
                ts("Today", "01:02"),
                "[api] error rate 0.02% over the last hour. All green.",
            ),
            Message::incoming(
                7,
                "statusbot",
                ts("Today", "06:30"),
                "[deploy] worker v1.4.0 canary at 10%. Metrics nominal.",
            ),
            Message::incoming(
                8,
                "statusbot",
                ts("Today", "07:00"),
                "[deploy] worker v1.4.0 promoted to 100%.",
            ),
            Message::incoming(
                9,
                "statusbot",
                ts("Today", "10:20"),
                "[backup] nightly snapshot verified, 2.1TB, restore test passed.",
            ),
        ],
    }
}
