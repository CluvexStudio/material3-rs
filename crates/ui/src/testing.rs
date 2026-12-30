use std::time::{Duration, Instant};

use material3_render::{Color, Point, Size, cpu};

use crate::input::{Event, Key, KeyEvent, Modifiers, PointerButton, PointerType};
use crate::root::Root;
use crate::semantics::Element;
use crate::ui::Ui;

const FRAME: f64 = 1.0 / 60.0;

#[doc(alias = "ComposeTestRule")]
pub struct Tester {
    pub root: Root,
    now: f64,
}

impl Tester {
    pub fn new(width: f32, height: f32, content: impl Fn(&mut Ui<'_>) + 'static) -> Self {
        Self::scaled(width, height, 1.0, content)
    }

    pub fn scaled(
        width: f32,
        height: f32,
        scale: f32,
        content: impl Fn(&mut Ui<'_>) + 'static,
    ) -> Self {
        Self::of(Root::new(content), Size::new(width, height), scale)
    }

    pub fn of(mut root: Root, size: Size, scale: f32) -> Self {
        root.resize(size, scale);
        let now = crate::motion::frame_time().max(1.0);
        let mut tester = Self { root, now };
        tester.frame();
        tester
    }

    pub fn now(&self) -> f64 {
        self.now
    }

    pub fn frame(&mut self) -> bool {
        self.now += FRAME;
        self.root.frame(self.now)
    }

    pub fn advance(&mut self, seconds: f64) {
        for _ in 0..(seconds / FRAME).ceil() as usize {
            self.frame();
        }
    }

    pub fn settle(&mut self) {
        for _ in 0..1200 {
            if !self.root.needs_frame() {
                return;
            }
            self.frame();
        }
        panic!("the interface did not come to rest within 20 seconds");
    }

    pub fn wait(&mut self, done: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(start.elapsed().as_secs() < 20, "nothing came within 20 seconds");
            std::thread::sleep(Duration::from_millis(1));
            self.root.frame(self.now);
        }
    }

    pub fn try_find(&self, label: &str) -> Option<Element> {
        let is_it = |e: &Element| e.label() == label || e.value.as_deref() == Some(label);
        let mut found: Vec<_> = self.root.elements();
        found.retain(|e| is_it(e) || e.texts.iter().any(|text| **text == *label));
        found.into_iter().min_by_key(|e| (e.behind, !is_it(e)))
    }

    #[doc(alias = "onNodeWithText")]
    pub fn find(&self, label: &str) -> Element {
        self.try_find(label).unwrap_or_else(|| {
            let all: Vec<_> = self.root.elements().iter().map(|e| e.label().to_owned()).collect();
            panic!("no element {label:?} among {all:?}")
        })
    }

    pub fn event(&mut self, event: Event) -> bool {
        self.root.handle(event, self.now)
    }

    pub fn down(&mut self, position: Point, pointer: PointerType) {
        self.event(Event::Down { position, pointer, id: 0, button: PointerButton::Primary });
    }

    pub fn move_to(&mut self, position: Point, pointer: PointerType) {
        self.event(Event::Move { position, pointer, id: 0 });
    }

    pub fn up(&mut self, position: Point, pointer: PointerType) {
        self.event(Event::Up { position, pointer, id: 0, button: PointerButton::Primary });
    }

    pub fn click_at(&mut self, position: Point) {
        self.move_to(position, PointerType::Mouse);
        self.down(position, PointerType::Mouse);
        self.frame();
        self.up(position, PointerType::Mouse);
        self.frame();
    }

    pub fn click(&mut self, label: &str) {
        self.click_at(self.find(label).bounds.center());
    }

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

    pub fn wheel(&mut self, position: Point, distance: f32) {
        let delta = Point::new(0.0, -distance);
        self.event(Event::Wheel { position, delta, precise: false });
        self.frame();
    }

    pub fn key(&mut self, key: Key) {
        self.key_with(key, Modifiers::default());
    }

    pub fn key_with(&mut self, key: Key, modifiers: Modifiers) {
        let event = KeyEvent { modifiers, ..KeyEvent::press(key) };
        self.event(Event::Key(event.clone()));
        self.event(Event::Key(KeyEvent { pressed: false, ..event }));
        self.frame();
    }

    pub fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.key(if c == ' ' { Key::Space } else { Key::Char(c) });
        }
    }

    pub fn pixels(&mut self) -> (u32, u32, Vec<u8>) {
        let scene = self.root.scene();
        let (width, height) = scene.size();
        (width, height, cpu::render(scene, Color::TRANSPARENT))
    }
}
