struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) tile: vec2f,
}

@group(0) @binding(0) var atlas: texture_2d<f32>;

@vertex
fn quad(@builtin(vertex_index) i: u32, @location(0) rect: vec4f, @location(1) origin: vec2f) -> Vertex {
    let uv = vec2f(f32(i % 2u), f32(i / 2u));
    return Vertex(vec4f(rect.xy + rect.zw * uv, 0., 1.), uv, origin);
}

@fragment
fn shade(input: Vertex) -> @location(0) vec4f {
    let here = clamp(floor(input.uv * 64.), vec2f(0.), vec2f(63.));
    let color = textureLoad(atlas, vec2i(max(input.tile, vec2f(0.)) + here), 0);
    if input.tile.x < 0. || (color.a > 0. && color.a < 0.5) {
        let stripe = step(0.65, fract((input.position.x - input.position.y) / 14.));
        return vec4f(mix(vec3f(0.32,0.13,0.13), vec3f(1.,0.70,0.60), stripe), 1.);
    }
    return color;
}
