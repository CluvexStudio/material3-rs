#version 300 es

precision highp float;
precision highp int;

uniform sampler2D masks;
uniform sampler2D ramps;
uniform sampler2D image;

const uint FILL = 0u;
const uint STROKE = 1u;
const uint SHADOW = 2u;
const uint MASK = 3u;
const uint SOLID = 4u;

const uint LINEAR = 1u;
const uint RADIAL = 2u;
const uint IMAGE = 4u;
const uint LAYER = 5u;
const uint TINTED = 6u;

const uint HAS_CLIP = 128u;
const float TAU = 6.283185307;

in vec4 v_local_device;
flat in vec3 v_half_width;
flat in vec4 v_radii;
flat in vec4 v_uv;
flat in vec4 v_paint;
flat in vec4 v_scissor;
flat in vec4 v_clip;
flat in vec4 v_clip_radii;
flat in vec4 v_color;
flat in uint v_flags;

out vec4 result;

float corner_radius(vec2 p, vec4 radii) {
    vec2 sides = p.x > 0.0 ? radii.yz : radii.xw;
    return p.y > 0.0 ? sides.y : sides.x;
}

float rrect_distance(vec2 p, vec2 half_size, vec4 radii) {
    float r = corner_radius(p, radii);
    vec2 q = abs(p) - half_size + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2(0.0))) - r;
}

float rrect_coverage(vec2 p, vec2 half_size, vec4 radii) {
    if (corner_radius(p, radii) == 0.0) {
        vec2 c = clamp(min(half_size + 0.5 - abs(p), half_size * 2.0), 0.0, 1.0);
        return c.x * c.y;
    }
    return clamp(0.5 - rrect_distance(p, half_size, radii), 0.0, 1.0);
}

float shadow_coverage(vec2 p, vec2 half_size, vec4 radii, float blur) {
    float rest = 1.0 - clamp(-rrect_distance(p, half_size, radii) / blur, 0.0, 1.0);
    return max(exp(-4.0 * rest * rest) - 0.018, 0.0);
}

float unstretch(float at, vec2 area, float by) {
    float part = (at - area.x) / area.y;
    float rest = by > 0.0 ? 1.0 - part : part;
    float more = abs(by);
    float place = 1.0 / (1.0 + more) - rest / (1.0 + more * (0.3 + 0.7 * rest));
    return area.x + area.y * (by > 0.0 ? place : 1.0 - place);
}

void main() {
    vec2 p = v_local_device.xy;
    vec2 device = v_local_device.zw;
    vec2 half_size = v_half_width.xy;
    float width = v_half_width.z;

    float coverage = 1.0;
    switch (v_flags & 15u) {
        case FILL:
            coverage = rrect_coverage(p, half_size, v_radii);
            break;
        case STROKE: {
            vec4 inner = max(v_radii - width, vec4(0.0));
            float hole = rrect_coverage(p, max(half_size - width, vec2(0.0)), inner);
            coverage = rrect_coverage(p, half_size, v_radii) - hole;
            break;
        }
        case SHADOW:
            coverage = shadow_coverage(p, half_size, v_radii, width);
            break;
        case MASK:
            coverage = texelFetch(masks, ivec2(v_uv.xy + (p + half_size)), 0).r;
            break;
        default:
            break;
    }

    if (any(lessThan(device, v_scissor.xy)) || any(greaterThan(device, v_scissor.zw))) {
        coverage = 0.0;
    }
    if ((v_flags & HAS_CLIP) != 0u) {
        vec2 clip_half = (v_clip.zw - v_clip.xy) * 0.5;
        coverage *= rrect_coverage(device - v_clip.xy - clip_half, clip_half, v_clip_radii);
    }

    vec4 color = vec4(v_color.rgb * v_color.a, v_color.a);
    uint kind = (v_flags >> 4) & 7u;
    if (kind >= IMAGE) {
        vec2 size = vec2(textureSize(image, 0));
        vec2 uv = mix(v_paint.xy, v_paint.zw, p / half_size * 0.5 + 0.5);
        float level = 0.0;
        if (kind == LAYER) {
            if ((v_flags & 15u) == SOLID && any(notEqual(v_uv.xy, vec2(0.0)))) {
                float x = unstretch(device.x, v_radii.xz, v_uv.x);
                float y = unstretch(device.y, v_radii.yw, v_uv.y);
                uv = clamp(uv + vec2(x, y) - device, vec2(0.5), v_paint.zw - 0.5);
            }
            uv /= size;
        } else {
            vec2 pixels = abs(v_paint.zw - v_paint.xy) * size / (half_size * 2.0);
            level = log2(max(min(pixels.x, pixels.y), 1.0));
        }
        vec4 texel = textureLod(image, uv, level);
        color = kind == TINTED ? color * texel.a : texel * v_color.a;
    } else if (kind != 0u) {
        vec2 v = device - v_paint.xy;
        float t = 0.0;
        if (kind == LINEAR) {
            t = dot(v, v_paint.zw);
        } else if (kind == RADIAL) {
            t = length(v) * v_paint.z;
        } else {
            t = fract((atan(v.y, v.x) - v_paint.z) / TAU);
        }
        float row = (float(v_flags >> 8) + 0.5) / float(textureSize(ramps, 0).y);
        float column = (clamp(t, 0.0, 1.0) * 255.0 + 0.5) / 256.0;
        color = textureLod(ramps, vec2(column, row), 0.0) * v_color.a;
    }
    result = color * coverage;
}
