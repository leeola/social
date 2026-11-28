use slint::ComponentHandle;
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
