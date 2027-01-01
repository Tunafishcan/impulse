// What stands in the world at a pin, for `overlay-shader`: solids traced in the pixels of one rectangle, no mesh and no depth buffer. In
// its own units: 0 is the place it stands on, y goes up and z to the viewer.
const SOLIDS = 4u;
const STEPS = 40u;
// Half the side of its glow.
const GLOW = .8;
// Seconds: they would all move as one.
const APART = 7.;

// As in `solid.rs`.
struct Solid {
    // Its kind, then what the kind takes.
    a: vec4f,
    b: vec4f,
    c: vec4f,
    // How far it turns, the seconds of it and of its beat, how much of the first beat is over.
    swing: vec4f,
    // From and to: how high it is and how large.
    lift: vec4f,
    // From and to, how sharp the top of the wave is, and 1 for a beat that starts over: there it is how much of the solid shows.
    light: vec4f,
}

struct Numbers {
    solids: array<Solid, SOLIDS>,
    // Half its sides and how high it is, then where it burns and how much.
    bounds: vec4f,
    // The first is how high its beam goes.
    look: vec4f,
}

// In the last byte of a mark's own, as in `mod.rs`: which part of the pin this is, and whether it is dim and still.
const PART = 3u;
const RING = 1u;
const BEAM = 2u;
const QUIET = 4u;
// How much of a quiet one shows: dim alone, black glass still catches the eye.
const FAINT = .35;

const NONE = 0.;
const ROUND = 1.;
const SPIKE = 2.;

// Its light, from above.
const SKY = vec3f(.62, .74, .82);

struct Corner {
    @builtin(position) position: vec4f,
    // On the way through the pixel in the body's units, or a place in the plane of what is flat.
    @location(0) way: vec3f,
    @location(1) @interpolate(flat) eye: vec4f,
    @location(2) @interpolate(flat) colour: vec4f,
    @location(3) @interpolate(flat) icon: vec4f,
    // 1 for a quiet one, and its light.
    @location(4) @interpolate(flat) state: vec2f,
    @location(5) @interpolate(flat) pose0: vec4f,
    @location(6) @interpolate(flat) pose1: vec4f,
    @location(7) @interpolate(flat) pose2: vec4f,
    @location(8) @interpolate(flat) pose3: vec4f,
    // From the middle of its glow, which ends at 1.
    @location(9) glow: vec2f,
    @location(10) @interpolate(flat) part: u32,
}

fn wave(at: f32) -> f32 { return .5 - .5 * cos(6.2831853 * at); }

// Its turn, how high it is, how large and how bright.
fn pose(part: Solid, time: f32) -> vec4f {
    let beat = fract(time / part.swing.z + part.swing.w);
    let runs = part.light.w > .5;
    let go = select(pow(wave(beat), part.light.z), beat, runs);
    let light = select(go, sin(3.1415927 * beat), runs);
    return vec4f(part.swing.x * sin(6.2831853 * time / part.swing.y), mix(part.lift.x, part.lift.y, go), mix(part.lift.z, part.lift.w, go),
                 mix(part.light.x, part.light.y, light));
}

