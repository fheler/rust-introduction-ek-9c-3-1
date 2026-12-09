//! Browser adapter for the native-testable game core.
//! Trunk bundles this crate as WebAssembly. The rules live in `game_core`.
#![cfg(target_arch = "wasm32")]

use game_core::{Board, Cell, H, Piece, PieceKind, W};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{
    CanvasRenderingContext2d, Document, Element, Event, HtmlAudioElement, HtmlButtonElement,
    HtmlCanvasElement, KeyboardEvent, Window,
};

/// Actions shared by keyboard shortcuts and on-screen controls.
#[derive(Clone, Copy)]
enum Action {
    Left,
    Right,
    Rotate,
    Down,
    Drop,
    Pause,
    Restart,
    Mute,
}

impl Action {
    /// Maps the browser's key name to an action, or returns `None` for unused keys.
    fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "ArrowLeft" => Self::Left,
            "ArrowRight" => Self::Right,
            "ArrowUp" => Self::Rotate,
            "ArrowDown" => Self::Down,
            " " => Self::Drop,
            "p" | "P" => Self::Pause,
            "r" | "R" => Self::Restart,
            "m" | "M" => Self::Mute,
            _ => return None,
        })
    }

    /// Returns true for actions that should repeat while the key is held.
    fn repeats(self) -> bool {
        matches!(self, Self::Left | Self::Right | Self::Down)
    }
}

/// Looks up an HTML element by `id` in `document`.
/// Returns the element or an error that names the missing ID.
fn element(document: &Document, id: &str) -> Result<Element, JsValue> {
    document
        .get_element_by_id(id)
        .ok_or_else(|| JsValue::from_str(&format!("Missing element: {id}")))
}

/// Connects the canvas, keyboard and touch controls to one shared game instance.
/// Called automatically when the WASM module starts. Returns a browser error
/// if a required element, drawing context or event listener cannot be set up.
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    let window = web_sys::window().ok_or_else(|| JsValue::from_str("Missing browser window"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("Missing document"))?;
    let canvas = element(&document, "game")?.dyn_into::<HtmlCanvasElement>()?;
    let context = canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("Missing 2D context"))?
        .dyn_into::<CanvasRenderingContext2d>()?;
    // Rc lets multiple callbacks share one App. RefCell checks mutable borrows at runtime.
    let app = Rc::new(RefCell::new(App::new(canvas, context, &document)?));

    let keyboard_app = Rc::clone(&app);
    let keyboard = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        if event.key() == " "
            && event
                .target()
                .is_some_and(|target| target.is_instance_of::<HtmlButtonElement>())
        {
            // Space still activates a focused button for keyboard-only navigation.
            return;
        }
        if let Some(action) = Action::from_key(&event.key()) {
            // Prevent the page from scrolling when a key is used by the game.
            event.prevent_default();
            if !event.repeat() || action.repeats() {
                keyboard_app.borrow_mut().act(action);
            }
        }
    });
    document.add_event_listener_with_callback("keydown", keyboard.as_ref().unchecked_ref())?;
    keyboard.forget(); // Keep the Rust callback alive for the lifetime of the page.

    // Touch and mouse clicks call the same actions as the keyboard.
    for (id, action) in [
        ("left", Action::Left),
        ("right", Action::Right),
        ("rotate", Action::Rotate),
        ("down", Action::Down),
        ("drop", Action::Drop),
        ("pause", Action::Pause),
        ("restart", Action::Restart),
        ("mute", Action::Mute),
    ] {
        let button_app = Rc::clone(&app);
        let callback =
            Closure::<dyn FnMut(Event)>::new(move |_| button_app.borrow_mut().act(action));
        element(&document, id)?
            .add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
        callback.forget();
    }

    start_animation(window, app)
}

type Frame = Closure<dyn FnMut(f64)>;

