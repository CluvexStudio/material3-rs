#version 300 es

precision highp float;

uniform vec4 view;

layout(location = 0) in vec4 center_half;
layout(location = 1) in vec4 basis;
layout(location = 2) in vec4 radii;
layout(location = 3) in vec4 uv;
layout(location = 4) in vec4 paint;
layout(location = 5) in vec4 scissor;
layout(location = 6) in vec4 clip;
layout(location = 7) in vec4 clip_radii;
layout(location = 8) in vec4 color;
layout(location = 9) in uint flags;
layout(location = 10) in float width;

out vec4 v_local_device;
flat out vec3 v_half_width;
flat out vec4 v_radii;
flat out vec4 v_uv;
flat out vec4 v_paint;
flat out vec4 v_scissor;
flat out vec4 v_clip;
flat out vec4 v_clip_radii;
flat out vec4 v_color;
flat out uint v_flags;

void main() {
    float pad = (flags & 15u) <= 1u ? 1.0 : 0.0;
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    vec2 local = corner * (center_half.zw + pad);
    vec2 device = center_half.xy + basis.xy * local.x + basis.zw * local.y;
    gl_Position = vec4((device - view.xy) * view.zw + vec2(-1.0, -sign(view.w)), 0.0, 1.0);

    v_local_device = vec4(local, device);
    v_half_width = vec3(center_half.zw, width);
    v_radii = radii;
    v_uv = uv;
    v_paint = paint;
    v_scissor = scissor;
    v_clip = clip;
    v_clip_radii = clip_radii;
    v_color = color;
    v_flags = flags;
}
