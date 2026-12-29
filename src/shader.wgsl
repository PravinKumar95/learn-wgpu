struct VertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) col: vec3<f32>,
};

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>
};

@vertex
fn vert_main(in: VertexIn) -> VertexOut {
     var out: VertexOut;
     out.pos = vec4<f32>(in.pos,1.);
     out.color = vec4<f32>(in.col,1.);
     return out;
}

@fragment
fn frag_main(out: VertexOut) -> @location(0) vec4<f32> {
    return out.color;
}
