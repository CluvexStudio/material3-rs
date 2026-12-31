use std::time::{Duration, Instant};

use material3_render::{Color, Point, Size, cpu};

use crate::input::{Event, Key, KeyEvent, Modifiers, PointerButton, PointerType};
use crate::root::Root;
use crate::semantics::Element;
use crate::ui::Ui;

const FRAME: f64 = 1.0 / 60.0;

/// Runs an interface in memory, with a clock that only the test advances.
///
/// Each frame takes a sixtieth of a second. Methods that take a label find the element as
/// [`find`](Self::find) does.
///
/// # Examples
///
/// ```
/// use material3_ui::{testing::Tester, *};
///
/// let mut t = Tester::new(360.0, 640.0, |ui| {
///     let count = ui.remember(|| 0);
///     let click = Click::new(ui.interaction(), move || count.update(|count| *count += 1));
///     let text = TextSpec::new(format!("{} clicks", count.get()), TextStyle::default());
///     ui.text_node(Modifier::new().click(click), text, Color::BLACK);
/// });
/// t.click("0 clicks");
/// assert!(t.try_find("1 clicks").is_some());
/// ```
#[doc(alias = "ComposeTestRule")]
pub struct Tester {
    /// The interface, for everything that has no method here.
    pub root: Root,
    now: f64,
}

impl Tester {
    /// Creates a window of the given size in dp with one pixel per dp and draws the first frame.
    pub fn new(width: f32, height: f32, content: impl Fn(&mut Ui<'_>) + 'static) -> Self {
        Self::scaled(width, height, 1.0, content)
    }

    /// Creates a window of the given size in dp with `scale` pixels per dp and draws the first
    /// frame.
    pub fn scaled(
        width: f32,
        height: f32,
        scale: f32,
        content: impl Fn(&mut Ui<'_>) + 'static,
    ) -> Self {
        Self::of(Root::new(content), Size::new(width, height), scale)
    }

    /// Takes over an interface that has been created already and draws the first frame.
    pub fn of(mut root: Root, size: Size, scale: f32) -> Self {
        root.resize(size, scale);
        let now = crate::motion::frame_time().max(1.0);
        let mut tester = Self { root, now };
        tester.frame();
        tester
    }

    /// Returns the time of the clock in seconds.
    pub fn now(&self) -> f64 {
        self.now
    }

    /// Advances the clock by one frame and returns whether something was drawn.
    pub fn frame(&mut self) -> bool {
        self.now += FRAME;
        self.root.frame(self.now)
    }

    /// Advances the clock by a number of seconds, frame by frame.
    pub fn advance(&mut self, seconds: f64) {
        for _ in 0..(seconds / FRAME).ceil() as usize {
            self.frame();
        }
    }

    /// Advances the clock until all animations have ended.
    ///
    /// # Panics
    ///
    /// Panics if the interface still changes after 20 seconds on its clock.
    pub fn settle(&mut self) {
        for _ in 0..1200 {
            if !self.root.needs_frame() {
                return;
            }
            self.frame();
        }
        panic!("the interface did not come to rest within 20 seconds");
    }

    /// Waits until `done` returns `true`, for work on other threads. The clock stands still
    /// meanwhile.
    ///
    /// # Panics
    ///
    /// Panics if this takes longer than 20 seconds.
    pub fn wait(&mut self, done: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(start.elapsed().as_secs() < 20, "nothing came within 20 seconds");
            std::thread::sleep(Duration::from_millis(1));
            self.root.frame(self.now);
        }
    }

    /// Returns the element with the given name, value or text inside, or `None` if there is none.
    ///
    /// Elements that are not behind a modal popup are preferred.
    pub fn try_find(&self, label: &str) -> Option<Element> {
        let is_it = |e: &Element| e.label() == label || e.value.as_deref() == Some(label);
        let mut found: Vec<_> = self.root.elements();
        found.retain(|e| is_it(e) || e.texts.iter().any(|text| **text == *label));
        found.into_iter().min_by_key(|e| (e.behind, !is_it(e)))
    }

    /// Returns the element with the given name, value or text inside.
    ///
    /// # Panics
    ///
    /// Panics if there is no such element.
    #[doc(alias = "onNodeWithText")]
    pub fn find(&self, label: &str) -> Element {
        self.try_find(label).unwrap_or_else(|| {
            let all: Vec<_> = self.root.elements().iter().map(|e| e.label().to_owned()).collect();
            panic!("no element {label:?} among {all:?}")
        })
    }

    /// Passes an event to the interface and returns whether something reacted to it.
    pub fn event(&mut self, event: Event) -> bool {
        self.root.handle(event, self.now)
    }

    /// Presses a pointer at a position in the window, in dp.
    pub fn down(&mut self, position: Point, pointer: PointerType) {
        self.event(Event::Down { position, pointer, id: 0, button: PointerButton::Primary });
    }

    /// Moves a pointer to a position in the window, in dp.
    pub fn move_to(&mut self, position: Point, pointer: PointerType) {
        self.event(Event::Move { position, pointer, id: 0 });
    }

    /// Releases a pointer at a position in the window, in dp.
    pub fn up(&mut self, position: Point, pointer: PointerType) {
        self.event(Event::Up { position, pointer, id: 0, button: PointerButton::Primary });
    }

    /// Clicks with the mouse at a position in the window, in dp.
    pub fn click_at(&mut self, position: Point) {
        self.move_to(position, PointerType::Mouse);
        self.down(position, PointerType::Mouse);
        self.frame();
        self.up(position, PointerType::Mouse);
        self.frame();
    }

    /// Clicks with the mouse in the middle of an element.
    ///
    /// # Panics
    ///
    /// Panics if there is no element with this name, value or text inside.
    pub fn click(&mut self, label: &str) {
        self.click_at(self.find(label).bounds.center());
    }

    /// Presses a pointer, moves it evenly to another position within some seconds and releases it.
    pub fn drag(&mut self, from: Point, to: Point, pointer: PointerType, seconds: f64) {
        self.down(from, pointer);
        let steps = (seconds / FRAME).ceil().max(1.0) as usize;
        for i in 1..=steps {
            self.frame();
            self.move_to(from.lerp(to, i as f32 / steps as f32), pointer);
        }
        self.up(to, pointer);
        self.frame();
    }

    /// Turns the mouse wheel at a position by `distance` dp. Positive values scroll down.
    pub fn wheel(&mut self, position: Point, distance: f32) {
        let delta = Point::new(0.0, -distance);
        self.event(Event::Wheel { position, delta, precise: false });
        self.frame();
    }

    /// Presses and releases a key.
    pub fn key(&mut self, key: Key) {
        self.key_with(key, Modifiers::default());
    }

    /// Presses and releases a key while modifier keys are held.
    pub fn key_with(&mut self, key: Key, modifiers: Modifiers) {
        let event = KeyEvent { modifiers, ..KeyEvent::press(key) };
        self.event(Event::Key(event.clone()));
        self.event(Event::Key(KeyEvent { pressed: false, ..event }));
        self.frame();
    }

    /// Types a text with the keyboard, into the text field that has the focus.
    pub fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.key(if c == ' ' { Key::Space } else { Key::Char(c) });
        }
    }

    /// Returns the width and height in pixels and the last frame as RGBA with 8 bits per channel.
    ///
    /// The background is transparent, and the colors are not multiplied by the alpha value.
    pub fn pixels(&mut self) -> (u32, u32, Vec<u8>) {
        let scene = self.root.scene();
        let (width, height) = scene.size();
        (width, height, cpu::render(scene, Color::TRANSPARENT))
    }
}
