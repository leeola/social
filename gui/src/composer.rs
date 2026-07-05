use crate::{
    app_state::AppState,
    assets::icon,
    mock_data::{Author, Message, MessageBody, ReadState, Timestamp},
    theme::{Theme, radius, space},
};
use gpui::{
    App, AppContext, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, Font, GlobalElementId,
    Hsla, InspectorElementId, InteractiveElement, IntoElement, KeyBinding, KeyDownEvent, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels,
    Point, Render, ShapedLine, SharedString, StatefulInteractiveElement, Style, Styled, TextRun,
    UTF16Selection, UnderlineStyle, Window, actions, div, fill, point, prelude::FluentBuilder, px,
    relative, size, white,
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

actions!(
    composer,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        ShowCharacterPalette,
        Paste,
        Copy,
        Cut,
    ]
);

/// Register the text-input editing key bindings.
///
/// Enter is intentionally unbound here so the composer can own submit and
/// Shift+Enter newline handling.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, None),
        KeyBinding::new("delete", Delete, None),
        KeyBinding::new("left", Left, None),
        KeyBinding::new("right", Right, None),
        KeyBinding::new("up", Up, None),
        KeyBinding::new("down", Down, None),
        KeyBinding::new("shift-left", SelectLeft, None),
        KeyBinding::new("shift-right", SelectRight, None),
        KeyBinding::new("cmd-a", SelectAll, None),
        KeyBinding::new("cmd-c", Copy, None),
        KeyBinding::new("cmd-v", Paste, None),
        KeyBinding::new("cmd-x", Cut, None),
        KeyBinding::new("home", Home, None),
        KeyBinding::new("end", End, None),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, None),
    ]);
}

/// A hand-built multi-line plain-text input.
///
/// Owns its text and selection and implements [`EntityInputHandler`] so the
/// platform delivers typed and IME-composed text. Offsets are utf-8 byte
/// positions into the content. Newlines are ordinary bytes, and the text is
/// shaped one line at a time.
pub struct TextInput {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<Vec<ShapedLine>>,
    last_line_height: Pixels,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
}

impl TextInput {
    pub fn new(cx: &mut Context<'_, Self>, placeholder: impl Into<SharedString>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: "".into(),
            placeholder: placeholder.into(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_line_height: px(20.),
            last_bounds: None,
            is_selecting: false,
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    pub fn clear(&mut self, cx: &mut Context<'_, Self>) {
        self.content = "".into();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        cx.notify();
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<'_, Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.start, cx);
        }
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<'_, Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), cx);
        } else {
            self.move_to(self.selected_range.end, cx);
        }
    }

    fn up(&mut self, _: &Up, _: &mut Window, cx: &mut Context<'_, Self>) {
        self.move_vertically(-1, cx);
    }

