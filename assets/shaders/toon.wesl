import bevy_pbr::render::forward_io::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> color: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(in.world_normal);
    let light_dir = normalize(vec3<f32>(4.0, 8.0, 4.0));
    let light = max(dot(normal, light_dir), 0.0);

    // แบ่งแสงเป็น 3 ระดับ
    var shade = 0.35;
    if light > 0.3 { shade = 0.65; }
    if light > 0.7 { shade = 1.0; }

    return vec4<f32>(color.rgb * shade, color.a);
}