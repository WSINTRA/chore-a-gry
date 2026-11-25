// The colour grade (`grade.rs`): each pixel of the tone-mapped picture looked up in a 32^3 table.
// The picture here is linear light in 0..1 (tone mapping has been, the encoding to the screen's
// sRGB is still to come); the table is indexed by sRGB-encoded colour, as a LUT graded in a photo
// editor is, and is an sRGB texture, so what is read from it is linear again.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Grade {
    strength: f32,
    _pad: vec3<f32>,
};

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> grade: Grade;
@group(0) @binding(3) var lut: texture_3d<f32>;
@group(0) @binding(4) var lut_sampler: sampler;

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureSample(screen, screen_sampler, in.uv);
    let s = to_srgb(clamp(c.rgb, vec3<f32>(0.0), vec3<f32>(1.0)));
    // the centres of the first and last entries are at 0 and 1
    let n = 32.0;
    let graded = textureSampleLevel(lut, lut_sampler, s * ((n - 1.0) / n) + 0.5 / n, 0.0).rgb;
    return vec4<f32>(mix(c.rgb, graded, grade.strength), c.a);
}
