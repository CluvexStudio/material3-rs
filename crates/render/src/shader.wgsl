struct Globals {
    origin: vec2f,
    size: vec2f,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var masks: texture_2d<f32>;
@group(0) @binding(2) var ramps: texture_2d<f32>;
@group(0) @binding(3) var smooth_sampler: sampler;
@group(1) @binding(0) var image: texture_2d<f32>;

const FILL = 0u;
const STROKE = 1u;
const SHADOW = 2u;
const MASK = 3u;
const SOLID = 4u;

const LINEAR = 1u;
const RADIAL = 2u;
const SWEEP = 3u;
const IMAGE = 4u;
const LAYER = 5u;
const TINTED = 6u;

const HAS_CLIP = 128u;
const TAU = 6.283185307;

struct Instance {
    @location(0) center_half: vec4f,
    @location(1) basis: vec4f,
    @location(2) radii: vec4f,
    @location(3) uv: vec4f,
    @location(4) paint: vec4f,
    @location(5) scissor: vec4f,
    @location(6) clip: vec4f,
    @location(7) clip_radii: vec4f,
    @location(8) color_flags: vec2u,
    @location(9) width: f32,
}

struct Varying {
    @builtin(position) position: vec4f,
    @location(0) local_device: vec4f,
    @location(1) @interpolate(flat) half_width: vec3f,
    @location(2) @interpolate(flat) radii: vec4f,
    @location(3) @interpolate(flat) uv: vec4f,
    @location(4) @interpolate(flat) paint: vec4f,
    @location(5) @interpolate(flat) scissor: vec4f,
    @location(6) @interpolate(flat) clip: vec4f,
    @location(7) @interpolate(flat) clip_radii: vec4f,
    @location(8) @interpolate(flat) color: vec4f,
    @location(9) @interpolate(flat) flags: u32,
}

@vertex
fn vertex(@builtin(vertex_index) index: u32, in: Instance) -> Varying {
    let coverage = in.color_flags.y & 15u;
    let half = in.center_half.zw;
    let pad = select(0.0, 1.0, coverage <= STROKE);
    let corner = vec2f(f32(index & 1u), f32(index >> 1u)) * 2.0 - 1.0;
    let local = corner * (half + pad);
    let device = in.center_half.xy + in.basis.xy * local.x + in.basis.zw * local.y;
    let ndc = (device - globals.origin) / globals.size * 2.0 - 1.0;

    var out: Varying;
    out.position = vec4f(ndc.x, -ndc.y, 0.0, 1.0);
    out.local_device = vec4f(local, device);
    out.half_width = vec3f(half, in.width);
    out.radii = in.radii;
    out.uv = in.uv;
    out.paint = in.paint;
    out.scissor = in.scissor;
    out.clip = in.clip;
    out.clip_radii = in.clip_radii;
    out.color = unpack4x8unorm(in.color_flags.x);
    out.flags = in.color_flags.y;
    return out;
}

fn corner_radius(p: vec2f, radii: vec4f) -> f32 {
    let sides = select(radii.xw, radii.yz, p.x > 0.0);
    return select(sides.x, sides.y, p.y > 0.0);
}

fn rrect_distance(p: vec2f, half: vec2f, radii: vec4f) -> f32 {
    let r = corner_radius(p, radii);
    let q = abs(p) - half + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2f(0.0))) - r;
}

fn rrect_coverage(p: vec2f, half: vec2f, radii: vec4f) -> f32 {
    if corner_radius(p, radii) == 0.0 {
        let c = clamp(min(half + 0.5 - abs(p), half * 2.0), vec2f(0.0), vec2f(1.0));
        return c.x * c.y;
    }
    return clamp(0.5 - rrect_distance(p, half, radii), 0.0, 1.0);
}

fn shadow_coverage(p: vec2f, half: vec2f, radii: vec4f, blur: f32) -> f32 {
    let rest = 1.0 - clamp(-rrect_distance(p, half, radii) / blur, 0.0, 1.0);
    return max(exp(-4.0 * rest * rest) - 0.018, 0.0);
}

fn unstretch(at: f32, area: vec2f, by: f32) -> f32 {
    let part = (at - area.x) / area.y;
    let rest = select(part, 1.0 - part, by > 0.0);
    let more = abs(by);
    let place = 1.0 / (1.0 + more) - rest / (1.0 + more * (0.3 + 0.7 * rest));
    return area.x + area.y * select(1.0 - place, place, by > 0.0);
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4f {
    let p = in.local_device.xy;
    let device = in.local_device.zw;
    let half = in.half_width.xy;
    let width = in.half_width.z;

    var coverage = 1.0;
    switch in.flags & 15u {
        case FILL: {
            coverage = rrect_coverage(p, half, in.radii);
        }
        case STROKE: {
            let inner = max(in.radii - width, vec4f(0.0));
            let hole = rrect_coverage(p, max(half - width, vec2f(0.0)), inner);
            coverage = rrect_coverage(p, half, in.radii) - hole;
        }
        case SHADOW: {
            coverage = shadow_coverage(p, half, in.radii, width);
        }
        case MASK: {
            let texel = in.uv.xy + (p + half);
            coverage = textureLoad(masks, vec2i(texel), 0).r;
        }
        default: {}
    }

    if any(device < in.scissor.xy) || any(device > in.scissor.zw) {
        coverage = 0.0;
    }
    if (in.flags & HAS_CLIP) != 0u {
        let clip_half = (in.clip.zw - in.clip.xy) * 0.5;
        coverage *= rrect_coverage(device - in.clip.xy - clip_half, clip_half, in.clip_radii);
    }

    var color = vec4f(in.color.rgb * in.color.a, in.color.a);
    let kind = (in.flags >> 4u) & 7u;
    if kind >= IMAGE {
        let size = vec2f(textureDimensions(image));
        var uv = mix(in.paint.xy, in.paint.zw, p / half * 0.5 + 0.5);
        var level = 0.0;
        if kind == LAYER {
            if (in.flags & 15u) == SOLID && any(in.uv.xy != vec2f(0.0)) {
                let x = unstretch(device.x, in.radii.xz, in.uv.x);
                let y = unstretch(device.y, in.radii.yw, in.uv.y);
                uv = clamp(uv + vec2f(x, y) - device, vec2f(0.5), in.paint.zw - 0.5);
            }
            uv /= size;
        } else {
            let step = abs(in.paint.zw - in.paint.xy) * size / (half * 2.0);
            level = log2(max(min(step.x, step.y), 1.0));
        }
        let texel = textureSampleLevel(image, smooth_sampler, uv, level);
        color = select(texel * in.color.a, color * texel.a, kind == TINTED);
    } else if kind != 0u {
        let v = device - in.paint.xy;
        var t = 0.0;
        if kind == LINEAR {
            t = dot(v, in.paint.zw);
        } else if kind == RADIAL {
            t = length(v) * in.paint.z;
        } else {
            t = fract((atan2(v.y, v.x) - in.paint.z) / TAU);
        }
        let row = (f32(in.flags >> 8u) + 0.5) / f32(textureDimensions(ramps).y);
        let column = (clamp(t, 0.0, 1.0) * 255.0 + 0.5) / 256.0;
        color = textureSampleLevel(ramps, smooth_sampler, vec2f(column, row), 0.0) * in.color.a;
    }
    return color * coverage;
}
