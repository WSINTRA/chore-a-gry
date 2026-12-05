//! Surfaces for the moor's dry-stone walls and the works by the river (generated, after every
//! other slot): `T_RUBBLE`, the gritstone rubble of a dry-stone wall in rough courses; `T_WALLING`,
//! the bigger, paler coursed gritstone of a roadside wall seen from the lane; `T_HOLDER`,
//! a gas holder's lifts of riveted steel plate in faded paint, rust bleeding from the seams;
//! `T_TOWER`, a cooling tower's concrete shell, the lift lines of its formwork and the rain's
//! streaks down it.
use super::*;

/// Dry-stone walling (`T_RUBBLE`, 2 m by 1.2 m a repeat): gritstone rubble laid in rough
/// courses of every depth, each stone its own size, colour and rounded, bitten edge, no mortar
/// (the joints are deep and dark), lichen on the faces and moss on the stones' tops and in the
/// joints, more of it low down (v towards 1 is the foot of the wall).
pub(crate) fn rubble_tile() -> TexOut {
    const W: f32 = 2.0;
    const H: f32 = 1.2;
    // the courses down the repeat (metres, scaled to fill it exactly)
    let raw = [0.15f32, 0.1, 0.19, 0.12, 0.085, 0.16, 0.13, 0.105, 0.17];
    let sum: f32 = raw.iter().sum();
    let rows: Vec<f32> = raw.iter().map(|r| r * H / sum).collect();
    let tops: Vec<f32> = rows.iter().scan(0.0, |t, r| {
        let a = *t;
        *t += r;
        Some(a)
    }).collect();
    // the stones of each course: ends along it, scaled so that the course fills the repeat, and
    // where it starts (so that the joints do not line up)
    let ends: Vec<Vec<f32>> = (0..rows.len())
        .map(|r| {
            let mut ls = vec![];
            let mut t = 0.0;
            let mut k = 0;
            while t < W - 0.12 {
                // through-stones and long ones now and then, small pinning stones between
                let l = 0.14 + 0.42 * h2(r as i32, k, 401).powf(1.6);
                ls.push(l);
                t += l;
                k += 1;
            }
            let s = W / t;
            ls.iter().scan(0.0, |a, l| {
                *a += l * s;
                Some(*a)
            }).collect()
        })
        .collect();
    let im = tile(512, |x, y, u, v| {
        let mx = u * W;
        // the courses are not ruled lines: they wander a couple of centimetres
        let my = (v * H + 0.035 * (fbm(u, v, 6, 2, 403) - 0.5)).rem_euclid(H);
        let r = tops.iter().rposition(|t| *t <= my).unwrap_or(0);
        let (top, rh) = (tops[r], rows[r]);
        let off = h2(r as i32, 0, 402) * W;
        let sx = (mx + off).rem_euclid(W);
        let k = ends[r].iter().position(|e| *e > sx).unwrap_or(ends[r].len() - 1);
        let s0 = if k == 0 { 0.0 } else { ends[r][k - 1] };
        let s1 = ends[r][k];
        // each stone sits a little lower or higher in its course and is a little shorter in it
        let id = hash(r as i32, k as i32, 405);
        let rnd = |n: u32| ((id >> n) & 255) as f32 / 255.0;
        let (sy0, sy1) = (top + 0.012 * rnd(0), top + rh - 0.004 - 0.022 * rnd(8));
        let (ex, ey) = ((sx - s0).min(s1 - sx), (my - sy0).min(sy1 - my));
        // rounded corners and a bitten, irregular edge
        let rc = 0.035 + 0.03 * rnd(16);
        let e = if ex < rc && ey < rc { rc - (rc - ex).hypot(rc - ey) } else { ex.min(ey) };
        let bite = 0.008 + 0.018 * fbm(u, v, 22, 3, 404);
        let grain = fbm(u, v, 48, 3, 406);
        let g = h2(x as i32, y as i32, 407);
        let low = v.powf(1.5);
        if e < bite || my < sy0 || my > sy1 {
            // the joint: deep shadow, a pinning stone here and there, moss growing in it
            let pin = h2((sx * 18.0) as i32, (my * 22.0) as i32 + r as i32 * 97, 408) > 0.8;
            let moss = fbm(u, v, 10, 2, 409) * (0.6 + 0.6 * low);
            let mut c = mul(hx(0x1c1a16), 0.8 + 0.4 * g);
            if pin {
                c = mul(hx(0x4e4a42), 0.8 + 0.3 * g);
            }
            if moss > 0.55 {
                c = mix3(c, mul(hx(0x3a4a1e), 0.8 + 0.4 * g), 0.75);
            }
            return (c, if pin { 0.25 } else { 0.05 });
        }
        // the face: gritstone in greys and browns, darker and greener low down
        let pal = [0x7c7466, 0x6a655b, 0x8e8574, 0x5f5a52, 0x847a66, 0x726a5a];
        let mut c = mul(hx(pal[(id % 6) as usize]), 0.78 + 0.28 * grain + 0.1 * g);
        c = mul(c, 1.0 - 0.12 * low);
        // a rounded face: shaded towards its edge
        let round = (e / 0.05).min(1.0);
        c = mul(c, 0.72 + 0.28 * round.sqrt());
        // lichen: pale grey-green rosettes and the odd yellow-orange spot
        let li = fbm(u + 0.3, v, 14, 3, 410);
        if li > 0.64 {
            c = mix3(c, hx(0xaeb29a), ((li - 0.64) * 6.0).min(0.7));
        }
        if h2((x / 3.0) as i32, (y / 3.0) as i32, 411) > 0.994 {
            c = mix3(c, hx(0xc8a040), 0.7);
        }
        // moss on the stone's top edge, where the rain sits
        let on_top = ((my - sy0) / 0.03).min(1.0);
        let mo = fbm(u, v, 12, 3, 412) * (0.55 + 0.7 * low);
        if mo > 0.5 && on_top < 1.0 {
            c = mix3(c, mul(hx(0x4a5e22), 0.85 + 0.3 * g), (1.0 - on_top) * ((mo - 0.5) * 6.0).min(0.85));
        } else if mo > 0.72 {
            c = mix3(c, mul(hx(0x4e6226), 0.85 + 0.3 * g), ((mo - 0.72) * 4.0).min(0.6));
        }
        (c, 0.35 + 0.45 * round.sqrt() + 0.12 * grain + 0.08 * rnd(24))
    });
    out(&im, 6.0, true, 0.93)
}