/// Schedules the animation loop on `window` for the shared `app`.
/// Each callback redraws the board. Elapsed time determines the gravity steps.
/// Returns an error if the first frame cannot be scheduled.
fn start_animation(window: Window, app: Rc<RefCell<App>>) -> Result<(), JsValue> {
    let slot = Rc::new(RefCell::new(None::<Frame>));
    let next_frame = Rc::clone(&slot);
    let frame_window = window.clone();
    // The animation closure holds its own slot so it can schedule the next frame.
    let mut previous_time = None;
    *slot.borrow_mut() = Some(Closure::new(move |now: f64| {
        let elapsed = previous_time
            .replace(now)
            .map_or(0.0, |previous| (now - previous) / 1000.0);
        {
            let mut app = app.borrow_mut();
            // Limit catch-up if the tab was inactive and the next frame arrives late.
            app.update(elapsed.clamp(0.0, 0.25));
            app.draw();
        }
        if let Some(frame) = next_frame.borrow().as_ref() {
            let _ = frame_window.request_animation_frame(frame.as_ref().unchecked_ref());
        }
    }));
    let frame = slot.borrow();
    window.request_animation_frame(frame.as_ref().unwrap().as_ref().unchecked_ref())?;
    Ok(())
}

/// Browser state: the board, drop timer, controls, drawing context and sound.
struct App {
    context: CanvasRenderingContext2d,
    width: f64,
    height: f64,
    cell: f64,
    board: Board,
    drop_timer: f64,
    paused: bool,
    muted: bool,
    score: Element,
    lines: Element,
    next: Element,
    pause: Element,
    mute: Element,
    drop_sound: HtmlAudioElement,
}

impl App {
    /// Uses the `canvas` size and its 2D `context` to set up a new game.
    /// Looks up controls in `document` and returns an error if an element is missing.
    fn new(
        canvas: HtmlCanvasElement,
        context: CanvasRenderingContext2d,
        document: &Document,
    ) -> Result<Self, JsValue> {
        let width = f64::from(canvas.width());
        let height = f64::from(canvas.height());
        Ok(Self {
            context,
            width,
            height,
            cell: (width / W as f64).min(height / H as f64),
            board: Board::default(),
            drop_timer: 0.0,
            paused: false,
            muted: false,
            score: element(document, "score")?,
            lines: element(document, "lines")?,
            next: element(document, "next")?,
            pause: element(document, "pause")?,
            mute: element(document, "mute")?,
            drop_sound: element(document, "drop-sound")?.dyn_into()?,
        })
    }

    /// Applies the provided `action` in place, with no return value.
    /// Movement and drops are ignored while paused or after game over.
    fn act(&mut self, action: Action) {
        match action {
            Action::Restart => {
                self.board = Board::default();
                self.drop_timer = 0.0;
                self.paused = false;
                return;
            }
            Action::Mute => {
                self.muted = !self.muted;
                self.drop_sound.set_muted(self.muted);
                return;
            }
            Action::Pause if !self.board.game_over => {
                self.paused = !self.paused;
                return;
            }
            _ if self.paused || self.board.game_over => return,
            _ => {}
        }

        match action {
            Action::Left => self.board.move_side(-1),
            Action::Right => self.board.move_side(1),
            Action::Rotate => self.board.rotate_cw(),
            Action::Down => {
                self.board.soft_drop();
                self.drop_timer = 0.0;
            }
            Action::Drop => {
                self.board.hard_drop();
                self.drop_timer = 0.0;
                if !self.muted {
                    // This is a user gesture, so normal browser autoplay rules permit playback.
                    self.drop_sound.set_current_time(0.0);
                    let _ = self.drop_sound.play();
                }
            }
            _ => {}
        }
    }

    /// Accumulates `elapsed` seconds and advances gravity for each full interval.
    /// Mutates the board in place. Every ten cleared lines shorten the interval.
    fn update(&mut self, elapsed: f64) {
        if self.paused || self.board.game_over {
            return;
        }
        let level = self.board.lines_cleared / 10;
        let interval = (0.8 - f64::from(level) * 0.05).max(0.1);
        self.drop_timer += elapsed;
        while self.drop_timer >= interval && !self.board.game_over {
            self.drop_timer -= interval;
            self.board.soft_drop();
        }
    }

