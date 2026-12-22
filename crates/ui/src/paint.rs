use std::rc::Rc;

use material3_render::{Brush, Color, Point, Radii, Rect, Scene, Size};

use crate::canvas::Canvas;
use crate::layout::{Axis, Policy};
use crate::modifier::{Mod, Outline, Shape};
use crate::state::{Phase, observe};
use crate::tree::{Core, NodeId};

const CULL_MARGIN: f32 = 160.0;
const MOST_WINDOWS: f32 = 4.0;
const SHADOW_REACH: f32 = 30.0;

impl Core {
    pub fn paint(&mut self, scene: &mut Scene) {
        self.needs_draw = false;
        self.redraw_at = None;
        let observer = self.observer(NodeId::NONE, Phase::Draw);
        observe(Some(observer), || {
            self.paint_node(self.root, scene);
            for popup in self.popups.clone() {
                if self.get(popup).is_some() {
                    self.paint_node(popup, scene);
                }
            }
        });
    }

    fn paint_node(&mut self, id: NodeId, scene: &mut Scene) {
        let node = self.node(id);
        let bounds = Rect::from_origin_size(node.position, node.size);
        if !node.is_laid_out() || scene.is_clipped_out(&bounds.expand(CULL_MARGIN)) {
            return;
        }
        let mods = node.mods.clone();
        let position = node.position;
        let outer = scene.current_transform();
        scene.translate(position.x, position.y);
        self.paint_level(id, &mods, 0, scene);
        scene.set_transform(outer);
    }

    fn paint_level(&mut self, id: NodeId, mods: &Rc<[Mod]>, i: usize, scene: &mut Scene) {
        let Some(m) = mods.get(i) else {
            return self.paint_content(id, scene);
        };
        let node = self.node(id);
        let (size, rtl) = (node.levels[i].size, node.rtl);
        let step = node.levels[i].offset;
        let bounds = size.to_rect();
        match m {
            Mod::Background(color, shape) => {
                let color = color.get();
                if color.a > 0.0 {
                    fill(scene, size, &shape.get(), rtl, &Brush::Solid(color));
                }
            }
            Mod::BackgroundBrush(brush, shape) => fill(scene, size, &shape.get(), rtl, brush),
            Mod::Border(width, color, shape) => {
                self.paint_inner(id, mods, i, step, scene);
                let (width, color) = (self.ceil(width.get()), color.get());
                if width > 0.0 && color.a > 0.0 {
                    stroke(scene, size, &shape.get(), rtl, width, &Brush::Solid(color));
                }
                return;
            }
            Mod::Shadow(elevation, shape) => {
                let elevation = elevation.get();
                if elevation > 0.0 {
                    let radii = match shape.get().outline(size, rtl) {
                        Outline::Rounded(radii) => radii,
                        Outline::Path(_) => Radii::all(size.min_side() * 0.4),
                    };
                    shadow(scene, bounds, radii, elevation, self.window.peek());
                }
            }
            Mod::Clip(shape) => {
                scene.save();
                match shape.get().outline(size, rtl) {
                    Outline::Rounded(radii) => scene.clip_rrect(bounds, radii),
                    Outline::Path(path) => scene.clip_path(&path),
                }
                self.paint_level(id, mods, i + 1, scene);
                scene.restore();
                return;
            }
            Mod::Layer(layer) => {
                let layer = layer.get();
                if layer.alpha <= 0.0 {
                    return;
                }
                scene.save();
                scene.transform(layer.matrix(size));
                if layer.alpha < 1.0 {
                    if self.is_single_shape(id, &mods[i + 1..]) {
                        scene.fade(layer.alpha);
                    } else {
                        scene.layer(bounds.expand(CULL_MARGIN), layer.alpha);
                    }
                }
                self.paint_level(id, mods, i + 1, scene);
                scene.restore();
                return;
            }
            Mod::Scroll { state, axis, .. } => {
                state.offset();
                scene.save();
                let (h, v) = match axis {
                    Axis::Horizontal => (0.0, SHADOW_REACH),
                    Axis::Vertical => (SHADOW_REACH, 0.0),
                };
                let visible = Rect::new(bounds.x0 - h, bounds.y0 - v, bounds.x1 + h, bounds.y1 + v);
                scene.clip_rect(visible);
                scene.transform(self.step(self.node(id), i));
                self.paint_level(id, mods, i + 1, scene);
                scene.restore();
                return;
            }
            Mod::Scroller(scroller) => {
                if let Some(by) = self.input.stretches.of(id, scroller.axis) {
                    let by = scroller.axis.point(by * scroller.sign(rtl), 0.0);
                    scene.save();
                    scene.stretch(bounds, by);
                    self.paint_inner(id, mods, i, step, scene);
                    scene.restore();
                    return;
                }
            }
            Mod::Offset(offset) => {
                offset.get();
                let outer = scene.current_transform();
                scene.transform(self.step(self.node(id), i));
                self.paint_level(id, mods, i + 1, scene);
                scene.set_transform(outer);
                return;
            }
            Mod::DrawBehind(draw) => self.draw(draw, size, rtl, scene),
            Mod::DrawFront(draw) => {
                self.paint_inner(id, mods, i, step, scene);
                self.draw(draw, size, rtl, scene);
                return;
            }
            Mod::Cached => return self.paint_cached(id, mods, i, step, scene),
            Mod::TextInput(input) => {
                self.is_fleeting = true;
                if let Some(next) = input.paint(scene, size, self.now, !self.input.is_away) {
                    self.redraw_at = Some(self.redraw_at.map_or(next, |t| t.min(next)));
                }
            }
            _ => {}
        }
        self.paint_inner(id, mods, i, step, scene);
    }

