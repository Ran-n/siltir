// The ground close up: grain, bumps, moss on rocks and bare earth on steep banks.
// `uv.x` is how much grass covers the ground and `uv.y` how rocky it is.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
};
import siltir_ui_shared::noise::{layered, noise};

const EARTH: vec3<f32> = vec3(0.260, 0.118, 0.052);
const MOSS: vec3<f32> = vec3(0.150, 0.330, 0.062);

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let at = in.world_position.xyz;
    let far = distance(at, view.world_position);
    let close = 1.0 - smoothstep(10.0, 60.0, far);
    let up = normalize(in.world_normal).y;

    let broad = layered(at * 0.10, 2);
    let middle = noise(at * 0.8);
    let small = noise(at * 3.2);

    let steep = 1.0 - smoothstep(0.66, 0.72, up + (middle.x - 0.5) * 0.22);
    let grass = in.uv.x * (1.0 - steep);
    var rock = in.uv.y;

    var colour = pbr_input.material.base_color.rgb;
    colour = mix(colour, EARTH, in.uv.x * steep);
    // Moss lies on stone like a cushion, with a clear edge.
    let moss = rock * smoothstep(0.80, 0.84, up + (middle.x - 0.5) * 0.25);
    colour = mix(colour, MOSS, moss);
    rock *= 1.0 - moss;

    // Broad strokes, as if painted: a few clear tones and no fine dirt.
    let band = smoothstep(0.42, 0.58, noise(vec3(at.x * 0.06, at.y * 0.9 + broad.x * 3.0, at.z * 0.06)).x);
    colour *= mix(1.0, 0.80 + 0.30 * band, rock);
    colour *= 0.84 + 0.18 * smoothstep(0.35, 0.65, middle.x) + 0.10 * smoothstep(0.4, 0.6, small.x);
    colour = mix(colour, colour * vec3(1.22, 1.08, 0.70), grass * smoothstep(0.38, 0.52, broad.x));
    // Dabs of light and dark earth.
    let dab = smoothstep(0.66, 0.72, noise(at * vec3(5.5, 5.5, 5.5)).x) * close;
    colour *= 1.0 + dab * 0.22 * (1.0 - grass);

    pbr_input.material.base_color = vec4(colour, 1.0);
    pbr_input.material.perceptual_roughness = 0.88;

    let bump = middle.yzw * 0.8 * mix(0.05, 0.16, rock) + small.yzw * 3.2 * mix(0.012, 0.035, rock) * close;
    let N = pbr_input.N;
    pbr_input.N = normalize(N - (bump - N * dot(bump, N)));

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
