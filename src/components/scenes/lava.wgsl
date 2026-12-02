fn lava_field(spot: vec2<f32>, time: f32) -> f32 {
    let drift = vec2<f32>(time * 0.08, -time * 0.06);
    let warp = vec2<f32>(
        noise(spot * 1.3 + drift + vec2<f32>(1.7, 9.2)),
        noise(spot * 1.3 + vec2<f32>(8.3, 2.8) - drift),
    );
    return noise(spot * 2.4 + warp * 2.8 + vec2<f32>(0.0, time * 0.05));
}

fn glow(spot: vec2<f32>) -> vec3<f32> {
    let time = scene.seconds * 0.09;
    let place = spot / scene.size.y * 1.7;
    let broad = lava_field(place * 0.8, time);
    let fine = lava_field(place * 1.9 + broad * 0.6, time * 1.4);
    let molten = smoothstep(0.3, 0.8, broad);
    let vein = 1.0 - smoothstep(0.0, 0.06, abs(fine - 0.58));
    let heat = mix(tint(0u), tint(1u), smoothstep(0.25, 0.9, fine));
    let body = mix(scene.base.rgb, tint(2u) * 0.16, smoothstep(0.0, 0.9, broad));
    let pulse = 0.9 + 0.1 * sin(time * 3.0 + broad * 6.0);
    return body + heat * (0.18 + 0.5 * molten) * pulse + tint(1u) * vein * (0.3 + 0.4 * molten);
}

fn light_at(covering: Covering) -> vec3<f32> {
    return sampled_glow(covering);
}
