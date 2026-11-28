//! In-process harness that drives the real [`AppWindow`] without a display.
//!
//! Each test installs Slint's testing backend on its own thread, builds the window with
//! [`social_gui::build`], and feeds it simulated pointer and key input. Time is mocked, so timers
//! and animations only move through [`Harness::advance`].
//!
//! Snapshots are written to `target/tmp/snapshots/<test name>/<snapshot name>.png` and stay there
//! after the run for inspection.
//!
//! Elements are addressed by their `.slint` id in the form `Component::element-id`, such as
//! `AppRail::module-button`. The ids survive compilation because `.cargo/config.toml` sets
//! `SLINT_EMIT_DEBUG_INFO`.

// Each integration-test crate compiles its own copy of this module and calls only some helpers.
#![allow(dead_code)]

use i_slint_backend_testing::{ElementHandle, TestingBackend, TestingBackendOptions};
use png::{BitDepth, ColorType, Encoder};
use slint::{
    ComponentHandle, PhysicalSize, Rgba8Pixel, SharedPixelBuffer, SharedString,
    platform::{self, Key, PointerEventButton, WindowEvent},
};
use social_gui::ui::AppWindow;
use std::{
    fs::{self, File},
    io::BufWriter,
    path::{Path, PathBuf},
    time::Duration,
};

/// The app window under test and the directory its snapshots go to.
pub struct Harness {
    pub app: AppWindow,
    snapshot_dir: PathBuf,
}

impl Harness {
    /// Install the testing backend on this thread, then build and show the app at 1100x740.
    ///
    /// Panics when the thread already has a Slint platform, so a test builds at most one harness.
    pub fn new(test_name: &str) -> Self {
        platform::set_platform(Box::new(TestingBackend::new(TestingBackendOptions {
            mock_time: true,
            threading: false,
            renderer_name: Some("software".into()),
        })))
        .expect("install the testing backend on this test's thread");

        let app = social_gui::build().expect("build the app window");
        app.show().expect("show the app window");
        app.window().set_size(PhysicalSize::new(1100, 740));

        let snapshot_dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("snapshots")
            .join(test_name);
        fs::create_dir_all(&snapshot_dir).expect("create the snapshot directory");

        Self { app, snapshot_dir }
    }

    /// Click the `nth` element, in tree order, whose id is `id`.
    ///
    /// Panics naming the id when no such element exists.
    pub fn click(&self, id: &str, nth: usize) {
        ElementHandle::find_by_element_id(&self.app, id)
            .nth(nth)
            .unwrap_or_else(|| panic!("no element {id} at index {nth}"))
            .mock_single_click(PointerEventButton::Left);
    }

    /// Type `text` into the focused element as one key press and release per character.
    pub fn type_text(&self, text: &str) {
        for ch in text.chars() {
            self.tap(ch.into());
        }
    }

    pub fn press(&self, key: Key) {
        self.tap(key.into());
    }

    /// Press and release `key` while Shift is held.
    pub fn press_shifted(&self, key: Key) {
        let shift = SharedString::from(Key::Shift);
        self.dispatch(WindowEvent::KeyPressed {
            text: shift.clone(),
        });
        self.press(key);
        self.dispatch(WindowEvent::KeyReleased { text: shift });
    }

    /// Advance mock time by `by`, running the timers and animation frames due in that span.
    pub fn advance(&self, by: Duration) {
        i_slint_backend_testing::mock_elapsed_time(by);
    }

    /// Render the window to `<snapshot dir>/<name>.png` and return the file's path.
    pub fn snapshot(&self, name: &str) -> PathBuf {
        let pixels = self.render();
        let path = self.snapshot_dir.join(format!("{name}.png"));

        let file = File::create(&path).expect("create the snapshot file");
        let mut encoder = Encoder::new(BufWriter::new(file), pixels.width(), pixels.height());
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(BitDepth::Eight);

        let mut writer = encoder.write_header().expect("write the PNG header");
        writer
            .write_image_data(pixels.as_bytes())
            .expect("write the PNG pixels");
        writer.finish().expect("finish the PNG file");

        path
    }

    /// Render the window and return its RGBA8 bytes, for comparing two renders in memory.
    pub fn pixels(&self) -> Vec<u8> {
        self.render().as_bytes().to_vec()
    }

    fn tap(&self, text: SharedString) {
        self.dispatch(WindowEvent::KeyPressed { text: text.clone() });
        self.dispatch(WindowEvent::KeyReleased { text });
    }

    fn dispatch(&self, event: WindowEvent) {
        self.app.window().dispatch_event(event);
    }

    fn render(&self) -> SharedPixelBuffer<Rgba8Pixel> {
        self.app
            .window()
            .take_snapshot()
            .expect("render the window")
    }
}
