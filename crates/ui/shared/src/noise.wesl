// Smooth noise with its slope, for grounds, water and clouds.

fn scramble(at: vec3<i32>) -> f32 {
    var v = vec3<u32>(at) * vec3<u32>(0x85ebca6bu, 0xc2b2ae35u, 0x27d4eb2fu);
    var h = v.x ^ (v.y << 7u) ^ (v.y >> 11u) ^ (v.z << 13u) ^ (v.z >> 5u);
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    return f32((h ^ (h >> 15u)) & 0xffffffu) / 16777215.0;
}

/// Noise from 0 to 1 in `x`, and its slope in `yzw`.
fn noise(at: vec3<f32>) -> vec4<f32> {
    let cell = floor(at);
    let f = at - cell;
    let i = vec3<i32>(cell);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    let a = scramble(i);
    let b = scramble(i + vec3(1, 0, 0));
    let c = scramble(i + vec3(0, 1, 0));
    let d = scramble(i + vec3(1, 1, 0));
    let e = scramble(i + vec3(0, 0, 1));
    let g = scramble(i + vec3(1, 0, 1));
    let h = scramble(i + vec3(0, 1, 1));
    let j = scramble(i + vec3(1, 1, 1));
    let k1 = b - a;
    let k2 = c - a;
    let k3 = e - a;
    let k4 = a - b - c + d;
    let k5 = a - c - e + h;
    let k6 = a - b - e + g;
    let k7 = -a + b + c - d + e - g - h + j;
    let value = a + k1 * u.x + k2 * u.y + k3 * u.z + k4 * u.x * u.y + k5 * u.y * u.z
        + k6 * u.z * u.x + k7 * u.x * u.y * u.z;
    let slope = du * vec3(
        k1 + k4 * u.y + k6 * u.z + k7 * u.y * u.z,
        k2 + k5 * u.z + k4 * u.x + k7 * u.z * u.x,
        k3 + k6 * u.x + k5 * u.y + k7 * u.x * u.y,
    );
    return vec4(value, slope);
}

/// Layers of noise, each about twice as fine and half as strong as the one before.
fn layered(at: vec3<f32>, layers: i32) -> vec4<f32> {
    var sum = vec4(0.0);
    var strength = 0.5;
    var size = 1.0;
    for (var layer = 0; layer < layers; layer++) {
        let one = noise(at * size + f32(layer) * 17.3);
        sum += vec4(one.x * strength, one.yzw * strength * size);
        strength *= 0.5;
        size *= 2.03;
    }
    return sum;
}
