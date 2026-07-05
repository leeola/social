# GPUI evaluation notes

Friction and wins from building this chat UI mockup on GPUI 0.2.2
(crates.io), recorded to inform the GPUI-vs-Iced decision. Citations
are `file:line` into `gui/src`.

The one-sentence summary. GPUI gives you a fast, pleasant styled-`div`
layer and a coherent reactive core, but almost no widgets above raw
elements, so anything past a button is yours to build.

## No component library

- There is no button, text field, list-item, scrollbar, tooltip, or
  menu. Every visible thing is a hand-styled `div()`. Buttons are a
  `div` with `.id()`, `.hover()`, `.active()`, `.cursor_pointer()`, and
  `.on_click()` repeated at each call site (`app_rail.rs:61`,
  `chat_view.rs:190`, `composer.rs:891`). Fine for a small surface,
  but a real app re-derives a widget kit first.

## Hand-built text input and multi-line shaping

- GPUI ships no editable text widget, so the composer input is a
  ~640-line hand-build: a `TextInput` entity (`composer.rs:70`), a
  custom `Element` (`composer.rs:491`), and an `EntityInputHandler`
  impl (`composer.rs:370`) for platform and IME text delivery. This
  was ported from the upstream `input.rs` example, so the path exists,
  but it is entirely unwidgetized.
- The platform IME protocol speaks UTF-16 offsets while `SharedString`
  is UTF-8, so every boundary crossing needs hand-written conversion
  (`offset_from_utf16` / `offset_to_utf16`, `composer.rs:320`).
- Cursor movement by grapheme needs an external crate
  (`unicode-segmentation`); GPUI exposes no grapheme iteration
  (`previous_boundary` / `next_boundary`, `composer.rs:354`).
- Multi-line is fully manual. `window.text_system().shape_line(...)`
  shapes a single line from a single `SharedString`, so the code splits
  on `\n` and shapes each segment itself (`composer.rs:565`). There is
  no multi-line or wrapping edit primitive.
- Because shaping is per-line, everything downstream is bespoke
  arithmetic over a hand-maintained line-start table
  (`line_starts` / `offset_to_line_col`, `composer.rs:710`): cursor
  placement (`composer.rs:578`), per-line selection rectangles
  (`composer.rs:589`), vertical arrow motion (`move_vertically`,
  `composer.rs:139`), and cross-line mouse hit-testing
  (`index_for_mouse_position`, `composer.rs:292`).
- The `Element` trait is verbose. `request_layout` / `prepaint` /
  `paint` each take two unused id parameters plus both `&mut Window`
  and `&mut App`, and layout state must be threaded back onto the
  entity in `paint` so the next event can hit-test (`composer.rs:659`).

## List bottom-anchor and manual reset

- `ListState::new(count, ListAlignment::Bottom, overdraw)` bottom-anchors
  a chat history correctly (`chat_view.rs:43`), which is the behavior a
  chat pane needs and a nice thing to have built in.
- But `ListState` does not observe your data. On any change you diff the
  count yourself, rebuild the row `Vec`, call `reset(new_len)`, and call
  `scroll_to_reveal_item(len - 1)` to re-pin the bottom
  (`chat_view.rs:69`). There is no append-and-stick-to-bottom.
- The overdraw distance is an untyped magic number tuned by eye
  (`px(240.)` at `chat_view.rs:43`).
- `list` and `uniform_list` have different closure contracts. `list`'s
  render fn returns one `AnyElement` per index and needs
  `cx.processor(|this, ix, _w, cx| ...)` to see `self`
  (`chat_view.rs:102`); `uniform_list` hands you a `Range<usize>` and
  wants a `Vec`. Two list APIs, two shapes to remember.

## SVG icons render as alpha masks

- `svg().path(...)` rasterizes an SVG to an alpha mask tinted by
  `text_color` (`assets.rs:65`). The authored stroke and fill colors are
  discarded, so icons are single-color silhouettes only. No multi-color
  or gradient icons.
- There is no default asset story. You implement `AssetSource` yourself
  (`assets.rs:42`) and back it with `include_bytes!` (`assets.rs:8`).
  Even embedded bytes are fetched through a string path
  (`svg().path("icons/x.svg")`), so the element always goes through an
  `AssetSource` lookup rather than taking bytes directly.