@vertex
fn vertex(mark: Mark, @builtin(vertex_index) id: u32) -> Corner {
    let at = mark.at;
    let corner = vec2f(f32(id & 1u), f32(id >> 1u));
    let size = at.w;
    let up = stage.upward.xyz;
    // Its face is to the viewer, its axis to the sky.
    let back = -at.xyz + 1e-4 * size * stage.up.xyz;
    let front = normalize(back - dot(back, up) * up);
    var side = cross(up, front);
    side = select(side, -side, dot(side, stage.right.xyz) < 0.);
    let bits = u32(round(mark.own.w * 255.));
    let quiet = (bits & QUIET) != 0u;
    let apart = dot(mark.place.xyz, vec3f(.37, .73, .51)) / APART;
    let time = stage.frame.z + (apart - floor(apart)) * APART;

    var made: Corner;
    made.part = bits & PART;
    made.colour = vec4f(mark.own.rgb, 1.);
    made.icon = mark.sprite;
    made.state = vec2f(select(0., 1., quiet), mark.place.w * select(1., FAINT, quiet));
    if made.part == RING {
        let flat_ = (corner * 2. - 1.) * 1.2;
        made.position = clip(at.xyz + (side * flat_.x + front * flat_.y + up * .05) * size);
        made.way = vec3f(flat_, time);
        return made;
    }
    let tall = 1. / length(stage.up.xyz);
    if made.part == BEAM {
        let axis = at.xyz + up * mix(stage.numbers.bounds.z, stage.numbers.look.x, corner.y) * size;
        let across = normalize(cross(up, axis));
        let wide = max(.12 * size, dot(stage.forward.xyz, axis) * tall * 13. / stage.frame.y);
        made.position = clip(axis + across * (corner.x * 2. - 1.) * wide);
        made.way = vec3f(corner.x * 2. - 1., corner.y, time);
        return made;
    }
    // The part of the screen its box takes.
    var low = vec2f(1e9);
    var high = vec2f(-1e9);
    let bounds = stage.numbers.bounds;
    for (var i = 0u; i < 8u; i++) {
        let far = vec3f(select(-bounds.x, bounds.x, (i & 1u) != 0u), select(0., bounds.y, (i & 2u) != 0u), select(-bounds.x, bounds.x, (i & 4u) != 0u));
        let seen = clip(at.xyz + (side * far.x + up * far.y + front * far.z) * size);
        let place = seen.xy / max(seen.w, 1e-6);
        low = min(low, place);
        high = max(high, place);
    }
    let burns = clip(at.xyz + up * bounds.z * size);
    let middle = burns.xy / max(burns.w, 1e-6);
    let glow = GLOW * size * vec2f(length(stage.right.xyz), length(stage.up.xyz)) / max(burns.w, 1e-6);
    if bounds.w > 0. && !quiet {
        low = min(low, middle - glow);
        high = max(high, middle + glow);
    }
    let more = 3. / stage.frame.xy;
    let place = mix(low - more, high + more, corner);
    made.position = vec4f(place, 0., 1.);
    made.glow = (place - middle) / glow;
    let right = stage.right.xyz;
    let above = stage.up.xyz;
    let way = stage.forward.xyz + place.x * right / dot(right, right) + place.y * above / dot(above, above);
    made.way = vec3f(dot(way, side), dot(way, up), dot(way, front));
    // What a pixel takes, one deep.
    made.eye = vec4f(-vec3f(dot(at.xyz, side), dot(at.xyz, up), dot(at.xyz, front)) / size, 2. * tall / stage.frame.y);
    // A quiet one stands still.
    let still = select(time, .4, quiet);
    made.pose0 = pose(stage.numbers.solids[0], still);
    made.pose1 = pose(stage.numbers.solids[1], still);
    made.pose2 = pose(stage.numbers.solids[2], still);
    made.pose3 = pose(stage.numbers.solids[3], still);
    return made;
}

fn turned(p: vec3f, by: f32) -> vec3f {
    let c = cos(by);
    let s = sin(by);
    return vec3f(c * p.x - s * p.z, p.y, s * p.x + c * p.z);
}

fn placed(p: vec3f, pose: vec4f) -> vec3f {
    return turned(vec3f(p.x, p.y - pose.y, p.z), pose.x) / pose.z;
}

fn corner_of(d: vec2f) -> f32 { return length(max(d, vec2f(0.))) + min(max(d.x, d.y), 0.); }

// How far a solid is, in its own units.
fn from_solid(solid: Solid, at: vec3f) -> f32 {
    let a = solid.a;
    let b = solid.b;
    if a.x == ROUND {
        let p = select(at, at.xzy, a.y > .5);
        let r = length(p.xy);
        let z = abs(p.z);
        let d = vec2f(select(r - a.z, max(r - a.z, b.y - r), b.y > 0.), z - a.w);
        let far = max(corner_of(d), (d.x + d.y + b.x) * .7071);
        // The dish.
        if b.z > 0. { return max(far, -corner_of(vec2f(r - b.z, a.w - b.w - z))); }
        return far;
    }
    if a.x == SPIKE {
        let q = abs(at.xz);
        let wide = normalize(a.yz);
        let deep = normalize(a.yw);
        return max(max(wide.x * q.x - wide.y * at.y, deep.x * q.y - deep.y * at.y), at.y - a.y);
    }
    // An arrow.
    let x = abs(at.x);
    let k = a.w / a.z;
    let half = b.x * .5;
    let d = vec2f(max((abs(at.y - k * x - half) - half) / sqrt(1. + k * k), x - a.z), abs(at.z) - b.y);
    return max(corner_of(d), (d.x + d.y + b.z) * .7071);
}

fn far_from(i: u32, p: vec3f, pose: vec4f) -> f32 {
    return from_solid(stage.numbers.solids[i], placed(p, pose)) * pose.z;
}