/// A roadside wall's face seen from the lane (`T_WALLING`, 2.8 m by 1.4 m a repeat;
/// `town/drystone.rs`, `along`): gritstone in courses of a hand's depth to a forearm's, the
/// stones longer than they are deep and pillowed by the weather, pale buff and grey in the sun
/// (the moor walls' `T_RUBBLE` is darker and smaller, seen across a field); dry joints dark
/// between them, wedged with pinning stones; grey-green lichen in rosettes over the faces and
/// the odd yellow spot, moss on the stones' tops and in the joints low down (v towards 1 is the
/// foot of the wall).
pub(crate) fn walling_tile() -> TexOut {
    const W: f32 = 2.8;
    const H: f32 = 1.4;
    let raw = [0.19f32, 0.13, 0.22, 0.15, 0.11, 0.2, 0.17, 0.12, 0.21];
    let sum: f32 = raw.iter().sum();
    let rows: Vec<f32> = raw.iter().map(|r| r * H / sum).collect();
    let tops: Vec<f32> = rows.iter().scan(0.0, |t, r| {
        let a = *t;
        *t += r;
        Some(a)
    }).collect();
    // each course's stones: lengths along it (now and then a short one, rarely a long through),
    // scaled to fill the repeat
    let ends: Vec<Vec<f32>> = (0..rows.len())
        .map(|r| {
            let mut ls = vec![];
            let mut t = 0.0;
            let mut k = 0;
            while t < W - 0.2 {
                let l = 0.2 + 0.46 * h2(r as i32, k, 421).powf(1.3);
                ls.push(l);
                t += l;
                k += 1;
            }
            let s = W / t;
            ls.iter().scan(0.0, |a, l| {
                *a += l * s;
                Some(*a)
            }).collect()
        })
        .collect();
    let im = tile(1024, |x, y, u, v| {
        let mx = u * W;
        let my = (v * H + 0.04 * (fbm(u, v, 5, 2, 423) - 0.5)).rem_euclid(H);
        let r = tops.iter().rposition(|t| *t <= my).unwrap_or(0);
        let (top, rh) = (tops[r], rows[r]);
        let off = h2(r as i32, 0, 422) * W;
        let sx = (mx + off).rem_euclid(W);
        let k = ends[r].iter().position(|e| *e > sx).unwrap_or(ends[r].len() - 1);
        let s0 = if k == 0 { 0.0 } else { ends[r][k - 1] };
        let s1 = ends[r][k];
        let id = hash(r as i32, k as i32, 425);
        let rnd = |n: u32| ((id >> n) & 255) as f32 / 255.0;
        // (a stone does not fill its course: it sits a little high or low, and its ends taper)
        let (sy0, sy1) = (top + 0.01 + 0.016 * rnd(0), top + rh - 0.006 - 0.02 * rnd(8));
        let along = (sx - s0) / (s1 - s0);
        let taper = 0.012 * (1.0 - (1.0 - (2.0 * along - 1.0).abs()).min(0.25) * 4.0) * (0.5 + rnd(20));
        let (ex, ey) = ((sx - s0).min(s1 - sx), (my - sy0 - taper).min(sy1 - taper - my));
        let rc = 0.018 + 0.025 * rnd(16);
        let e = if ex < rc && ey < rc { rc - (rc - ex).hypot(rc - ey) } else { ex.min(ey) };
        let bite = 0.005 + 0.011 * fbm(u, v, 26, 3, 424);
        let grain = fbm(u, v, 56, 3, 426);
        let g = h2(x as i32, y as i32, 427);
        let low = v.powf(1.6);
        if e < bite || my < sy0 + taper || my > sy1 - taper {
            // the dry joint: shadow, the back of the wall's hearting, a pinning stone wedged in
            let pin = fbm(u, v, 30, 2, 428) > 0.66;
            let moss = fbm(u, v, 9, 2, 429) * (0.5 + 0.7 * low);
            let mut c = mul(hx(0x3a352c), 0.8 + 0.3 * g);
            if pin {
                c = mul(hx(0x6e675a), 0.8 + 0.3 * g);
            }
            if moss > 0.55 {
                c = mix3(c, mul(hx(0x3e4c20), 0.8 + 0.4 * g), 0.7);
            }
            return (c, if pin { 0.28 } else { 0.04 });
        }
        // the face: weathered gritstone, buff to grey, a stone here and there darker or rusty
        let pal = [0x9a917c, 0x8a8372, 0xa79c84, 0x7f786a, 0x958a72, 0xaaa290, 0x857b66, 0x8f8676];
        let mut c = mul(hx(pal[(id % 8) as usize]), 0.82 + 0.22 * grain + 0.08 * g);
        if rnd(24) > 0.9 {
            c = mix3(c, hx(0x8a6e4e), 0.45);
        } else if rnd(24) < 0.08 {
            c = mul(c, 0.78);
        }
        c = mul(c, 1.0 - 0.14 * low);
        // pillowed: the face rolls off towards its edges, the top edge lit, the foot in shade
        let round = (e / 0.035).min(1.0);
        let up = ((sy1 - my) / (sy1 - sy0)).clamp(0.0, 1.0);
        c = mul(c, (0.8 + 0.2 * round.sqrt()) * (0.94 + 0.08 * up));
        // the bedding of the stone: faint lines along it
        let bed = (fbm(u * 0.5, v * 3.0, 40, 2, 430) - 0.5) * 0.12;
        c = mul(c, 1.0 + bed);
        // lichen: pale grey-green rosettes, bigger than the moor walls', and yellow spots
        let li = fbm(u + 0.37, v, 11, 3, 431);
        if li > 0.66 {
            c = mix3(c, hx(0xaab09a), ((li - 0.66) * 4.0).min(0.45));
        }
        let dots = fbm(u, v, 70, 2, 432);
        if dots > 0.74 {
            c = mix3(c, hx(0x5c5a50), 0.5);
        }
        if h2((x / 4.0) as i32, (y / 4.0) as i32, 433) > 0.996 {
            c = mix3(c, hx(0xc9a23e), 0.75);
        }
        // moss along a stone's top, where the rain sits, more of it low down
        let on_top = ((my - sy0) / 0.035).min(1.0);
        let mo = fbm(u, v, 13, 3, 434) * (0.45 + 0.8 * low);
        if mo > 0.52 && on_top < 1.0 {
            c = mix3(c, mul(hx(0x50622a), 0.85 + 0.3 * g), (1.0 - on_top) * ((mo - 0.52) * 6.0).min(0.85));
        }
        (c, 0.3 + 0.5 * round.sqrt() + 0.12 * grain + 0.06 * rnd(28))
    });
    out(&im, 6.5, true, 0.92)
}

