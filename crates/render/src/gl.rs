mod api;
mod context;

use std::ffi::{CStr, c_int, c_void};
use std::mem::offset_of;

use api::Gl;
use context::Context;
pub use context::{Display, Error, Surface, Window};

use crate::atlas::{Atlas, MaskTexture};
use crate::color::Color;
use crate::damage::{Area, Damage};
use crate::image::Image;
use crate::mask::FastMap;
use crate::ramps::RAMP_WIDTH;
use crate::scene::{Draw, Prim, Scene, Source};

const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
const GL_TRIANGLE_STRIP: u32 = 5;
const GL_ONE: u32 = 1;
const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
const GL_DITHER: u32 = 0x0BD0;
const GL_BLEND: u32 = 0x0BE2;
const GL_SCISSOR_TEST: u32 = 0x0C11;
const GL_UNPACK_ALIGNMENT: u32 = 0x0CF5;
const GL_MAX_TEXTURE_SIZE: u32 = 0x0D33;
const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_UNSIGNED_INT: u32 = 0x1405;
const GL_FLOAT: u32 = 0x1406;
const GL_RED: u32 = 0x1903;
const GL_RGBA: u32 = 0x1908;
const GL_NEAREST: u32 = 0x2600;
const GL_LINEAR: u32 = 0x2601;
const GL_LINEAR_MIPMAP_LINEAR: u32 = 0x2703;
const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
const GL_TEXTURE_WRAP_S: u32 = 0x2802;
const GL_TEXTURE_WRAP_T: u32 = 0x2803;
const GL_RGBA8: u32 = 0x8058;
const GL_CLAMP_TO_EDGE: u32 = 0x812F;
const GL_R8: u32 = 0x8229;
const GL_TEXTURE0: u32 = 0x84C0;
const GL_ARRAY_BUFFER: u32 = 0x8892;
const GL_STREAM_DRAW: u32 = 0x88E0;
const GL_FRAGMENT_SHADER: u32 = 0x8B30;
const GL_VERTEX_SHADER: u32 = 0x8B31;
const GL_LINK_STATUS: u32 = 0x8B82;
const GL_COLOR_ATTACHMENT0: u32 = 0x8CE0;
const GL_FRAMEBUFFER: u32 = 0x8D40;

const MASKS: u32 = 0;
const RAMPS: u32 = 1;
const IMAGE: u32 = 2;

const KEEP_FRAMES: u32 = 120;

#[derive(Clone, Copy)]
struct Target {
    texture: u32,
    framebuffer: u32,
}

struct Layer {
    target: Target,
    size: (u32, u32),
    used: u32,
}

struct Masks {
    gl: &'static Gl,
    texture: u32,
}

struct Renderer {
    gl: &'static Gl,
    view: c_int,
    atlas: Atlas,
    masks: Masks,
    ramps: u32,
    ramp_rows: usize,
    known_ramps: Vec<u64>,
    images: FastMap<u64, (u32, u32)>,
    layers: Vec<Layer>,
    max_size: u32,
    frame: u32,
}

