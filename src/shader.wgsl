@group(0) @binding(0) var t_diffuse: texture_2d<f32>;
@group(0) @binding(1) var s_diffuse: sampler;

struct VertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>
};

@vertex
fn vert_main(in: VertexIn) -> VertexOut {
     var out: VertexOut;
     out.pos = vec4<f32>(in.pos,1.);
     out.uv = in.uv;
     return out;
}

@fragment
fn frag_main(out: VertexOut) -> @location(0) vec4<f32> {
    return textureSample(t_diffuse, s_diffuse, out.uv);
}
