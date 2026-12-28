struct Part {
    center: vec2<f32>,
    half_size: vec2<f32>,
    // Only x is used; the rest is padding.
    radius: vec4<f32>,
};

struct Glass {
    screen: vec2<f32>,
    center: vec2<f32>,
    half_size: vec2<f32>,
    reach: f32,
    radius: f32,
    tint: vec4<f32>,
    blur: f32,
    refraction: f32,
    bevel: f32,
    dispersion: f32,
    saturation: f32,
    highlight: f32,
    shadow: f32,
    shadow_blur: f32,
    opacity: f32,
    pixel: f32,
    luma: vec2<f32>,
    // Where to flip the background, if `mirrored` is 1.
    mirror: f32,
    mirrored: f32,
    // Height at the bottom over which the glass disappears.
    fade: f32,
    // How far apart two parts still pull at each other.
    blend: f32,
    // Parts in x, 0 for a single rectangle. If y is 1, only the tint is painted.
    count: vec4<u32>,
    parts: array<Part, 16>,
};

@group(0) @binding(0) var<uniform> glass: Glass;
@group(0) @binding(1) var backdrop: texture_2d<f32>;
@group(0) @binding(2) var backdrop_sampler: sampler;

@vertex
fn vs_glass(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32(index & 1u), f32(index >> 1u)) * 2.0 - 1.0;
    let position = glass.center + corner * (glass.half_size + glass.reach);
    let ndc = position / glass.screen * 2.0 - 1.0;
    return vec4<f32>(ndc.x, -ndc.y, 0.0, 1.0);
}