    fn down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<'_, Self>) {
        self.move_vertically(1, cx);
    }

    fn move_vertically(&mut self, direction: isize, cx: &mut Context<'_, Self>) {
        let Some(lines) = self.last_layout.as_ref() else {
            return;
        };
        let starts = line_starts(&self.content);
        let (line, col) = offset_to_line_col(&starts, self.cursor_offset());
        let target = line as isize + direction;
        if target < 0 || target as usize >= lines.len() {
            return;
        }
        let target = target as usize;
        let x = lines
            .get(line)
            .map(|l| l.x_for_index(col))
            .unwrap_or(px(0.));
        let new_col = lines[target].closest_index_for_x(x);
        let offset = (starts.get(target).copied().unwrap_or(0) + new_col).min(self.content.len());
        self.move_to(offset, cx);
    }

    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<'_, Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<'_, Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<'_, Self>) {
        self.move_to(0, cx);
        self.select_to(self.content.len(), cx);
    }

    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<'_, Self>) {
        self.move_to(self.current_line_bounds().start, cx);
    }

    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<'_, Self>) {
        self.move_to(self.current_line_bounds().end, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.previous_boundary(self.cursor_offset()), cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.next_boundary(self.cursor_offset()), cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.is_selecting = true;
        if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        } else {
            self.move_to(self.index_for_mouse_position(event.position), cx);
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<'_, Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<'_, Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<'_, Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<'_, Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx);
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<'_, Self>) {
        self.selected_range = offset..offset;
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<'_, Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        cx.notify();
    }

    /// The byte range of the line the cursor is on, excluding the trailing
    /// newline.
    fn current_line_bounds(&self) -> Range<usize> {
        let offset = self.cursor_offset();
        let start = self.content[..offset].rfind('\n').map_or(0, |i| i + 1);
        let end = self.content[offset..]
            .find('\n')
            .map_or(self.content.len(), |i| offset + i);
        start..end
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }
        let (Some(bounds), Some(lines)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if lines.is_empty() {
            return 0;
        }

        let line_height = self.last_line_height;
        let starts = line_starts(&self.content);

        let mut line = lines.len() - 1;
        for i in 0..lines.len() {
            let top = bounds.top() + line_height * i as f32;
            if position.y < top + line_height {
                line = i;
                break;
            }
        }

        let col = lines[line].closest_index_for_x(position.x - bounds.left());
        (starts.get(line).copied().unwrap_or(0) + col).min(self.content.len())
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<'_, Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<'_, Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<'_, Self>) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<'_, Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.marked_range.take();
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.marked_range =
            (!new_text.is_empty()).then(|| range.start..range.start + new_text.len());
        self.selected_range = new_selected_range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .map(|new_range| new_range.start + range.start..new_range.end + range.end)
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());

        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<'_, Self>,
    ) -> Option<Bounds<Pixels>> {
        let lines = self.last_layout.as_ref()?;
        let line_height = self.last_line_height;
        let range = self.range_from_utf16(&range_utf16);
        let starts = line_starts(&self.content);
        let (start_line, start_col) = offset_to_line_col(&starts, range.start);
        let (end_line, end_col) = offset_to_line_col(&starts, range.end);
        let x0 = lines.get(start_line)?.x_for_index(start_col);
        let x1 = lines.get(end_line)?.x_for_index(end_col);
        Some(Bounds::from_corners(
            point(
                bounds.left() + x0,
                bounds.top() + line_height * start_line as f32,
            ),
            point(
                bounds.left() + x1,
                bounds.top() + line_height * (end_line as f32 + 1.),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<'_, Self>,
    ) -> Option<usize> {
        Some(self.offset_to_utf16(self.index_for_mouse_position(point)))
    }
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    lines: Vec<ShapedLine>,
    cursor: Option<PaintQuad>,
    selections: Vec<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let line_count = self.input.read(cx).content.split('\n').count().max(1);
        let line_height = window.line_height();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = (line_height * line_count as f32).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> PrepaintState {
        let accent = cx.global::<Theme>().accent;
        let input = self.input.read(cx);
        let content = input.content.clone();
        let placeholder = input.placeholder.clone();
        let selected_range = input.selected_range.clone();
        let cursor = input.cursor_offset();
        let marked = input.marked_range.clone();

        let style = window.text_style();
        let (display_text, text_color) = if content.is_empty() {
            (placeholder, style.color.opacity(0.4))
        } else {
            (content.clone(), style.color)
        };
        let font = style.font();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();

        let display_starts = line_starts(&display_text);
        let mut lines = Vec::new();
        for (i, segment) in display_text.split('\n').enumerate() {
            let seg_start = display_starts.get(i).copied().unwrap_or(0);
            let runs = segment_runs(segment, seg_start, marked.as_ref(), text_color, &font);
            let shaped = window.text_system().shape_line(
                SharedString::from(segment.to_owned()),
                font_size,
                &runs,
                None,
            );
            lines.push(shaped);
        }

        let content_starts = line_starts(&content);
        let (cursor, selections) = if selected_range.is_empty() {
            let (line, col) = offset_to_line_col(&content_starts, cursor);
            let x = lines.get(line).map_or(px(0.), |l| l.x_for_index(col));
            let quad = fill(
                Bounds::new(
                    point(bounds.left() + x, bounds.top() + line_height * line as f32),
                    size(px(2.), line_height),
                ),
                accent,
            );
            (Some(quad), Vec::new())
        } else {
            let mut selections = Vec::new();
            for (i, &start) in content_starts.iter().enumerate() {
                let Some(line) = lines.get(i) else { break };
                let end = start + line.len();
                if selected_range.start >= end || selected_range.end <= start {
                    continue;
                }
                let lo = selected_range.start.max(start);
                let x0 = line.x_for_index(lo - start);
                let x1 = if selected_range.end > end {
                    line.x_for_index(line.len())
                } else {
                    line.x_for_index(selected_range.end - start)
                };
                selections.push(fill(
                    Bounds::from_corners(
                        point(bounds.left() + x0, bounds.top() + line_height * i as f32),
                        point(
                            bounds.left() + x1,
                            bounds.top() + line_height * (i as f32 + 1.),
                        ),
                    ),
                    accent.opacity(0.3),
                ));
            }
            (None, selections)
        };

        PrepaintState {
            lines,
            cursor,
            selections,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );

        let line_height = window.line_height();
        for selection in prepaint.selections.drain(..) {
            window.paint_quad(selection);
        }

        let lines = std::mem::take(&mut prepaint.lines);
        for (i, line) in lines.iter().enumerate() {
            let origin = point(bounds.origin.x, bounds.origin.y + line_height * i as f32);
            let _ = line.paint(origin, line_height, window, cx);
        }

        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }

        self.input.update(cx, |input, _| {
            input.last_layout = Some(lines);
            input.last_line_height = line_height;
            input.last_bounds = Some(bounds);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let line_height = Theme::BODY.line_height;
        let max_height = line_height * 6.0 + px(12.);

        div()
            .id("composer-input")
            .key_context("TextInput")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::cut))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .text_size(Theme::BODY.size)
            .line_height(line_height)
            .max_h(max_height)
            .overflow_y_scroll()
            .child(TextElement { input: cx.entity() })
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (i, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(i + 1);
        }
    }
    starts
}

fn offset_to_line_col(starts: &[usize], offset: usize) -> (usize, usize) {
    let line = starts
        .iter()
        .rposition(|&start| start <= offset)
        .unwrap_or(0);
    (line, offset - starts.get(line).copied().unwrap_or(0))
}

fn segment_runs(
    segment: &str,
    seg_start: usize,
    marked: Option<&Range<usize>>,
    color: Hsla,
    font: &Font,
) -> Vec<TextRun> {
    let base = TextRun {
        len: segment.len(),
        font: font.clone(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };

    let Some(marked) = marked else {
        return vec![base];
    };
    let seg_end = seg_start + segment.len();
    if marked.start >= seg_end || marked.end <= seg_start {
        return vec![base];
    }

    let mark_start = marked.start.saturating_sub(seg_start).min(segment.len());
    let mark_end = marked.end.saturating_sub(seg_start).min(segment.len());
    let underline = Some(UnderlineStyle {
        color: Some(color),
        thickness: px(1.),
        wavy: false,
    });

    let mut runs = Vec::new();
    if mark_start > 0 {
        runs.push(TextRun {
            len: mark_start,
            ..base.clone()
        });
    }
    if mark_end > mark_start {
        runs.push(TextRun {
            len: mark_end - mark_start,
            underline,
            ..base.clone()
        });
    }
    if mark_end < segment.len() {
        runs.push(TextRun {
            len: segment.len() - mark_end,
            ..base
        });
    }
    runs
}

/// The composer bar, with attachment and emoji buttons around the text
/// input and a trailing send button that becomes a mic when the field is
/// empty.
pub struct Composer {
    input: Entity<TextInput>,
    app_state: Entity<AppState>,
}

impl Composer {
    pub fn new(app_state: Entity<AppState>, cx: &mut Context<'_, Self>) -> Self {
        let input = cx.new(|cx| TextInput::new(cx, "Message"));
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        Self { input, app_state }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<'_, Self>) {
        if event.keystroke.key != "enter" {
            return;
        }
        cx.stop_propagation();
        if event.keystroke.modifiers.shift {
            self.input.update(cx, |input, cx| {
                input.replace_text_in_range(None, "\n", window, cx);
            });
        } else {
            self.submit(cx);
        }
    }

    fn submit(&mut self, cx: &mut Context<'_, Self>) {
        let text = self.input.read(cx).content().trim().to_owned();
        if text.is_empty() {
            return;
        }

        let chat_id = self.app_state.read(cx).selected_chat_id;
        self.app_state.update(cx, move |state, cx| {
            if let Some(chat) = state.chats.iter_mut().find(|chat| chat.id == chat_id) {
                let id = chat.messages.iter().map(|m| m.id).max().unwrap_or(0) + 1;
                chat.messages.push(Message {
                    id,
                    author: Author::Me,
                    body: MessageBody::Text(text),
                    reply: None,
                    timestamp: Timestamp {
                        day_label: "Today",
                        time: "12:04",
                    },
                    read_state: ReadState::Sent,
                });
            }
            cx.notify();
        });

        self.input.update(cx, |input, cx| input.clear(cx));
    }
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let empty = self.input.read(cx).is_empty();
        let send_glyph = if empty { "mic" } else { "send" };

        div()
            .on_key_down(cx.listener(Self::on_key))
            .flex()
            .items_end()
            .gap(space::XS)
            .px(space::SM)
            .py(space::SM)
            .border_t_1()
            .border_color(theme.divider)
            .bg(theme.bg_base)
            .child(composer_icon_button("paperclip", theme))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .px(space::SM)
                    .py(px(6.))
                    .rounded(radius::LG)
                    .bg(theme.bg_surface)
                    .child(self.input.clone()),
            )
            .child(composer_icon_button("smiley", theme))
            .child(
                div()
                    .id("send")
                    .size(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(radius::PILL)
                    .cursor_pointer()
                    .when(!empty, |el| el.bg(theme.accent))
                    .when(empty, |el| el.hover(|style| style.bg(theme.bg_hover)))
                    .active(|style| style.opacity(0.8))
                    .child(icon(send_glyph).w(px(20.)).h(px(20.)).text_color(if empty {
                        theme.text_secondary
                    } else {
                        white()
                    }))
                    .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
            )
    }
}

fn composer_icon_button(name: &'static str, theme: &Theme) -> impl IntoElement + use<> {
    div()
        .id(name)
        .size(px(40.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius::MD)
        .cursor_pointer()
        .hover(|style| style.bg(theme.bg_hover))
        .active(|style| style.opacity(0.7))
        .child(
            icon(name)
                .w(px(22.))
                .h(px(22.))
                .text_color(theme.text_secondary),
        )
}
