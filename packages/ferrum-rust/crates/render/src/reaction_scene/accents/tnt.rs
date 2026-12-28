//! Draw an asymmetric fireball and its receding shock and smoke in bond-local coordinates.

use std::f64::consts::PI;

use super::{Brush, RenderError};

type Point = (f64, f64);

// Vermilion is the darkest fill. It keeps more than 5.5:1 contrast with black ink.
const VERMILION: [u8; 3] = [225, 96, 57];
const ORANGE: [u8; 3] = [255, 146, 52];
const GOLD: [u8; 3] = [255, 200, 65];
const YELLOW: [u8; 3] = [255, 232, 111];
const WHITE_HOT: [u8; 3] = [255, 251, 216];

const BURST: [Point; 24] = [
    (-0.94, -0.19),
    (-0.54, -0.29),
    (-0.64, -0.62),
    (-0.28, -0.47),
    (-0.30, -0.83),
    (-0.04, -0.54),
    (0.17, -0.93),
    (0.23, -0.57),
    (0.62, -0.72),
    (0.51, -0.34),
    (0.94, -0.33),
    (0.62, -0.08),
    (0.89, 0.13),
    (0.56, 0.19),
    (0.66, 0.58),
    (0.37, 0.47),
    (0.36, 0.90),
    (0.10, 0.59),
    (-0.10, 0.74),
    (-0.22, 0.48),
    (-0.64, 0.66),
    (-0.51, 0.31),
    (-0.91, 0.28),
    (-0.64, 0.06),
];

const CORE: [Point; 17] = [
    (-0.54, -0.07),
    (-0.31, -0.16),
    (-0.32, -0.43),
    (-0.12, -0.29),
    (0.02, -0.47),
    (0.15, -0.29),
    (0.40, -0.43),
    (0.34, -0.18),
    (0.58, -0.11),
    (0.36, 0.03),
    (0.45, 0.28),
    (0.22, 0.24),
    (0.13, 0.47),
    (-0.04, 0.28),
    (-0.34, 0.36),
    (-0.25, 0.16),
    (-0.49, 0.14),
];

// The control points trace unequal lobes so the smoke reads as a billow.
const PUFF: [Point; 21] = [
    (-0.97, 0.13),
    (-0.87, -0.21),
    (-0.61, -0.35),
    (-0.53, -0.61),
    (-0.29, -0.83),
    (-0.01, -0.83),
    (0.20, -0.64),
    (0.24, -0.50),
    (0.49, -0.65),
    (0.72, -0.56),
    (0.80, -0.29),
    (0.98, -0.09),
    (0.98, 0.21),
    (0.78, 0.44),
    (0.51, 0.48),
    (0.42, 0.68),
    (0.16, 0.84),
    (-0.14, 0.77),
    (-0.34, 0.53),
    (-0.61, 0.57),
    (-0.86, 0.43),
];