// How far the nearest solid is, and which: a loop over them would have to index what comes with the pixel.
fn nearest(p: vec3f, corner: Corner) -> vec2f {
    let solids = &stage.numbers.solids;
    var near = vec2f(1e9, 0.);
    if (*solids)[0].a.x != NONE { near = nearer(near, far_from(0u, p, corner.pose0), 0.); }
    if (*solids)[1].a.x != NONE { near = nearer(near, far_from(1u, p, corner.pose1), 1.); }
    if (*solids)[2].a.x != NONE { near = nearer(near, far_from(2u, p, corner.pose2), 2.); }
    if (*solids)[3].a.x != NONE { near = nearer(near, far_from(3u, p, corner.pose3), 3.); }
    return near;
}

fn nearer(near: vec2f, far: f32, which: f32) -> vec2f { return select(near, vec2f(far, which), far < near.x); }

fn band(at: f32, low: f32, high: f32, px: f32) -> f32 {
    return smoothstep(low - px, low + px, at) * (1. - smoothstep(high - px, high + px, at));
}

// How lit a solid's surface is there: `n` in its own axes.
fn lit(solid: Solid, at: vec3f, n: vec3f, px: f32) -> f32 {
    let a = solid.a;
    let b = solid.b;
    let c = solid.c;
    if a.x == ROUND {
        if b.y > 0. { return 1.; }
        let lies = a.y > .5;
        let r = length(select(at.xy, at.xz, lies));
        return band(r, c.x, c.y, px) * step(.8, abs(select(n.z, n.y, lies)));
    }
    if a.x == SPIKE {
        let edge = a.zw * at.y / a.y - abs(at.xz);
        let line = max(.55 * px, .0075);
        let near = min(edge.x, edge.y);
        let side = min(max(edge.x, edge.y), max(a.y - at.y, 0.));
        return 1. - smoothstep(line - .5 * px, line + px, select(side, near, n.y > .5));
    }
    return step(.9, abs(n.z));
}

// A tent over what the pixel takes: the atlas has no smaller copies of its pictures.
fn icon(uv: vec2f, part: vec4f, texels: f32) -> vec4f {
    let size = vec2f(textureDimensions(picture));
    // Whole texels, but for what the division lost.
    let low = round(part.xy * size);
    let high = low + round(part.zw * size);
    let at = mix(low, high, uv) - .5;
    let wide = clamp(texels, 1., 6.);
    let from_ = vec2i(ceil(at - wide));
    let to = vec2i(floor(at + wide));
    var sum = vec4f(0.);
    var all_ = 0.;
    for (var y = from_.y; y <= to.y; y++) {
        for (var x = from_.x; x <= to.x; x++) {
            let place = vec2f(f32(x), f32(y));
            let much = max(1. - abs(place - at) / wide, vec2f(0.));
            let share = much.x * much.y;
            all_ += share;
            if all(place >= low) && all(place < high) { sum += textureLoad(picture, vec2i(x, y), 0) * share; }
        }
    }
    return sum / max(all_, 1e-4);
}

