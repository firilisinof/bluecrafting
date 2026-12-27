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
    if input.tile.x < 0. {
        let stripe = step(0.65, fract((input.position.x - input.position.y) / 14.));
        return vec4f(mix(vec3f(0.95,0.82,0.76), vec3f(0.78,0.48,0.39), stripe), 1.);
    }
    let here = clamp(floor(input.uv * 64.), vec2f(0.), vec2f(63.));
    let color = textureLoad(atlas, vec2i(input.tile + here), 0);
    if color.a == 0. {
        let line = step(0.82, fract((input.position.x + input.position.y) / 14.));
        return vec4f(mix(vec3f(0.89,0.90,0.91), vec3f(0.83,0.84,0.85), line), 1.);
    }
    return color;
}
