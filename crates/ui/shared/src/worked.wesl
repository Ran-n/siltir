// Things made by hand or grown: cloth, straw, leather, skin, hair, wood, metal and bark.
// `uv` and `uv_b.x` are the place on the thing itself in metres; `uv_b.y` says what it is made of.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
};
import siltir_ui_shared::noise::{layered, noise};

/// `x` is 0 for the realistic look and 1 for the cartoon one.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: vec4<f32>;

struct Finish {
    light: f32,
    bump: vec3<f32>,
    rough: f32,
    metal: f32,
}

/// A turn that lines up with none of the axes.
const SLANT = mat3x3<f32>(vec3(0.0, -0.8, -0.6), vec3(0.8, 0.36, -0.48), vec3(0.6, -0.48, 0.64));

fn finish_of(stuff: i32, at: vec3<f32>, close: f32) -> Finish {
    var out = Finish(1.0, vec3(0.0), 0.8, 0.0);
    switch stuff {
        case 1: { // Cloth: worn patches, small creases and the weave.
            let worn = layered(at * 14.0, 3);
            let crease = noise(at * vec3(42.0, 75.0, 42.0));
            let thread = sin(at.y * 2100.0) * sin((at.x + at.z) * 2100.0) * close;
            out.light = 0.72 + 0.62 * worn.x + 0.10 * (crease.x - 0.5) + 0.12 * thread;
            out.bump = worn.yzw * 0.10 + crease.yzw * vec3(0.05, 0.09, 0.05);
            out.rough = 0.93;
        }
        case 2: { // Straw, plaited in rings.
            let away = length(at.xz);
            let around = atan2(at.z, at.x);
            let ring = away * 78.0 + at.y * 60.0;
            let plait = sin(ring * 6.283) ;
            let strand = sin(around * 150.0 + floor(ring) * 2.6);
            let old = noise(at * 18.0);
            out.light = 0.82 + 0.16 * plait + 0.12 * strand + 0.3 * (old.x - 0.5);
            out.bump = vec3(at.x, 0.0, at.z) / max(away, 0.01) * cos(ring * 6.283) * 0.35;
            out.rough = 0.72;
        }
        case 3: { // Leather: grain, scuffs and creases.
            let scuff = layered(at * 22.0, 3);
            let grain = noise(at * 320.0);
            out.light = 0.62 + 0.75 * scuff.x + 0.14 * (grain.x - 0.5) * close;
            out.bump = scuff.yzw * 0.10 + grain.yzw * 0.10 * close;
            out.rough = 0.48 + 0.28 * scuff.x;
        }
        case 4: { // Skin.
            let tone = noise(at * 34.0);
            let pore = noise(at * 700.0);
            out.light = 0.94 + 0.12 * tone.x;
            out.bump = pore.yzw * 0.03 * close;
            out.rough = 0.52;
        }
        case 5: { // Hair, in locks that hang down.
            let lock = noise(at * vec3(85.0, 11.0, 85.0));
            let strand = noise(at * vec3(420.0, 22.0, 420.0));
            out.light = 0.45 + 0.75 * lock.x + 0.45 * strand.x * close;
            out.bump = lock.yzw * vec3(0.42, 0.05, 0.42) + strand.yzw * vec3(0.2, 0.0, 0.2) * close;
            out.rough = 0.5;
        }
        case 6: { // Wood, with the grain running along it.
            let grain = noise(at * vec3(190.0, 7.0, 190.0));
            let ring = noise(at * vec3(48.0, 2.5, 48.0));
            out.light = 0.62 + 0.42 * grain.x + 0.34 * ring.x;
            out.bump = grain.yzw * vec3(0.12, 0.02, 0.12);
            out.rough = 0.62;
        }
        case 7: { // Metal, scratched and a little rusty.
            let rust = layered(at * 26.0, 3);
            let scratch = noise(at * vec3(520.0, 24.0, 520.0));
            out.light = 0.62 + 0.55 * rust.x + 0.12 * scratch.x * close;
            out.bump = scratch.yzw * vec3(0.05, 0.0, 0.05) * close;
            out.rough = 0.30 + 0.38 * rust.x;
            out.metal = 0.75;
        }
        case 8: { // Bark: deep cracks along the trunk.
            let bent = at + (noise(at * 2.2).x - 0.5) * vec3(0.3, 0.0, 0.3);
            let ridge = noise(bent * vec3(13.0, 2.6, 13.0));
            let plate = noise(bent * vec3(34.0, 9.0, 34.0));
            let deep = smoothstep(0.22, 0.58, ridge.x);
            out.light = (0.30 + 0.72 * deep) * (0.72 + 0.56 * plate.x);
            out.bump = ridge.yzw * vec3(0.30, 0.10, 0.30) + plate.yzw * vec3(0.16, 0.08, 0.16);
            out.rough = 0.95;
        }
        case 9: { // Leaves in soft clumps.
            // Turned and bent, so that the squares the noise is made of do not show.
            let bent = SLANT * at + (noise(at * 1.9 + 7.0).x - 0.5) * vec3(0.5, -0.4, 0.45);
            let clump = noise(bent * 2.6);
            let tuft = noise((SLANT * bent + clump.x * 0.12) * 7.5);
            out.light = 0.78 + 0.26 * smoothstep(0.35, 0.65, clump.x) + 0.22 * smoothstep(0.4, 0.62, tuft.x);
            out.bump = clump.yzw * SLANT * 0.16 + tuft.yzw * SLANT * SLANT * 0.13;
            out.rough = 0.85;
        }
        case 10: { // Wool, in curls.
            let curl = noise(at * 34.0);
            out.light = 0.88 + 0.22 * smoothstep(0.3, 0.6, curl.x);
            out.bump = curl.yzw * 0.13;
            out.rough = 0.98;
        }
        case 11: { // Stone: pale and dark patches, pits and a few veins.
            let patch_of = layered(SLANT * at * 5.0, 3);
            let pit = noise(SLANT * at * 60.0);
            let vein = abs(noise(SLANT * at * 3.1).x - 0.5);
            out.light = 0.66 + 0.6 * patch_of.x - 0.22 * smoothstep(0.3, 0.12, pit.x) - 0.14 * smoothstep(0.03, 0.0, vein);
            out.bump = patch_of.yzw * SLANT * 0.10 + pit.yzw * SLANT * 0.07;
            out.rough = 0.88;
        }
        default: {}
    }
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let far = distance(in.world_position.xyz, view.world_position);
    let close = 1.0 - smoothstep(0.6, 3.5, far);
    let finish = finish_of(i32(round(in.uv_b.y)), vec3(in.uv, in.uv_b.x), close);

    let colour = pbr_input.material.base_color.rgb * mix(finish.light, mix(1.0, finish.light, 0.6), look.x);
    pbr_input.material.base_color = vec4(colour, 1.0);
    pbr_input.material.perceptual_roughness = clamp(finish.rough, 0.08, 1.0);
    pbr_input.material.metallic = finish.metal;
    let N = pbr_input.N;
    let calm = 1.0 - smoothstep(12.0, 60.0, far) * 0.8;
    pbr_input.N = normalize(N - (finish.bump - N * dot(finish.bump, N)) * calm * mix(1.0, 0.6, look.x));

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
