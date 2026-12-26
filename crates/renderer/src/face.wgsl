struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
}

@vertex
fn quad(
    @builtin(vertex_index) i: u32,
    @location(0) origin: vec2f,
    @location(1) u: vec2f,
    @location(2) v: vec2f,
    @location(3) color: vec4f,
) -> Vertex {
    let uv = vec2f(f32(i % 2u), f32(i / 2u));
    return Vertex(vec4f(origin + u * uv.x + v * uv.y, 0., 1.), uv, color);
}

@fragment
fn shade(input: Vertex) -> @location(0) vec4f {
    let edge = min(input.uv, vec2f(1.) - input.uv) / fwidth(input.uv);
    let border = min(edge.x, edge.y);
    let outline = smoothstep(0., 2., border);
    let base = input.color.rgb * mix(0.55, 1., outline);
    let highlight = mix(vec3f(1.), vec3f(1., 0.32, 0.22), smoothstep(3., 5., border));
    return vec4f(mix(base, highlight, input.color.a), 1.);
}
