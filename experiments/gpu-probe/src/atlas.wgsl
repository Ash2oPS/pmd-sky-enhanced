// One instance per square, grid origin at top left. No derivatives or filtering.
struct Vertex {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat) tile: u32,
}

@group(0) @binding(0) var atlas: texture_2d<f32>;

@vertex
fn vs(@builtin(vertex_index) v: u32, @location(0) cell: vec4u) -> Vertex {
    let offsets = array<vec2f, 6>(vec2f(0,0), vec2f(0,1), vec2f(1,0),
                                  vec2f(1,0), vec2f(0,1), vec2f(1,1));
    let uv = (vec2f(cell.xy) + offsets[v]) / vec2f(f32(cell.w), 27.0);
    let clip = uv * vec2f(2,-2) + vec2f(-1,1);
    return Vertex(vec4f(clip, 0.0, 1.0), cell.z);
}

@fragment
fn fs(input: Vertex) -> @location(0) vec4f {
    let local = vec2u(input.clip.xy) % vec2u(40u);
    let texel = (local * 16u + vec2u(8u)) / vec2u(40u);
    let origin = 16u * vec2u(input.tile % 8u, input.tile / 8u);
    return textureLoad(atlas, origin + texel, 0);
}
