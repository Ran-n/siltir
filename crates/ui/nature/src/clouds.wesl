// Clouds on a wide flat sheet high over the player, and stars behind them at night.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
};
import siltir_ui_shared::noise::{layered, noise, scramble};

struct Weather {
    /// The colour of a lit cloud, and in `w` how dark the night is.
    light: vec4<f32>,
    shade: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> weather: Weather;

fn stars(way: vec3<f32>) -> f32 {
    let at = way * 170.0;
    let cell = floor(at);
    let luck = scramble(vec3<i32>(cell));
    let near = 1.0 - smoothstep(0.05, 0.32, distance(at, cell + 0.5));
    return step(0.988, luck) * near * (luck - 0.98) * 50.0;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let way = normalize(in.world_position.xyz - view.world_position);
    let drift = vec2(globals.time * 3.0, globals.time * 1.2);
    let at = vec3(in.world_position.xz + drift, 0.0).xzy / 900.0;
    let broad = layered(at, 5);
    let cover = broad.x * 1.03;
    let thick = smoothstep(0.50, 0.72, cover);
    let sunny = smoothstep(0.78, 0.50, layered(at + vec3(0.05, 0.0, 0.03), 3).x * 1.12);
    let fade = smoothstep(0.045, 0.22, way.y);
    let cloud = mix(weather.shade.rgb, weather.light.rgb, clamp(sunny * 0.75 + (1.0 - thick) * 0.35, 0.0, 1.0));
    let alpha = thick * 0.86 * fade;
    let star = stars(way) * weather.light.w * smoothstep(0.02, 0.2, way.y) * (1.0 - alpha);
    // Premultiplied, so stars add light where there is no cloud.
    return vec4(cloud * alpha * view.exposure + vec3(star) * vec3(0.8, 0.88, 1.0), alpha);
}