    /// Draws the settled blocks, ghost, and active piece without changing the board.
    fn draw(&self) {
        self.context.set_fill_style_str("#111927");
        self.context.fill_rect(0.0, 0.0, self.width, self.height);

        for (row, cells) in self.board.cells.iter().enumerate() {
            for (column, cell) in cells.iter().enumerate() {
                if let Cell::Solid(kind) = cell {
                    self.draw_block(column as i32, row as i32, *kind);
                } else {
                    self.context.set_stroke_style_str("#1d2b40");
                    self.context.stroke_rect(
                        column as f64 * self.cell + 0.5,
                        row as f64 * self.cell + 0.5,
                        self.cell - 1.0,
                        self.cell - 1.0,
                    );
                }
            }
        }

        if !self.board.game_over {
            let ghost = self.board.ghost_piece();
            for (column, row) in visible_blocks(ghost) {
                self.context.set_stroke_style_str(piece_color(ghost.kind));
                self.context.stroke_rect(
                    f64::from(column) * self.cell + 2.0,
                    f64::from(row) * self.cell + 2.0,
                    self.cell - 4.0,
                    self.cell - 4.0,
                );
            }
            for (column, row) in visible_blocks(self.board.active) {
                self.draw_block(column, row, self.board.active.kind);
            }
        }

        write_label(&self.score, &self.board.score.to_string());
        write_label(&self.lines, &self.board.lines_cleared.to_string());
        write_label(&self.next, &format!("{:?}", self.board.next));
        write_label(&self.pause, if self.paused { "Resume" } else { "Pause" });
        write_label(
            &self.mute,
            if self.muted { "Sound off" } else { "Sound on" },
        );

        if self.board.game_over {
            self.overlay("Game over", "Press R or select Restart");
        } else if self.paused {
            self.overlay("Paused", "Press P or select Resume");
        }
    }

    /// Draws one cell at `column` and `row`, using the color for `kind`.
    fn draw_block(&self, column: i32, row: i32, kind: PieceKind) {
        self.context.set_fill_style_str(piece_color(kind));
        self.context.fill_rect(
            f64::from(column) * self.cell + 1.0,
            f64::from(row) * self.cell + 1.0,
            self.cell - 2.0,
            self.cell - 2.0,
        );
    }

    /// Draws the `title` and control `hint` over the paused or finished game.
    fn overlay(&self, title: &str, hint: &str) {
        self.context.set_fill_style_str("rgba(10,18,31,0.86)");
        self.context
            .fill_rect(0.0, self.height / 2.0 - 52.0, self.width, 104.0);
        self.context.set_fill_style_str("#edf4ff");
        self.context.set_text_align("center");
        self.context.set_font("bold 25px system-ui");
        let _ = self
            .context
            .fill_text(title, self.width / 2.0, self.height / 2.0);
        self.context.set_font("14px system-ui");
        let _ = self
            .context
            .fill_text(hint, self.width / 2.0, self.height / 2.0 + 26.0);
    }
}

/// Returns an iterator over the blocks at or below the top edge of the board.
fn visible_blocks(piece: Piece) -> impl Iterator<Item = (i32, i32)> {
    piece.blocks().into_iter().filter(|&(_, row)| row >= 0)
}

/// Writes `label` to the HTML `element` only when the text changes.
fn write_label(element: &Element, label: &str) {
    if element.text_content().as_deref() != Some(label) {
        element.set_text_content(Some(label));
    }
}

/// Returns the fixed CSS color for the given shape.
fn piece_color(kind: PieceKind) -> &'static str {
    match kind {
        PieceKind::I => "#6ee7f2",
        PieceKind::O => "#f8cf66",
        PieceKind::T => "#cb9cff",
        PieceKind::S => "#8ee4ad",
        PieceKind::Z => "#ff93a1",
        PieceKind::J => "#90baff",
        PieceKind::L => "#ffad69",
    }
}
