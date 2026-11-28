use slint::{ComponentHandle, Model};
use social_gui::ui::AppData;
use std::time::Duration;
use support::Harness;

mod support;

#[test]
fn rail_switches_modules() {
    let harness = Harness::new("rail_switches_modules");
    let chat = harness.snapshot("chat");
    let chat_pixels = harness.pixels();

    harness.click("AppRail::module-button", 2);
    assert_eq!(
        harness.app.global::<AppData<'_>>().get_active_module(),
        2,
        "active module after clicking Wiki"
    );

    harness.advance(Duration::from_millis(300));
    let wiki = harness.snapshot("wiki");

    assert_eq!(
        [chat.is_file(), wiki.is_file()],
        [true, true],
        "snapshot files written"
    );
    assert!(
        harness.pixels() != chat_pixels,
        "render unchanged after switching to Wiki"
    );
}

#[test]
fn selecting_a_chat_marks_its_row() {
    let harness = Harness::new("selecting_a_chat_marks_its_row");

    harness.click("ChatList::row", 3);

    let selected: Vec<bool> = harness
        .app
        .global::<AppData<'_>>()
        .get_chat_rows()
        .iter()
        .map(|row| row.selected)
        .collect();
    assert_eq!(
        selected,
        [
            false, false, false, true, false, false, false, false, false, false
        ],
        "selected flags after clicking the fourth row"
    );

    harness.snapshot("fourth-chat-selected");
}