## Styling, tokens, and trait imports

- No theme system. The semantic token layer is hand-rolled as a GPUI
  `Global` (`theme.rs:16`), including the per-sender name palette and
  every spacing and radius constant. This is fine, but it is all yours
  to invent.
- Interactive and scroll methods require both the right element flavor
  and the right trait in scope. `.overflow_y_scroll()` needs a stateful
  element (an `.id()`) plus `StatefulInteractiveElement` imported
  (`composer.rs:699`); `.hover()` and `.on_key_down()` need
  `InteractiveElement`; `.when()` and `.when_some()` need
  `prelude::FluentBuilder` (`composer.rs:13`). The examples hide this
  behind `prelude::*`, which a no-glob-imports rule forbids, so
  "method not found until you locate its trait" is the daily papercut.
- Style methods are macro-generated, so they do not surface in source
  search or go-to-definition the way ordinary functions do. Finding the
  exact name (`border_t_1`, `rounded_br`, `min_w`, `text_size`) means
  leaning on the examples.

## Animation

- `.with_animation(id, Animation::new(dur).with_easing(fn), |el, delta|
  ...)` is clean for opacity fades and ships a good easing set
  (`app_rail.rs:140`).
- A `div` cannot be transformed. `Transformation` (scale, rotate,
  translate) applies only to `svg().with_transformation(...)`. The
  intended scale "pop" on the active rail indicator is therefore an
  opacity fade instead (`app_rail.rs:127`). Any scale or slide of a
  normal element must be faked by animating layout properties, which
  reflows.
- Replays are keyed by animation id plus tree position, so mounting a
  fresh element under a new key replays it. The active indicator keys on
  the module index to re-fire the pop on module switch
  (`app_rail.rs:141`). Useful once understood, but implicit and easy to
  trigger by accident.

## Entity and observation model

- The reactive core is coherent. `Entity<T>` plus
  `cx.observe(&other, |this, _, cx| ...).detach()` plus `cx.notify()`
  wires cross-view updates cleanly. One shared `Entity<AppState>` is
  observed by every view (`app_rail.rs:26`, `chat_view.rs:32`,
  `composer.rs:794`), and auto-scroll on send fell out for free because
  `ChatView` already observes `AppState`.
- Mutation is `entity.update(cx, |t, cx| { ...; cx.notify() })`
  (`composer.rs:819`); render reads are `entity.read(cx)`. Works well,
  but render juggles several live immutable borrows at once
  (`cx.global::<Theme>()` and `entity.read(cx)`, `chat_view.rs:89`), and
  a `read` held across an `update` is a borrow error to design around.
- `cx.new(...)` needs `AppContext` explicitly imported (`composer.rs:8`),
  another not-in-scope papercut.

## Edition-2024 return-position impl Trait

- A helper that builds an element from borrowed arguments and returns
  `impl IntoElement` captures those borrows under edition 2024, which
  then fights `.into_any_element()` and storage in a row `Vec`. The fix
  is precise capturing with `+ use<>` (`chat_view.rs:112`,
  `app_rail.rs:127`, `composer.rs:891`) or returning `AnyElement`
  outright (`chat_view.rs:151`). This appears on nearly every element
  helper. It is a language-edition papercut rather than a GPUI one, but
  it is pervasive here because GPUI code is built from small
  element-returning helpers.

## What worked well

- The styled-`div` layer is productive once the traits are imported. The
  Tailwind-like builder (`.flex()`, `.gap()`, `.rounded()`, `.bg()`)
  reads well and composes.
- List virtualization exists and bottom-anchoring is built in
  (`chat_view.rs:43`), which a chat history needs.
- `linear_gradient` with per-stop colors and per-corner radius are clean
  (`app_rail.rs:88`).
- The entity, observe, and notify model is small and holds up; once
  state lives in one observed entity, reactivity is reliable and the
  data flow stays easy to follow.
- The `EntityInputHandler` platform and IME integration is real and
  solid. The gap is the missing widget on top of it, not the text
  plumbing underneath.