fn body(corner: Corner) -> vec4f {
    let long = length(corner.way);
    let way = corner.way / long;
    let eye = corner.eye.xyz;
    // Half of what a pixel takes, one far.
    let px = corner.eye.w * .5 * long;
    let bounds = stage.numbers.bounds;
    let one = (vec3f(-bounds.x, 0., -bounds.x) - eye) / way;
    let two = (bounds.xyx - eye) / way;
    let first = min(one, two);
    let last = max(one, two);
    let end = min(min(last.x, last.y), last.z);
    var t = max(max(first.x, first.y), max(first.z, 0.));
    var best = 1e3;
    var at = t;
    var which = 0.;
    for (var i = 0u; i < STEPS; i++) {
        if t >= end { break; }
        let near = nearest(eye + way * t, corner);
        let wide = px * t;
        if near.x < best * wide {
            best = near.x / wide;
            at = t;
            which = near.y;
        }
        if near.x < wide * .1 { break; }
        t += near.x;
    }
    let cover = 1. - smoothstep(0., 1.4, best);
    if cover < .01 { return vec4f(0.); }

    let p = eye + way * at;
    let wide = px * at;
    let h = vec2f(1., -1.) * max(wide, .0004);
    let n = normalize(h.xyy * nearest(p + h.xyy, corner).x + h.yyx * nearest(p + h.yyx, corner).x
                    + h.yxy * nearest(p + h.yxy, corner).x + h.xxx * nearest(p + h.xxx, corner).x);
    let solid = stage.numbers.solids[u32(which)];
    var pose = select(corner.pose0, corner.pose1, which > .5);
    pose = select(pose, corner.pose2, which > 1.5);
    pose = select(pose, corner.pose3, which > 2.5);
    var there = 1.;
    if solid.light.w > .5 {
        there = min(pose.w, 1.);
        pose.w = max(pose.w, 1.);
    }
    let q = placed(p, pose);
    let m = turned(n, pose.x);
    let glow = clamp(lit(solid, q, m, wide / max(dot(n, -way), .2)) * pose.w, 0., 2.);
    var face = vec4f(0.);
    if solid.c.w > 0. && abs(m.z) > .8 {
        let uv = vec2f(q.x * sign(q.z), -q.y) / solid.c.w * .5 + .5;
        if all(uv > vec2f(0.)) && all(uv < vec2f(1.)) {
            let texels = f32(textureDimensions(picture).x) * corner.icon.z * wide / solid.c.w;
            face = icon(uv, corner.icon, texels);
        }
    }

    let colour = corner.colour.rgb;
    let loud = 1. - corner.state.x;
    let facing = max(dot(n, -way), 0.);
    // Black glass: the sky, a soft lamp above and a rim of its own colour.
    let lamp_at = normalize(vec3f(-.5, .75, .4));
    let key = max(dot(n, lamp_at), 0.);
    let back = reflect(way, n);
    let lamp = smoothstep(.5, .8, dot(back, lamp_at));
    let fresnel = .06 + .94 * pow(1. - facing, 4.);
    let around = mix(vec3f(.03), SKY, smoothstep(-.25, .8, back.y)) + lamp * .75;
    var glass = vec3f(.03, .034, .036) * (.6 + 1.2 * key) + around * mix(.12, .8, fresnel) + colour * .32 * pow(1. - facing, 2.5) * loud;
    // What burns inside shines on the glass around it.
    let off = p - vec3f(0., stage.numbers.bounds.z, 0.);
    glass += colour * .5 * exp(-dot(off, off) * 14.) * loud * min(pose.w, 1.4);
    let bright = mix(colour, vec3f(1.), .1 + .3 * facing * facing) * (.55 + .5 * min(max(pose.w, glow), 1.6));
    let light = mix(colour * .55 + .1, bright, loud);
    let seen = mix(glass, light, min(glow, 1.));
    return vec4f(seen * (1. - face.a) + face.rgb * mix(.6, 1., loud), 1.) * cover * there;
}

fn line(far: f32, at: f32, half: f32, px: f32) -> f32 { return 1. - smoothstep(half - px * .5, half + px, abs(far - at)); }

// On a plane a hand over the ground: four arcs that turn, and a wave that leaves them.
fn ring(corner: Corner, px: f32) -> vec4f {
    let far = length(corner.way.xy);
    let time = corner.way.z;
    let cut = abs(fract(atan2(corner.way.y, corner.way.x) / 6.2831853 * 4. + time * .12) - .5) * 2.;
    let gap = 1. - smoothstep(.8, .8 + 4. * px / max(far, .1), cut);
    let go = fract(time / 2.2);
    let much = line(far, .5, .017, px) * gap + line(far, .5 + .6 * go, .006, px) * (1. - go) * .7;
    return vec4f(corner.colour.rgb * much * 1.05, much * .8);
}

fn beam(corner: Corner) -> vec4f {
    let x = abs(corner.way.x);
    let y = corner.way.y;
    let core = exp(-x * x * 45.);
    let along = smoothstep(0., .04, y) * (1. - y * y) * (.85 + .15 * sin(y * 22. - corner.way.z * 3.));
    let much = (core + exp(-x * x * 7.) * .3) * (1. - x) * along;
    return vec4f(mix(corner.colour.rgb, vec3f(1.), core * .35) * much, much * .7);
}

fn halo(corner: Corner) -> vec4f {
    let far = length(corner.glow);
    let much = exp(-far * far * 9.) * .3 * (1. - smoothstep(.7, 1., far)) * stage.numbers.bounds.w * (1. - corner.state.x);
    return vec4f(corner.colour.rgb * much, much * .15);
}

@fragment
fn pixel(corner: Corner) -> @location(0) vec4f {
    // Asked before anything forks.
    let px = fwidth(length(corner.way.xy));
    var colour: vec4f;
    if corner.part == RING { colour = ring(corner, px); }
    else if corner.part == BEAM { colour = beam(corner); }
    else {
        let front = body(corner);
        colour = front + halo(corner) * (1. - front.a);
    }
    return seen(colour, corner.state.y);
}