impl Renderer {
    fn new(gl: &'static Gl) -> Result<Self, Error> {
        let program = program(gl)?;
        let uniform = |name: &CStr| unsafe { (gl.get_uniform_location)(program, name.as_ptr()) };
        let mut max_size = 0;
        unsafe {
            (gl.use_program)(program);
            for (name, unit) in [(c"masks", MASKS), (c"ramps", RAMPS), (c"image", IMAGE)] {
                (gl.uniform_1i)(uniform(name), unit as c_int);
            }
            (gl.enable)(GL_BLEND);
            (gl.blend_func)(GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
            (gl.disable)(GL_DITHER);
            (gl.pixel_store)(GL_UNPACK_ALIGNMENT, 1);
            (gl.get_integer)(GL_MAX_TEXTURE_SIZE, &mut max_size);

            let (mut array, mut buffer) = (0, 0);
            (gl.gen_vertex_arrays)(1, &mut array);
            (gl.bind_vertex_array)(array);
            (gl.gen_buffers)(1, &mut buffer);
            (gl.bind_buffer)(GL_ARRAY_BUFFER, buffer);
            for attribute in 0..=10 {
                (gl.enable_vertex_attrib_array)(attribute);
                (gl.vertex_attrib_divisor)(attribute, 1);
            }
        }
        let max_size = max_size as u32;
        let mut masks = Masks { gl, texture: 0 };
        let atlas = Atlas::new(max_size, &mut masks);
        let ramp_rows = 32;
        let ramps = ramp_texture(gl, ramp_rows);
        Ok(Self {
            gl,
            view: uniform(c"view"),
            atlas,
            masks,
            ramps,
            ramp_rows,
            known_ramps: Vec::new(),
            images: FastMap::default(),
            layers: Vec::new(),
            max_size,
            frame: 0,
        })
    }

    fn prepare(&mut self, scene: &mut Scene) {
        self.frame += 1;
        self.atlas.place(scene, &mut self.masks);
        self.upload(scene);
    }

    fn draw(
        &mut self,
        scene: &Scene,
        below: c_int,
        background: Color,
        part: Option<(&Damage, Area)>,
    ) {
        let gl = self.gl;
        let culled = part.and_then(|(damage, area)| damage.cull(scene, area));
        let (prims, draws): (&[Prim], Vec<Option<&[Draw]>>) = match &culled {
            Some((prims, layers)) => (prims, layers.iter().map(Option::as_deref).collect()),
            None => (&scene.prims, scene.layers.iter().map(|l| Some(&l.draws[..])).collect()),
        };
        let instances: &[u8] = bytemuck::cast_slice(prims);
        unsafe {
            let data = instances.as_ptr().cast();
            (gl.buffer_data)(GL_ARRAY_BUFFER, instances.len() as isize, data, GL_STREAM_DRAW);
            if part.is_some() {
                (gl.enable)(GL_SCISSOR_TEST);
            }
        }

        let mut assigned = vec![usize::MAX; scene.layers.len()];
        for index in scene.order.iter().map(|&index| index as usize) {
            if index != 0 && draws[index].is_some() {
                let [_, _, width, height] = scene.layers[index].bounds;
                assigned[index] = self.layer(width, height);
            }
        }
        let (mut first, mut image) = (None, None);
        for index in scene.order.iter().map(|&index| index as usize) {
            let Some(draws) = draws[index] else { continue };
            let (target, clear) = match index {
                0 => (None, background),
                _ => (Some(self.layers[assigned[index]].target), Color::TRANSPARENT),
            };
            let bounds = scene.layers[index].bounds;
            let [x, y, width, height] = bounds;
            let up = if target.is_some() { 2.0 } else { -2.0 };
            let below = if target.is_some() { 0 } else { below };
            unsafe {
                (gl.bind_framebuffer)(
                    GL_FRAMEBUFFER,
                    target.map_or(0, |target| target.framebuffer),
                );
                (gl.viewport)(0, below, width as c_int, height as c_int);
                if let Some((_, area)) = part {
                    let [left, top, columns, rows] = area.intersect(&Area::new(bounds)).parts();
                    let first = top - y as c_int;
                    let first = match target {
                        Some(_) => first,
                        None => below + height as c_int - first - rows,
                    };
                    (gl.scissor)(left - x as c_int, first, columns, rows);
                }
                let Color { r, g, b, a } = clear;
                (gl.clear_color)(r * a, g * a, b * a, a);
                (gl.clear)(GL_COLOR_BUFFER_BIT);
                let (sx, sy) = (2.0 / width as f32, up / height as f32);
                (gl.uniform_4f)(self.view, x as f32, y as f32, sx, sy);
                for draw in draws {
                    let source = match &draw.source {
                        Source::None => image.unwrap_or(self.ramps),
                        Source::Image(image) => self.images[&image.id()].0,
                        Source::Layer(layer) => {
                            self.layers[assigned[*layer as usize]].target.texture
                        }
                    };
                    if image != Some(source) {
                        image = Some(source);
                        (gl.active_texture)(GL_TEXTURE0 + IMAGE);
                        (gl.bind_texture)(GL_TEXTURE_2D, source);
                    }
                    if first != Some(draw.start) {
                        first = Some(draw.start);
                        self.start_at(draw.start);
                    }
                    let count = (draw.end - draw.start) as c_int;
                    (gl.draw_arrays_instanced)(GL_TRIANGLE_STRIP, 0, 4, count);
                }
            }
        }
        if part.is_some() {
            unsafe { (gl.disable)(GL_SCISSOR_TEST) };
        }
        self.forget(self.frame.saturating_sub(KEEP_FRAMES));
    }

    fn upload(&mut self, scene: &Scene) {
        let gl = self.gl;
        if scene.ramps.len() > self.ramp_rows {
            unsafe { (gl.delete_textures)(1, &self.ramps) };
            self.ramp_rows = scene.ramps.len().next_power_of_two();
            self.ramps = ramp_texture(gl, self.ramp_rows);
            self.known_ramps.clear();
        }
        for rows in scene.ramps.changes(&mut self.known_ramps) {
            let area = [0, rows.start as u32, RAMP_WIDTH as u32, rows.len() as u32];
            write(gl, RAMPS, self.ramps, 0, area, GL_RGBA, scene.ramps.pixels(rows));
        }
        for draw in scene.layers.iter().flat_map(|layer| &layer.draws) {
            if let Source::Image(image) = &draw.source {
                let max_size = self.max_size;
                let new = || (upload_image(gl, image, max_size), 0);
                self.images.entry(image.id()).or_insert_with(new).1 = self.frame;
            }
        }
    }

    fn start_at(&self, instance: u32) {
        let gl = self.gl;
        let (stride, float) = (size_of::<Prim>() as c_int, GL_FLOAT);
        let at = |offset: usize| (instance as usize * size_of::<Prim>() + offset) as *const c_void;
        unsafe {
            for attribute in 0..8 {
                let offset = at(attribute as usize * 16);
                (gl.vertex_attrib_pointer)(attribute, 4, float, 0, stride, offset);
            }
            let (color, flags) = (at(offset_of!(Prim, color)), at(offset_of!(Prim, flags)));
            (gl.vertex_attrib_pointer)(8, 4, GL_UNSIGNED_BYTE, 1, stride, color);
            (gl.vertex_attrib_i_pointer)(9, 1, GL_UNSIGNED_INT, stride, flags);
            (gl.vertex_attrib_pointer)(10, 1, float, 0, stride, at(offset_of!(Prim, width)));
        }
    }

    fn layer(&mut self, width: u32, height: u32) -> usize {
        let fits = |layer: &Layer| {
            let (w, h) = layer.size;
            let most = (width * height * 4).max(256 * 256);
            layer.used != self.frame && w >= width && h >= height && w * h <= most
        };
        let found = self.layers.iter().position(fits).unwrap_or_else(|| {
            let round = |side: u32| side.next_multiple_of(128).min(self.max_size);
            let size = (round(width), round(height));
            self.layers.push(Layer { target: target(self.gl, size), size, used: 0 });
            self.layers.len() - 1
        });
        self.layers[found].used = self.frame;
        found
    }

    fn forget(&mut self, since: u32) {
        let gl = self.gl;
        self.images.retain(|_, &mut (texture, used)| {
            if used < since {
                unsafe { (gl.delete_textures)(1, &texture) };
            }
            used >= since
        });
        self.layers.retain(|layer| {
            if layer.used < since {
                delete(gl, layer.target);
            }
            layer.used >= since
        });
    }
}

impl MaskTexture for Masks {
    fn resize(&mut self, size: u32) {
        unsafe { (self.gl.delete_textures)(1, &self.texture) };
        self.texture = match size {
            0 => 0,
            _ => texture(self.gl, MASKS, GL_R8, (size, size), 1, GL_NEAREST),
        };
    }

