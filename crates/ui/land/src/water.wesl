// Rivers and lakes. `uv.x` is the depth of the water in metres.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{globals, view},
};
import siltir_ui_shared::noise::{layered, noise};

/// `x` is 0 for the realistic look and 1 for the cartoon one.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: vec4<f32>;


@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let at = in.world_position.xz;
    let time = globals.time;
    let far = distance(in.world_position.xyz, view.world_position);

    let swell = layered(vec3(at.x * 0.55 + time * 0.22, time * 0.12, at.y * 0.55), 3);
    let ripple = noise(vec3(at.x * 3.1 - time * 0.5, time * 0.45, at.y * 3.1 + time * 0.3));
    let calm = 1.0 - smoothstep(20.0, 260.0, far) * 0.8;
    let slope = (swell.yw * 0.075 + ripple.yw * 0.035) * calm;
    var normal = normalize(vec3(-slope.x, 1.0, -slope.y));
    if !is_front {
        normal = -normal;
    }
    pbr_input.N = normal;

    let depth = max(in.uv.x, 0.0);
    let deep = 1.0 - exp(-depth * 1.15);
    let edge = 0.16 + 0.1 * sin(time * 0.8 + swell.x * 9.0);
    let foam = (1.0 - smoothstep(0.0, edge, depth)) * smoothstep(0.42, 0.62, ripple.x) * calm;
    let shallow_blue = mix(vec3(0.045, 0.290, 0.300), vec3(0.060, 0.520, 0.500), look.x);
    let deep_blue = mix(vec3(0.006, 0.100, 0.165), vec3(0.008, 0.200, 0.330), look.x);
    let colour = mix(mix(shallow_blue, deep_blue, deep), vec3(0.75), foam * 0.7);
    let opaque = max(mix(0.30, 0.98, deep), foam * 0.7) * smoothstep(-0.02, 0.05, in.uv.x);
    pbr_input.material.base_color = vec4(colour, opaque);
    pbr_input.material.perceptual_roughness = 0.09;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
