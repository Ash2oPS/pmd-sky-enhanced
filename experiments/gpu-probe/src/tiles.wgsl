// Diagnostic tile grid. No textures, guest resources or animation.
struct Vertex {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat) color: vec3f,
}

@vertex
fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> Vertex {
    let offsets = array<vec2f, 6>(vec2f(0,0), vec2f(0,1), vec2f(1,0),
                                  vec2f(1,0), vec2f(0,1), vec2f(1,1));
    let cell = vec2f(f32(i % 64u), f32((i / 64u) % 32u));
    let clip = ((cell + offsets[v]) / vec2f(64,32)) * 2.0 - 1.0;
    let odd = ((i / 64u) + i) % 2u;
    // Use exact 8-bit targets, away from half-step quantization boundaries.
    let rgb = select(vec3f(32,64,128), vec3f(64,128,32), odd == 1u);
    return Vertex(vec4f(clip, 0.0, 1.0), rgb / 255.0);
}

@fragment
fn fs(input: Vertex) -> @location(0) vec4f {
    return vec4f(input.color, 1.0);
}