    fn paint_inner(
        &mut self,
        id: NodeId,
        mods: &Rc<[Mod]>,
        i: usize,
        step: Point,
        scene: &mut Scene,
    ) {
        if step == Point::ZERO {
            return self.paint_level(id, mods, i + 1, scene);
        }
        let outer = scene.current_transform();
        scene.translate(step.x, step.y);
        self.paint_level(id, mods, i + 1, scene);
        scene.set_transform(outer);
    }

    fn paint_cached(
        &mut self,
        id: NodeId,
        mods: &Rc<[Mod]>,
        i: usize,
        step: Point,
        scene: &mut Scene,
    ) {
        let recording = self.node_mut(id).recording.take();
        if let Some(recording) = recording.filter(|recording| scene.replay(recording)) {
            self.node_mut(id).recording = Some(recording);
            return;
        }
        let size = self.node(id).levels[i].size;
        let Some(bounds) = area_to_keep(size, self.window.peek()) else {
            return self.paint_inner(id, mods, i, step, scene);
        };
        let redraw_at = self.redraw_at.take();
        let was_fleeting = std::mem::take(&mut self.is_fleeting);
        let observer = self.observer(id, Phase::Draw);
        let bounds = (!scene.is_clipped_out(&size.to_rect())).then_some(bounds);
        let recording = observe(Some(observer), || {
            scene.record(bounds, |scene| self.paint_inner(id, mods, i, step, scene))
        });
        scene.replay(&recording);
        if self.redraw_at.is_none() && !self.is_fleeting {
            self.node_mut(id).recording = Some(Box::new(recording));
            self.has_recordings = true;
        }
        self.is_fleeting |= was_fleeting;
        self.redraw_at = self.redraw_at.into_iter().chain(redraw_at).reduce(f64::min);
    }