/// A gas holder's lift (`T_HOLDER`, 3 m by 1.5 m a repeat): riveted plates two to a course,
/// two courses to the repeat (v from the top), in the faded green the gas board painted them,
/// chalky and patched; rust bleeds down from every seam and rivet row and shows bare where the
/// paint has gone.
pub(crate) fn holder_tile() -> TexOut {
    let im = tile(512, |x, y, u, v| {
        let (pu, pv) = ((u * 2.0).fract(), (v * 2.0).fract());
        let course = (v * 2.0) as i32;
        // the plates of the lower course are set half a plate along
        let pu = if course == 1 { (pu + 0.5).fract() } else { pu };
        let g = h2(x as i32, y as i32, 421);
        let big = fbm(u, v, 3, 3, 422);
        let col = (u * 64.0) as i32;
        // paint: faded and uneven, a plate here and there repainted
        let plate = hash(((u * 2.0 + if course == 1 { 0.5 } else { 0.0 }) as i32).rem_euclid(2), course, 423);
        let fresh = plate % 5 == 0;
        let mut c = mix3(hx(0x5c6c58), hx(0x7a8870), 0.3 + 0.5 * big);
        if fresh {
            c = mix3(c, hx(0x4e6050), 0.6);
        }
        c = mul(c, 0.9 + 0.12 * g);
        // the laps: a dark line along the top of each course and up each plate's edge, the
        // plate below standing proud of it
        let lap_h = pv < 0.02;
        let lap_v = pu < 0.008 || pu > 0.992;
        let mut h = 0.5;
        if lap_h || lap_v {
            c = mul(c, 0.55);
            h = 0.2;
        }
        // rivets in rows a little in from every lap
        let riv = |a: f32, step: f32, along: f32| {
            let d = (along / step).fract() - 0.5;
            ((a * 512.0).abs() < 3.0 && (d * step * 512.0).abs() < 3.0) as i32
        };
        let r1 = riv(pv - 0.045, 0.02, u);
        let r2 = riv(pu - 0.02, 0.04, v) + riv(pu - 0.98, 0.04, v);
        if r1 + r2 > 0 {
            c = mul(c, 1.15);
            h = 0.9;
        }
        // rust: streaks running down from the rivet row under each lap, fading down the plate,
        // stronger in some columns; and bare patches where the paint has flaked
        let streak = h2(col, course, 424) * fbm(u, v, 24, 2, 425);
        let run = (1.0 - (pv - 0.05).max(0.0) * 1.6).max(0.0) * streak;
        c = mix3(c, hx(0x7a4424), (run * 1.4).min(0.75));
        let flake = fbm(u + 0.2, v + 0.6, 8, 4, 426);
        if flake > 0.66 {
            c = mix3(c, mul(hx(0x6a3a1e), 0.8 + 0.3 * g), ((flake - 0.66) * 7.0).min(0.9));
            h -= 0.1;
        }
        (c, h + 0.08 * g)
    });
    out(&im, 3.0, true, 0.75)
}

