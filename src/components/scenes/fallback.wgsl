fn light_at(covering: Covering) -> vec3<f32> {
    return scene.base_light.rgb;
}

fn fallback_color(covering: Covering) -> vec3<f32> {
    let glow = (1.0 - covering.uv.y) * 0.32;
    return mix(scene.base_light.rgb, scene.tint_lights[0].rgb * 0.35 + scene.base_light.rgb, glow);
}

@fragment
fn fallback(covering: Covering) -> @location(0) vec4<f32> {
    return vec4<f32>(srgb_from_linear(fallback_color(covering)), 1.0);
}

@fragment
fn fallback_on_srgb(covering: Covering) -> @location(0) vec4<f32> {
    return vec4<f32>(fallback_color(covering), 1.0);
}