    fn write(&mut self, area: [u32; 4], pixels: &[u8]) {
        write(self.gl, MASKS, self.texture, 0, area, GL_RED, pixels);
    }
}

fn program(gl: &Gl) -> Result<u32, Error> {
    let shaders = [
        (GL_VERTEX_SHADER, include_str!("gl/shader.vert")),
        (GL_FRAGMENT_SHADER, include_str!("gl/shader.frag")),
    ];
    unsafe {
        let program = (gl.create_program)();
        for (kind, source) in shaders {
            let shader = (gl.create_shader)(kind);
            let (text, length) = (source.as_ptr().cast(), source.len() as c_int);
            (gl.shader_source)(shader, 1, &text, &length);
            (gl.compile_shader)(shader);
            (gl.attach_shader)(program, shader);
            (gl.delete_shader)(shader);
        }
        (gl.link_program)(program);
        let mut is_linked = 0;
        (gl.get_program)(program, GL_LINK_STATUS, &mut is_linked);
        if is_linked == 0 {
            let mut log = [0u8; 1024];
            let size = log.len() as c_int - 1;
            (gl.get_program_info_log)(program, size, &mut 0, log.as_mut_ptr().cast());
            let log = CStr::from_bytes_until_nul(&log).unwrap_or(c"").to_string_lossy();
            eprintln!("graphics: {log}");
            return Err(Error::Failed("glLinkProgram", (gl.get_error)() as i32));
        }
        (gl.release_shader_compiler)();
        Ok(program)
    }
}

fn ramp_texture(gl: &Gl, rows: usize) -> u32 {
    texture(gl, RAMPS, GL_RGBA8, (RAMP_WIDTH as u32, rows as u32), 1, GL_LINEAR)
}

fn texture(
    gl: &Gl,
    unit: u32,
    format: u32,
    (width, height): (u32, u32),
    levels: u32,
    filter: u32,
) -> u32 {
    let mut texture = 0;
    let smallest = if levels > 1 { GL_LINEAR_MIPMAP_LINEAR } else { filter };
    let parameters = [
        (GL_TEXTURE_MIN_FILTER, smallest),
        (GL_TEXTURE_MAG_FILTER, filter),
        (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
        (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE),
    ];
    unsafe {
        (gl.active_texture)(GL_TEXTURE0 + unit);
        (gl.gen_textures)(1, &mut texture);
        (gl.bind_texture)(GL_TEXTURE_2D, texture);
        let (levels, width, height) = (levels as c_int, width as c_int, height as c_int);
        (gl.tex_storage)(GL_TEXTURE_2D, levels, format, width, height);
        for (name, value) in parameters {
            (gl.tex_parameter)(GL_TEXTURE_2D, name, value as c_int);
        }
    }
    texture
}

fn write(
    gl: &Gl,
    unit: u32,
    texture: u32,
    level: u32,
    area: [u32; 4],
    channels: u32,
    pixels: &[u8],
) {
    let size = if channels == GL_RGBA { 4 } else { 1 };
    assert!(pixels.len() >= area[2] as usize * area[3] as usize * size);
    let [x, y, width, height] = area.map(|v| v as c_int);
    let data = pixels.as_ptr().cast();
    unsafe {
        (gl.active_texture)(GL_TEXTURE0 + unit);
        (gl.bind_texture)(GL_TEXTURE_2D, texture);
        (gl.tex_sub_image)(
            GL_TEXTURE_2D,
            level as c_int,
            x,
            y,
            width,
            height,
            channels,
            GL_UNSIGNED_BYTE,
            data,
        );
    }
}

fn upload_image(gl: &Gl, image: &Image, max_size: u32) -> u32 {
    let fits = |level: &u32| {
        let (width, height) = image.dimensions(*level);
        width <= max_size && height <= max_size
    };
    let first = (0..image.levels()).find(fits).expect("a single pixel fits");
    let levels = image.levels() - first;
    let texture = texture(gl, IMAGE, GL_RGBA8, image.dimensions(first), levels, GL_LINEAR);
    for level in first..image.levels() {
        let (width, height) = image.dimensions(level);
        let area = [0, 0, width, height];
        write(gl, IMAGE, texture, level - first, area, GL_RGBA, image.pixels_from(level));
    }
    texture
}

fn target(gl: &Gl, size: (u32, u32)) -> Target {
    let texture = texture(gl, IMAGE, GL_RGBA8, size, 1, GL_LINEAR);
    let mut framebuffer = 0;
    unsafe {
        (gl.gen_framebuffers)(1, &mut framebuffer);
        (gl.bind_framebuffer)(GL_FRAMEBUFFER, framebuffer);
        let (color, kind) = (GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D);
        (gl.framebuffer_texture)(GL_FRAMEBUFFER, color, kind, texture, 0);
    }
    Target { texture, framebuffer }
}

fn delete(gl: &Gl, target: Target) {
    unsafe {
        (gl.delete_framebuffers)(1, &target.framebuffer);
        (gl.delete_textures)(1, &target.texture);
    }
}

/// A graphics card with everything that the renderer keeps on it.
pub struct Card {
    renderer: Renderer,
    context: Context,
}

impl Card {
    /// Connects to the graphics card.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no OpenGL ES 3.0.
    pub fn new(display: Display) -> Result<Self, Error> {
        let context = Context::new(display)?;
        Ok(Self { renderer: Renderer::new(context.gl)?, context })
    }

    /// Releases the graphics card from this thread, so that another library can use it.
    pub fn leave(&self) {
        self.context.leave();
    }

    /// Returns whether the graphics card has been reset. Create a new [`Card`] then.
    pub fn is_lost(&self) -> bool {
        self.context.is_lost()
    }

    /// Returns the largest width and height of a picture in pixels.
    pub fn max_size(&self) -> u32 {
        self.renderer.max_size
    }

    /// Creates the picture of a window with `size` in pixels.
    ///
    /// # Safety
    ///
    /// `window` has to be valid as long as the surface exists.
    ///
    /// # Errors
    ///
    /// Returns an error if EGL cannot draw into the window.
    pub unsafe fn surface(&self, window: Window, size: (u32, u32)) -> Result<Surface, Error> {
        unsafe { Surface::new(&self.context, window, size) }
    }

    /// Draws `scene` on `background`. [`Surface::show`] shows it.
    ///
    /// Returns `false` if nothing has changed since the last picture. There is nothing to show
    /// then.
    ///
    /// # Errors
    ///
    /// Returns an error if the graphics card does not accept the surface.
    pub fn draw(
        &mut self,
        scene: &mut Scene,
        surface: &mut Surface,
        background: Color,
    ) -> Result<bool, Error> {
        self.context.enter(Some(surface))?;
        let renderer = &mut self.renderer;
        renderer.prepare(scene);
        let (epoch, is_partial) = (renderer.atlas.epoch(), surface.is_partial(scene.size()));
        let changed = surface.damage.compare(scene, epoch, background, is_partial);
        if changed.is_empty() {
            return Ok(false);
        }
        let size = scene.size();
        let area = surface.start(changed, size);
        let below = surface.size().1 as c_int - size.1 as c_int;
        let part = area.map(|area| (&surface.damage, area));
        renderer.draw(scene, below, background, part);
        Ok(true)
    }

    /// Gives back memory that can be filled again, for example while the window is not visible.
    pub fn rest(&mut self) {
        if self.context.enter(None).is_ok() {
            let Renderer { atlas, masks, .. } = &mut self.renderer;
            atlas.rest(masks);
            self.renderer.forget(u32::MAX);
        }
    }
}
