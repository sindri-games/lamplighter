// A pixel-stepped trail follows the tip of the lantern around Wick.
fn sprite_shader(input: SpriteShaderInput) -> vec4<f32> {
    let p = floor(input.local_uv * 96.0) / 96.0 - 0.5;
    let t = input.params.x;
    let a = atan2(p.y, p.x + 0.0001);
    let tail = fract(t * 1.28 - a / 6.2831853);
    let width = 1.0 - smoothstep(0.0, 0.55, tail);
    let d = abs(length(p) - (0.33 + 0.08 * sin(t * 3.14159) - 0.12 * tail));
    let edge = 1.0 - smoothstep(0.0, 0.028 * width + 0.001, d);
    let glow = 1.0 - smoothstep(0.0, 0.085, d);
    let fade = smoothstep(0.0, 0.09, t) * (1.0 - smoothstep(0.60, 1.0, t));
    return vec4<f32>(vec3<f32>(1.7, 0.43 + edge * 0.68, 0.04 + edge * 0.49),
                     fade * width * min(1.0, edge + 0.5 * glow));
}
