// The ground close up, in both looks. The realistic one has grain, cracks and pebbles; the cartoon
// one a few clear tones, as if painted.
// `uv.x` is how much grass covers the ground and `uv.y` how rocky it is.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
};
import siltir_ui_shared::noise::{layered, noise};

/// `x` is 0 for the realistic look and 1 for the cartoon one.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: vec4<f32>;

/// One point of the ground.
struct Place {
    at: vec3<f32>,
    /// How far it is from the eye.
    far: f32,
    /// How much it faces the sky.
    up: f32,
    turf: f32,
    rock: f32,
    colour: vec3<f32>,
}

struct Finish {
    colour: vec3<f32>,
    bump: vec3<f32>,
    rough: f32,
}

fn realistic(place: Place) -> Finish {
    let at = place.at;
    let close = 1.0 - smoothstep(12.0, 70.0, place.far);
    let near = 1.0 - smoothstep(2.5, 16.0, place.far);
    let broad = layered(at * 0.11, 3);
    let middle = layered(at * 0.9, 3);
    // Noise is what costs most here, so it is only worked out where it shows.
    var fine = vec4(0.0);
    var grit = vec4(0.0);
    var speck = vec4(0.0);
    if close > 0.0 {
        fine = noise(at * 7.0) * close;
    }
    if near > 0.0 {
        grit = layered(at * 26.0, 2) * near;
    }
    if place.far < 6.0 {
        speck = noise(at * 95.0) * (1.0 - smoothstep(1.0, 6.0, place.far));
    }

    let steep = 1.0 - smoothstep(0.62, 0.8, place.up + (middle.x - 0.44) * 0.35);
    let grass = place.turf * (1.0 - steep);
    var colour = mix(place.colour, vec3(0.150, 0.078, 0.036), place.turf * steep);
    let moss = place.rock * smoothstep(0.72, 0.9, place.up + (middle.x - 0.44) * 0.5);
    colour = mix(colour, vec3(0.115, 0.180, 0.040), moss * 0.75);
    let rock = place.rock * (1.0 - moss);

    if rock > 0.0 {
        // Layers of rock run along the land, slightly bent.
        let bands = noise(vec3(at.x * 0.05, at.y * 1.6 + broad.x * 3.0, at.z * 0.05)).x;
        colour *= mix(1.0, 0.68 + 0.6 * bands, rock * 0.55);
    }
    colour *= 0.62 + 0.55 * broad.x + 0.38 * middle.x + 0.12 * (fine.x - 0.5);
    // Grains, and here and there a pebble that catches the light.
    colour *= 1.0 + (grit.x - 0.375 * near) * 1.1 + (speck.x - 0.5) * 0.28 * near;
    let pebble = smoothstep(0.60, 0.66, grit.x) * (1.0 - rock) * (1.0 - grass * 0.7);
    colour = mix(colour, vec3(0.30, 0.27, 0.23) * (0.7 + broad.x * 0.6), pebble * 0.8);
    var chips = vec4(0.0);
    if rock > 0.0 {
        // Cracks in the stone: thin dark lines where two kinds of noise change sides.
        let bent = at + middle.yzw * 0.05;
        let crack = abs(noise(bent * 1.35).x - 0.5) + abs(noise(bent * 0.6 + 9.0).x - 0.5) * 0.35;
        colour *= 1.0 - rock * (1.0 - smoothstep(0.012, 0.05, crack)) * 0.62;
        chips = layered(at * 3.4, 4);
        colour *= mix(1.0, 0.55 + 0.95 * chips.x, rock);
    }
    // Close by, the soil shows dark between the blades.
    colour *= mix(1.0, 0.42 + 0.75 * fine.x, grass * close * 0.8);
    // Dry and fresh patches in the grass.
    colour = mix(colour, colour * vec3(1.32, 1.08, 0.72), grass * smoothstep(0.46, 0.68, broad.x));

    let bump = middle.yzw * 0.9 * mix(0.16, 0.42, rock) + fine.yzw * 7.0 * mix(0.012, 0.02, rock)
        + chips.yzw * 3.4 * 0.10 * rock + grit.yzw * 26.0 * mix(0.010, 0.006, grass)
        + speck.yzw * 0.10 * near;
    let calm = 1.0 - smoothstep(60.0, 400.0, place.far) * 0.7;
    return Finish(colour, bump * calm, mix(0.95, 0.82, rock));
}

fn cartoon(place: Place) -> Finish {
    let at = place.at;
    let close = 1.0 - smoothstep(10.0, 60.0, place.far);
    let broad = layered(at * 0.10, 2);
    let middle = noise(at * 0.8);
    let small = noise(at * 3.2);

    let steep = 1.0 - smoothstep(0.66, 0.72, place.up + (middle.x - 0.5) * 0.22);
    let grass = place.turf * (1.0 - steep);
    var colour = mix(place.colour, vec3(0.260, 0.118, 0.052), place.turf * steep);
    // Moss lies on stone like a cushion, with a clear edge.
    let moss = place.rock * smoothstep(0.80, 0.84, place.up + (middle.x - 0.5) * 0.25);
    colour = mix(colour, vec3(0.150, 0.330, 0.062), moss);
    let rock = place.rock * (1.0 - moss);

    // Broad strokes: a few clear tones and no fine dirt.
    if rock > 0.0 {
        let layer = noise(vec3(at.x * 0.06, at.y * 0.9 + broad.x * 3.0, at.z * 0.06)).x;
        colour *= mix(1.0, 0.80 + 0.30 * smoothstep(0.42, 0.58, layer), rock);
    }
    colour *= 0.84 + 0.18 * smoothstep(0.35, 0.65, middle.x) + 0.10 * smoothstep(0.4, 0.6, small.x);
    colour = mix(colour, colour * vec3(1.22, 1.08, 0.70), grass * smoothstep(0.38, 0.52, broad.x));
    // Dabs of light earth.
    if close * (1.0 - grass) > 0.0 {
        let dab = smoothstep(0.66, 0.72, noise(at * 5.5).x) * close;
        colour *= 1.0 + dab * 0.22 * (1.0 - grass);
    }

    let bump = middle.yzw * 0.8 * mix(0.05, 0.16, rock)
        + small.yzw * 3.2 * mix(0.012, 0.035, rock) * close;
    return Finish(colour, bump, 0.88);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let at = in.world_position.xyz;
    let up = normalize(in.world_normal).y;
    let colour = pbr_input.material.base_color.rgb;
    let place = Place(at, distance(at, view.world_position), up, in.uv.x, in.uv.y, colour);
    var finish: Finish;
    if look.x < 0.5 {
        finish = realistic(place);
    } else {
        finish = cartoon(place);
    }
    pbr_input.material.base_color = vec4(finish.colour, 1.0);
    pbr_input.material.perceptual_roughness = finish.rough;
    let N = pbr_input.N;
    pbr_input.N = normalize(N - (finish.bump - N * dot(finish.bump, N)));

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
