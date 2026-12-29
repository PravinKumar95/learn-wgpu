
const positions = array(vec4<f32>(-0.5,-0.5,0.,1.), vec4<f32>(0.5,-0.5,0.,1.), vec4<f32>(0.,0.5,0.,1.));
const colors = array(vec4<f32>(1.,0.,0.,1.), vec4<f32>(0.,1.,0.,1.), vec4<f32>(0.,0.,1.,1.));

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>
};

@vertex
fn vert_main(@builtin(vertex_index) in_vert_idx: u32) -> VertexOut {
     var out: VertexOut;
     out.pos = positions[in_vert_idx];
     out.color = colors[in_vert_idx];
     return out;
}

@fragment
fn frag_main(out: VertexOut) -> @location(0) vec4<f32> {
    return out.color;
}
