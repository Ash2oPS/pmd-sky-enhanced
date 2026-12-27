// Both paths write integer RGBA. No blending state, interpolation or filtering.
struct Vertex {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat) settings: u32,
}

@vertex fn vs(@builtin(vertex_index) n: u32, @builtin(instance_index) packed: u32) -> Vertex {
    let corners = array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3));
    return Vertex(vec4f(corners[n],0,1), packed);
}

@group(0) @binding(0) var source: texture_2d<u32>;

// Actual 0xFFRRGGBB input. Each plane is a separate half of the same upload.
@fragment fn copied(v: Vertex) -> @location(0) vec4u {
    let at = vec2u(v.clip.xy) + vec2u(0, 192u * (v.settings & 1u));
    let value = textureLoad(source, at, 0).x;
    return (vec4u(value) >> vec4u(16, 8, 0, 24)) & vec4u(255);
}

fn palette(index:u32, engine:u32, obj:u32) -> vec3u {
    let base = vec3u(2, 3, 0) + engine*vec3u(9,13,3) + obj*vec3u(3,17,12);
    return (base + index*vec3u(5,9,3) + vec3u(0,0,(index/32u)*4u)) & vec3u(31);
}

fn coverage(local:vec2i, engine:u32, group:u32) -> u32 {
    if any(local<vec2i(0)) || any(local>=vec2i(32)) { return 0u; }
    let u = select(local.x,31-local.x,group==1u);
    let w = select(local.y,31-local.y,engine==1u);
    return (u32(u + 3*w)+5u*engine+7u*group)&15u;
}

// Independent direct composition. Locate the nearest source box by its center.
@fragment fn composed(v: Vertex) -> @location(0) vec4u {
    let panel = v.settings & 1u;
    let engine = panel ^ ((v.settings >> 6u)&1u);
    let invert = (v.settings & 32u) != 0u;
    let phase = (v.settings >> 1u)&15u;
    let p = vec2u(v.clip.xy);
    let scroll = vec2u(250,251)+phase*vec2u(3,5)+engine*vec2u(17,7);
    let world = (p+scroll)&vec2u(63);
    let ground = palette((3u*world.x+5u*world.y+engine*17u)&63u,engine,0u);
    let size = vec2i(128,96);
    let center = ((vec2i(p) + vec2i(64,48)) / size) * size;
    let shift = vec2i(i32(phase%8u),i32((phase*3u+engine*5u)%8u));
    let local = vec2i(p)-center+vec2i(20)-shift;
    let a = coverage(local,engine,0u);
    let b = coverage(local-vec2i(5,4),engine,1u);
    var result = ground;
    if b != 0u && (invert || a==0u) {
        result = palette(b+16u,engine,1u);
    } else if a!=0u {
        let eva = select((phase*5u+1u)%17u,16u,phase==15u);
        let evb = select(16u-eva,16u,phase==15u);
        result = min((palette(a,engine,1u)*eva + ground*evb) >> vec3u(4), vec3u(31));
    }
    return vec4u((result<<vec3u(3)) | (result>>vec3u(2)),255);
}