impl Brush<'_> {
    pub(super) fn tnt(&mut self, t: f64, intensity: f64) -> Result<(), RenderError> {
        if t >= 1.0 {
            return Ok(());
        }
        let strength = 0.58 + 0.42 * intensity;
        self.tnt_ring(t, strength)?;
        self.tnt_streaks(t, strength)?;
        self.tnt_smoke(t, strength)?;
        self.tnt_fireball(t, strength)?;
        self.tnt_shards(t, strength)
    }

    fn tnt_ring(&mut self, t: f64, strength: f64) -> Result<(), RenderError> {
        let remaining = 1.0 - t / 0.68;
        if remaining <= 0.0 {
            return Ok(());
        }
        let time = 1.0 - remaining;
        let radius = 0.96 - 0.38 * remaining.powi(3);
        let color = self.tint(ORANGE, strength * 0.84 * remaining.powi(2));
        let glint = self.tint(YELLOW, strength * 0.96 * remaining.powi(2));
        const SEGMENTS: usize = 12;
        for (start, span, weight) in [
            (-3.03, 0.78, 0.72),
            (-1.91, 0.76, 1.07),
            (-0.88, 0.80, 0.88),
            (0.23, 0.37, 0.60),
            (0.87, 0.92, 1.0),
            (2.18, 0.57, 0.82),
        ] {
            let mut outline = [(0.0, 0.0); 2 * (SEGMENTS + 1)];
            let mut rim = outline;
            for i in 0..=SEGMENTS {
                let u = i as f64 / SEGMENTS as f64;
                let angle = start + 0.22 * time + (span + 0.15 * time) * u;
                let (sin, cos) = angle.sin_cos();
                let shape = rotate((cos, 0.76 * sin), -0.29);
                let width = 0.058 * weight * remaining * (PI * u).sin();
                outline[i] = scale(shape, radius);
                outline[2 * SEGMENTS + 1 - i] = scale(shape, radius - width);
                rim[i] = scale(shape, radius - 0.53 * width);
                rim[2 * SEGMENTS + 1 - i] = scale(shape, radius - width);
            }
            self.polygon(&color, 1.0, &outline)?;
            self.polygon(&glint, 1.0, &rim)?;
        }
        Ok(())
    }

    fn tnt_streaks(&mut self, t: f64, strength: f64) -> Result<(), RenderError> {
        let remaining = 1.0 - t / 0.38;
        if remaining <= 0.0 {
            return Ok(());
        }
        let red = self.tint(VERMILION, strength * remaining.sqrt());
        let orange = self.tint(ORANGE, strength * remaining.sqrt());
        for (angle, reach, length, width, color) in [
            (-2.83, 0.95, 0.31, 0.033, &red),
            (-2.19, 0.82, 0.16, 0.025, &orange),
            (-1.72, 0.97, 0.37, 0.040, &orange),
            (-1.02, 0.94, 0.21, 0.028, &red),
            (-0.48, 0.97, 0.33, 0.034, &orange),
            (0.38, 0.92, 0.20, 0.024, &red),
            (0.89, 0.98, 0.34, 0.041, &orange),
            (1.45, 0.98, 0.19, 0.028, &red),
            (1.97, 0.93, 0.36, 0.033, &orange),
            (2.59, 0.97, 0.26, 0.034, &red),
        ] {
            let tip = reach - 0.06 * remaining.powi(2);
            let tail = tip - length * remaining.sqrt();
            let width = width * remaining;
            let points = [
                (tail, 0.0),
                (tail + 0.055 * remaining, -width),
                (tip, -0.016),
                (tip - 0.10 * remaining, width * 0.18),
                (tail + 0.078 * remaining, width),
            ];
            self.detail_polygon(color, 1.0, &points.map(|point| rotate(point, angle)))?;
        }
        Ok(())
    }

    fn tnt_fireball(&mut self, t: f64, strength: f64) -> Result<(), RenderError> {
        let time = t / 0.53;
        if time >= 1.0 {
            return Ok(());
        }
        let heat = strength * (1.0 - time).powf(1.32);
        let collapse = 1.0 - smoothstep((time - 0.62) / 0.38);
        let contraction = (1.0 - 0.53 * time) * collapse;
        let red = self.tint(VERMILION, heat);
        let orange = self.tint(ORANGE, heat);
        let gold = self.tint(GOLD, heat);
        let light = self.tint(YELLOW, heat);
        self.polygon(&red, contraction, &BURST)?;
        self.polygon(&orange, contraction * 0.91, &BURST)?;

        let spread = 1.0 + 0.26 * time;
        let bloom = (1.0 + 0.24 * (PI * time).sin() - 0.49 * time.powi(2)) * collapse;
        for (center, radii, angle, facing) in [
            ((0.33, 0.15), (0.34, 0.31), 0.53, &orange),
            ((-0.35, 0.14), (0.32, 0.23), 0.91, &gold),
            ((-0.31, -0.27), (0.29, 0.25), -0.21, &orange),
            ((0.08, 0.29), (0.38, 0.27), 0.11, &gold),
            ((0.21, -0.27), (0.37, 0.29), -0.49, &gold),
        ] {
            let center = scale(center, spread);
            let radii = scale(radii, bloom);
            let angle = angle + 0.26 * time;
            self.polygon(&red, 1.0, &puff(center, radii, angle))?;
            self.polygon(
                facing,
                1.0,
                &puff(
                    add(center, scale((-0.024, -0.032), bloom)),
                    scale(radii, 0.86),
                    angle,
                ),
            )?;
            self.polygon(
                &light,
                1.0,
                &puff(
                    add(center, scale((-0.092, -0.088), bloom)),
                    scale(radii, 0.43),
                    angle,
                ),
            )?;
        }

        let flare = (1.0 - time).powi(2);
        self.polygon(&light, 1.0, &CORE.map(|p| scale(p, 1.10 * flare)))?;
        self.polygon(
            &self.tint(WHITE_HOT, heat),
            1.0,
            &CORE.map(|p| {
                // The bright side points back into the bond gap as the fire rolls outward.
                scale(add(rotate(p, -0.28), (-0.05, -0.035)), 0.82 * flare)
            }),
        )
    }

    fn tnt_smoke(&mut self, t: f64, strength: f64) -> Result<(), RenderError> {
        for (start, center, drift, radii, angle) in [
            (0.06, (-0.28, -0.19), (-0.30, -0.35), (0.30, 0.24), 0.37),
            (0.13, (0.13, -0.28), (0.20, -0.42), (0.32, 0.21), -0.32),
            (0.11, (0.33, 0.11), (0.38, 0.05), (0.22, 0.29), 0.77),
            (0.20, (-0.12, 0.32), (-0.17, 0.39), (0.25, 0.20), -0.44),
            (0.29, (0.20, 0.14), (0.30, -0.26), (0.21, 0.17), 0.28),
        ] {
            let time = (t - start) / (1.0 - start);
            if time <= 0.0 {
                continue;
            }
            let travel = 1.0 - (1.0 - time).powi(2);
            let entry = smoothstep(time / 0.27);
            let disperse = smoothstep((time - 0.38) / 0.62);
            let ink = strength * entry * (1.0 - time).powf(1.13);
            let rim = self.tint([151, 140, 158], ink);
            let side = self.tint([198, 175, 180], ink);
            let face = self.tint([235, 216, 207], ink);

            let center = add(center, scale(drift, travel));
            let radii = scale(radii, entry * (1.0 + 0.10 * travel) * (1.0 - disperse));
            let angle = angle + 0.61 * travel;
            self.polygon(&rim, 1.0, &puff(center, radii, angle))?;
            self.polygon(&side, 1.0, &puff(center, scale(radii, 0.87), angle))?;
            self.polygon(
                &face,
                1.0,
                &puff(
                    add(center, (-0.18 * radii.0, -0.19 * radii.1)),
                    (0.67 * radii.0, 0.64 * radii.1),
                    angle - 0.16,
                ),
            )?;
        }
        Ok(())
    }

    fn tnt_shards(&mut self, t: f64, strength: f64) -> Result<(), RenderError> {
        let time = t / 0.71;
        if time >= 1.0 {
            return Ok(());
        }
        let travel = 1.0 - (1.0 - time).powi(2);
        let size = (1.0 - time).sqrt();
        let red = self.tint(VERMILION, strength * (1.0 - time));
        let orange = self.tint(ORANGE, strength * (1.0 - time));
        for (heading, start, reach, length, turn, color) in [
            (-2.98, 0.57, 0.88, 0.15, -2.1_f64, &red),
            (-2.30, 0.55, 0.89, 0.13, 3.0, &orange),
            (-1.48, 0.61, 0.87, 0.14, -3.5, &red),
            (-0.73, 0.60, 0.91, 0.11, 2.6, &orange),
            (0.04, 0.66, 0.91, 0.15, -2.9, &red),
            (0.76, 0.62, 0.87, 0.16, 3.4, &orange),
            (1.63, 0.66, 0.84, 0.11, -2.3, &red),
            (2.41, 0.61, 0.89, 0.14, 2.1, &orange),
        ] {
            let radius = start + (reach - start) * travel;
            let curve = 0.075 * turn.signum() * (PI * 0.83 * time).sin();
            let center = rotate((radius, curve), heading);
            let angle = heading + turn * time;
            let place = |point| add(center, rotate(scale(point, length * size), angle));
            let chip = [(-0.54, 0.10), (-0.29, -0.24), (0.54, -0.15), (0.11, 0.20)];
            self.detail_polygon(color, 1.0, &chip.map(place))?;
        }
        Ok(())
    }
}

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn scale((x, y): Point, size: f64) -> Point {
    (size * x, size * y)
}

fn add(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

fn rotate((x, y): Point, angle: f64) -> Point {
    let (sin, cos) = angle.sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

fn puff(center: Point, radii: Point, angle: f64) -> [Point; PUFF.len() * 4] {
    // A closed Catmull-Rom spline rounds the lobes without requiring stroked paths.
    let (sin, cos) = angle.sin_cos();
    std::array::from_fn(|index| {
        let i = index / 4;
        let t = (index % 4) as f64 / 4.0;
        let a = PUFF[(i + PUFF.len() - 1) % PUFF.len()];
        let b = PUFF[i];
        let c = PUFF[(i + 1) % PUFF.len()];
        let d = PUFF[(i + 2) % PUFF.len()];
        let coordinate = |a: f64, b: f64, c: f64, d: f64| {
            b + 0.5
                * t
                * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        };
        let x = radii.0 * coordinate(a.0, b.0, c.0, d.0);
        let y = radii.1 * coordinate(a.1, b.1, c.1, d.1);
        add(center, (x * cos - y * sin, x * sin + y * cos))
    })
}
