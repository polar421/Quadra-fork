fn silk_fold(spot: vec2<f32>, time: f32) -> f32 {
    let drift = vec2<f32>(time * 0.10, -time * 0.07);
    let warp = vec2<f32>(
        noise(spot * 0.8 + drift),
        noise(spot * 0.8 + vec2<f32>(5.2, 1.3) - drift),
    );
    return noise(spot * 1.4 + warp * 2.4 + vec2<f32>(0.0, time * 0.04));
}

fn glow(spot: vec2<f32>) -> vec3<f32> {
    let time = scene.seconds * 0.08;
    let place = spot / scene.size.y * 2.0;
    let broad = silk_fold(place * 0.8, time);
    let fine = silk_fold(place * 1.7 + broad * 0.5, time * 1.2);
    let shifted = silk_fold(place * 1.7 + broad * 0.5 + vec2<f32>(0.015, 0.0), time * 1.2);
    let fold = smoothstep(0.25, 0.85, fine);
    let sheen = pow(max(1.0 - abs(shifted - fine) * 35.0, 0.0), 8.0);
    let cloth = mix(tint(0u), tint(1u), smoothstep(0.2, 0.7, broad));
    let color = mix(scene.base.rgb, cloth, 0.35 + 0.3 * fold);
    return color + tint(2u) * sheen * 0.22 + tint(2u) * fold * 0.05;
}

fn light_at(covering: Covering) -> vec3<f32> {
    return sampled_glow(covering);
}