/// A cooling tower's shell (`T_TOWER`, 8 m a repeat): pale concrete cast in lifts (a faint
/// line every metre and a third), weathered in vertical streaks where the rain runs down, darker
/// and greener in some, and blotched.
pub(crate) fn tower_tile() -> TexOut {
    let im = tile(512, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 431);
        let big = fbm(u, v, 3, 4, 432);
        let mut c = mul(mix3(hx(0x9e9b92), hx(0xb4b1a6), big), 0.92 + 0.1 * g);
        // the formwork's lifts: six to the repeat
        let lift = (v * 6.0).fract();
        let mut h = 0.5 + 0.1 * big;
        if lift < 0.008 {
            c = mul(c, 0.82);
            h = 0.3;
        }
        // each lift's panels a shade apart
        c = mul(c, 0.96 + 0.06 * h2((u * 24.0) as i32, (v * 6.0) as i32, 433));
        // rain streaks: thin vertical runs of grime, stronger in some columns, broken along
        // their length
        let col = (u * 160.0) as i32;
        let s = h2(col, 0, 434).powf(3.0) * vnoise(u * 160.0, v * 10.0, 160, 10, 435);
        let wide = fbm(u * 4.0 % 1.0, v, 4, 2, 436);
        c = mix3(c, hx(0x5c5e54), (s * 1.6 + (wide - 0.55).max(0.0) * 1.2).min(0.55));
        // algae: greenish where it stays damp
        let al = fbm(u + 0.4, v, 5, 3, 437);
        if al > 0.62 {
            c = mix3(c, hx(0x6a7058), ((al - 0.62) * 3.0).min(0.4));
        }
        (c, h + 0.05 * g)
    });
    out(&im, 2.0, true, 0.9)
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// The rubble, the gas holder and the cooling tower each repeat without a seam (but down the
    /// holder and the tower: a joint between courses, a lift line, is on the edge), and each has
    /// the relief its normal map is made from.
    #[test]
    fn the_works_surfaces_tile_without_a_seam() {
        for (n, o) in [("rubble", rubble_tile()), ("holder", holder_tile()), ("tower", tower_tile())] {
            let (a, b) = seams(&o);
            assert!(a < 1.6 && (b < 1.6 || n != "rubble"),"{n}: seams {a:.2} across, {b:.2} down");
            let nm = o.normal.as_ref().unwrap();
            assert!(nm.chunks(4).any(|p| p[0].abs_diff(128) > 10), "{n}: flat");
            assert!(spread(&o, (0.0, 0.0, 1.0, 1.0)) > 0.03, "{n}: one flat colour");
        }
        // the rubble is greener (moss) towards the foot of the wall than at its top
        let rub = rubble_tile();
        let (top, foot) = (mean(&rub, (0.0, 0.0, 1.0, 0.25)), mean(&rub, (0.0, 0.75, 1.0, 1.0)));
        assert!(foot[1] - foot[0] > top[1] - top[0], "no more moss low down: {:?} top, {:?} foot", top, foot);
    }
}