fn box_distance(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q = abs(p) - half_size + radius;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

fn box_normal(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> vec2<f32> {
    let q = abs(p) - half_size + radius;
    let side = select(vec2<f32>(-1.0), vec2<f32>(1.0), p >= vec2<f32>(0.0));
    if q.x > 0.0 && q.y > 0.0 {
        return normalize(q) * side;
    }
    return select(vec2<f32>(0.0, side.y), vec2<f32>(side.x, 0.0), q.x > q.y);
}

/// The normal in xy and the distance to the edge in z, for a position relative to the centre.
fn surface(p: vec2<f32>) -> vec3<f32> {
    if glass.count.x == 0u {
        return vec3<f32>(
            box_normal(p, glass.half_size, glass.radius),
            box_distance(p, glass.half_size, glass.radius),
        );
    }
    var merged = vec3<f32>(0.0, 0.0, 1e6);
    for (var i = 0u; i < glass.count.x; i++) {
        let part = glass.parts[i];
        let q = p + glass.center - part.center;
        let next = vec3<f32>(
            box_normal(q, part.half_size, part.radius.x),
            box_distance(q, part.half_size, part.radius.x),
        );
        // Edges that face the same way aren't pulled together, or a shape on top of another
        // would make both swell.
        let blend = glass.blend * clamp(1.0 - dot(merged.xy, next.xy), 0.0, 1.0);
        let mixed = max(blend - abs(merged.z - next.z), 0.0) / max(blend, 1e-4);
        let near = select(next, merged, merged.z < next.z);
        let far = select(merged, next, merged.z < next.z);
        merged = vec3<f32>(
            mix(near.xy, far.xy, 0.5 * mixed),
            near.z - 0.25 * mixed * mixed * blend,
        );
    }
    // Normals cancel out in the middle of a neck. Leaving them short there avoids a crease.
    return vec3<f32>(merged.xy / max(length(merged.xy), 0.5), merged.z);
}

// B-spline filtering hides the blocks that plain bilinear leaves in the small mips.
fn sample_smooth(uv: vec2<f32>, level: f32) -> vec3<f32> {
    let size = vec2<f32>(textureDimensions(backdrop, u32(level)));
    let coord = uv * size - 0.5;
    let base = floor(coord);
    let f = coord - base;
    let w0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0;
    let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
    let w3 = f * f * f / 6.0;
    let w2 = 1.0 - w0 - w1 - w3;
    let g0 = w0 + w1;
    let g1 = w2 + w3;
    let a = (base - 0.5 + w1 / g0) / size;
    let b = (base + 1.5 + w3 / g1) / size;
    return (textureSampleLevel(backdrop, backdrop_sampler, vec2<f32>(a.x, a.y), level).rgb * g0.x
          + textureSampleLevel(backdrop, backdrop_sampler, vec2<f32>(b.x, a.y), level).rgb * g1.x) * g0.y
         + (textureSampleLevel(backdrop, backdrop_sampler, vec2<f32>(a.x, b.y), level).rgb * g0.x
          + textureSampleLevel(backdrop, backdrop_sampler, vec2<f32>(b.x, b.y), level).rgb * g1.x) * g1.y;
}

fn sample_backdrop(position: vec2<f32>, blur: f32) -> vec3<f32> {
    var p = position;
    if glass.mirrored > 0.5 {
        // Stay far enough inside the reflected part that the blur doesn't reach past its edges.
        let margin = min(1.5 * blur, glass.half_size.y);
        let away = glass.mirror - position.x;
        p.x = glass.mirror + sign(away) * max(abs(away), margin);
        let inner = glass.half_size.y - margin;
        p.y = clamp(position.y, glass.center.y - inner, glass.center.y + inner);
    }
    let uv = p / glass.screen;
    let top = f32(textureNumLevels(backdrop) - 1u);
    let level = clamp(log2(max(blur, 1.0)), 0.0, top);
    if level < 0.01 {
        return textureSampleLevel(backdrop, backdrop_sampler, uv, 0.0).rgb;
    }
    let low = floor(level);
    let high = min(low + 1.0, top);
    return mix(sample_smooth(uv, low), sample_smooth(uv, high), level - low);
}

/// Premultiplied, in gamma space like the rest of egui.
fn shade(position: vec2<f32>) -> vec4<f32> {
    let p = position - glass.center;
    let edge = surface(p);
    let d = edge.z;
    let inside = clamp(0.5 - d, 0.0, 1.0);

    if glass.count.y == 1u {
        return vec4<f32>(glass.tint.rgb, 1.0) * glass.tint.a * inside * glass.opacity;
    }

    var shadow = vec4<f32>(0.0);
    if inside < 1.0 {
        let drop = surface(p - vec2<f32>(0.0, glass.shadow_blur * 0.3)).z;
        let spread = max(glass.shadow_blur, 1.0);
        let falloff = 1.0 - smoothstep(-spread, spread, drop);
        shadow.a = glass.shadow * falloff * (1.0 - inside);
    }
    if inside <= 0.0 {
        return shadow * glass.opacity;
    }

    var strength = 1.0;
    if glass.fade > 0.0 {
        strength = smoothstep(0.0, glass.fade, glass.half_size.y - p.y);
    }
    let blur = glass.blur * strength;

    let depth = max(-d, 0.0);
    let normal = edge.xy;
    let rim = clamp(1.0 - depth / max(glass.bevel, 1.0), 0.0, 1.0);
    // The slope of a rounded bevel: flat in the middle, steep at the edge.
    let bend = (1.0 - sqrt(max(1.0 - rim * rim, 0.0))) * glass.refraction;

    var color: vec3<f32>;
    if bend > 0.25 && glass.dispersion > 0.0 {
        let split = glass.dispersion * 0.35;
        color = vec3<f32>(
            sample_backdrop(position - normal * bend * (1.0 - split), blur).r,
            sample_backdrop(position - normal * bend, blur).g,
            sample_backdrop(position - normal * bend * (1.0 + split), blur).b,
        );
    } else {
        color = sample_backdrop(position - normal * bend, blur);
    }

    let weights = vec3<f32>(0.2126, 0.7152, 0.0722);
    color = mix(vec3<f32>(dot(color, weights)), color, glass.saturation);
    color = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
    // Squeeze the brightness so text on top stays readable. Fading to black or white keeps the hue.
    let luma = dot(color, weights);
    let wanted = mix(glass.luma.x, glass.luma.y, luma);
    if wanted < luma {
        color *= wanted / luma;
    } else if luma < 1.0 {
        color = 1.0 - (1.0 - color) * (1.0 - wanted) / (1.0 - luma);
    }
    color = mix(color, glass.tint.rgb, glass.tint.a);

    // Light from the top left, with a weaker bounce on the opposite rim.
    let facing = dot(normal, normalize(vec2<f32>(-0.55, -0.83)));
    let lit = pow(max(facing, 0.0), 1.5) + 0.45 * pow(max(-facing, 0.0), 2.0) + 0.12;
    let line = 1.0 - smoothstep(0.4, 1.6, depth / glass.pixel);
    let glow = rim * rim * rim * 0.18;
    color += (vec3<f32>(1.0) - color) * clamp((line * 0.85 + glow) * lit * glass.highlight, 0.0, 1.0);

    return (vec4<f32>(color, 1.0) * inside + shadow) * glass.opacity * strength;
}

@fragment
fn fs_glass(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return shade(position.xy);
}

@fragment
fn fs_glass_srgb(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let c = shade(position.xy);
    let low = c.rgb / 12.92;
    let high = pow((c.rgb + 0.055) / 1.055, vec3<f32>(2.4));
    return vec4<f32>(select(high, low, c.rgb < vec3<f32>(0.04045)), c.a);
}

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

@vertex
fn vs_full(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

// A 1-3-3-1 kernel in four bilinear taps, which avoids the shimmer of a box filter.
@fragment
fn fs_halve(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = 1.0 / vec2<f32>(textureDimensions(source));
    let center = position.xy * 2.0 * texel;
    let o = 0.75 * texel;
    return 0.25 * (textureSampleLevel(source, source_sampler, center + vec2<f32>(-o.x, -o.y), 0.0)
                 + textureSampleLevel(source, source_sampler, center + vec2<f32>(o.x, -o.y), 0.0)
                 + textureSampleLevel(source, source_sampler, center + vec2<f32>(-o.x, o.y), 0.0)
                 + textureSampleLevel(source, source_sampler, center + vec2<f32>(o.x, o.y), 0.0));
}