    fn draw(
        &mut self,
        draw: &Rc<dyn Fn(&mut Canvas<'_>)>,
        size: Size,
        rtl: bool,
        scene: &mut Scene,
    ) {
        scene.save();
        let (fonts, clock, redraw_at) = (&mut self.fonts, self.clock, &mut self.redraw_at);
        draw(&mut Canvas { scene, fonts, size, rtl, clock, redraw_at });
        scene.restore();
    }

    fn paint_content(&mut self, id: NodeId, scene: &mut Scene) {
        let node = self.node(id);
        if matches!(node.policy, Policy::Text) {
            let text = node.text.as_ref().expect("text nodes carry text");
            if let Some((_, layout)) = &text.layout {
                layout.paint(scene, Point::ZERO, &Brush::Solid(text.color.get()));
            }
        }
        for &child in self.stacked(id).iter() {
            self.paint_node(child, scene);
        }
    }

    fn is_single_shape(&self, id: NodeId, inner: &[Mod]) -> bool {
        let draws = inner.iter().filter(|m| {
            matches!(
                m,
                Mod::Background(..)
                    | Mod::BackgroundBrush(..)
                    | Mod::Border(..)
                    | Mod::Shadow(..)
                    | Mod::DrawBehind(_)
                    | Mod::DrawFront(_)
                    | Mod::TextInput(_)
            )
        });
        let node = self.node(id);
        let content = matches!(node.policy, Policy::Text) as usize + node.flat.len() * 2;
        draws.count() + content <= 1
    }
}

pub(crate) fn area_to_keep(size: Size, window: Size) -> Option<Rect> {
    let (x, y) = (window.width + CULL_MARGIN, window.height + CULL_MARGIN);
    let is_usual = size.width * size.height <= MOST_WINDOWS * window.width * window.height;
    is_usual.then(|| Rect::new(-x, -y, size.width + x, size.height + y))
}

pub(crate) fn fill(scene: &mut Scene, size: Size, shape: &Shape, rtl: bool, brush: &Brush) {
    match shape.outline(size, rtl) {
        Outline::Rounded(radii) => scene.fill_rrect(size.to_rect(), radii, brush),
        Outline::Path(path) => scene.fill_path(&path, brush),
    }
}

pub(crate) fn stroke(
    scene: &mut Scene,
    size: Size,
    shape: &Shape,
    rtl: bool,
    width: f32,
    brush: &Brush,
) {
    match shape.outline(size, rtl) {
        Outline::Rounded(radii) => scene.stroke_rrect(size.to_rect(), radii, width, brush),
        Outline::Path(path) => {
            scene.save();
            scene.clip_path(&path);
            scene.stroke_path(&path, &material3_render::Stroke::round(width * 2.0), brush);
            scene.restore();
        }
    }
}

fn shadow(scene: &mut Scene, rect: Rect, radii: Radii, elevation: f32, window: Size) {
    const HEIGHT: f32 = 500.0;
    const RADIUS: f32 = 800.0;
    const AMBIENT: Color = Color::BLACK.with_alpha(0.039);
    const SPOT: Color = Color::BLACK.with_alpha(0.19);
    const REACH: Point = Point::new(240.0, 900.0);

    let radii = radii.resolve(rect.size());
    let grow = |scale: f32, by: f32| Radii(radii.map(|r| r * scale + by));

    let spread = elevation * 0.5;
    scene.shadow(rect.expand(spread), grow(1.0, spread), spread, AMBIENT);

    let ratio = (elevation / (HEIGHT - elevation)).clamp(0.0, 0.95);
    let scale = scene.current_transform().mean_scale().max(1e-6);
    let center = scene.place_in_window(rect.center());
    let away = Point::new(
        (center.x / scale - window.width * 0.5).clamp(-REACH.x, REACH.x),
        (center.y / scale).clamp(0.0, REACH.y),
    );
    let blur = RADIUS * ratio;
    let grown = rect.size();
    let cast = Rect::from_center_size(
        rect.center() + away * ratio,
        Size::new(grown.width * (1.0 + ratio), grown.height * (1.0 + ratio)),
    );
    scene.shadow(cast.expand(blur), grow(1.0 + ratio, blur), blur * 2.0, SPOT);
}
