//! Project a rotating, tapered ribbon onto the forming bond's local axes.

use std::f64::consts::{PI, TAU};

use super::{Brush, RenderError};

impl Brush<'_> {
    pub(super) fn gather(&mut self, t: f64, intensity: f64) -> Result<(), RenderError> {
        if t == 0.0 || t == 1.0 || intensity == 0.0 {
            return Ok(());
        }
        // Keep the coil broad while it turns. Wind down to the centerline
        // just before contact, where the connected ink takes over.
        let collapse = ((t - 0.66) / 0.34).clamp(0.0, 1.0);
        let radius = 1.0 - collapse * collapse;
        let angle = TAU * (0.94 * t + 0.36 * t * t);
        let strength = intensity * (1.36 * t).min(1.0);
        // Native vector paint is opaque. Build the mist from nested bands
        // with a pale rim, a deep blue shadow and a bright ice core.
        const SEGMENTS: usize = 64;
        let mut outline = [(0.0, 0.0); 2 * (SEGMENTS + 1)];
        for (shift, orbit, width, color) in [
            (2.85, 0.27, 0.090, [163, 209, 255]),
            (2.85, 0.27, 0.026, [36, 108, 221]),
            (0.0, 0.32, 0.180, [179, 234, 255]),
            (0.0, 0.32, 0.127, [66, 179, 255]),
            (0.0, 0.32, 0.082, [7, 88, 214]),
            (0.0, 0.32, 0.043, [84, 222, 255]),
            (0.0, 0.32, 0.019, [255, 255, 255]),
            (-0.48, 0.39, 0.012, [76, 192, 255]),
            (0.38, 0.41, 0.009, [28, 128, 248]),
        ] {
            for i in 0..=SEGMENTS {
                let u = i as f64 / SEGMENTS as f64;
                let x = 2.0 * u - 1.0;
                let (height, depth) = (TAU * 1.55 * u - angle + shift).sin_cos();
                let taper = (1.0 - x * x).sqrt();
                // The near face looks thicker as it crosses the bond.
                let half = width * (0.72 + 0.28 * depth) * (t * 4.0).min(1.0);
                outline[i] = (x, radius * taper * (orbit * height + half));
                outline[2 * SEGMENTS + 1 - i] = (x, radius * taper * (orbit * height - half));
            }
            self.polygon(&self.tint(color, strength), 1.0, &outline)?;
        }

        // Fixed phase offsets let individual ice crystals follow the same
        // orbit from frame to frame, even when playback is scrubbed.
        let ice = self.tint([7, 140, 255], strength);
        for i in 0..16 {
            let phase = f64::from(i) * 2.4;
            let x = (f64::from(i) / 15.0 - 0.5) * 1.72 * (1.0 - 0.42 * t);
            let y = radius * 0.46 * (phase - angle).sin();
            let r = radius * (0.007 + 0.017 * (phase + PI * t).cos().powi(4));
            self.polygon(
                &ice,
                1.0,
                &[(x - r, y), (x, y - 1.8 * r), (x + r, y), (x, y + 1.8 * r)],
            )?;
        }
        Ok(())
    }

    pub(super) fn bright_gather(&mut self, t: f64, intensity: f64) -> Result<(), RenderError> {
        if t == 0.0 || t == 1.0 {
            return Ok(());
        }
        // Hold the broad coils through the approach, then pull them onto the
        // centerline as the rotation speeds up and the bond takes over.
        let collapse = ((t - 0.57) / 0.43).clamp(0.0, 1.0);
        let radius = 1.0 - collapse * collapse;
        let angle = TAU * (0.65 * t + 1.15 * t * t);
        let strength = intensity * (t * 5.0).min(1.0);

        const SEGMENTS: usize = 64;
        let mut ribbon = [(0.0, 0.0); 2 * (SEGMENTS + 1)];
        for (shift, orbit, width, color) in [
            (PI, 0.48, 0.105, [174, 198, 255]),
            (PI, 0.48, 0.046, [36, 108, 221]),
            (0.0, 0.52, 0.180, [123, 212, 255]),
            (0.0, 0.52, 0.116, [7, 104, 232]),
            (0.0, 0.52, 0.071, [84, 222, 255]),
            (0.0, 0.52, 0.030, [240, 253, 255]),
        ] {
            for i in 0..=SEGMENTS {
                let u = i as f64 / SEGMENTS as f64;
                let x = 2.0 * u - 1.0;
                let (height, depth) = (TAU * 1.8 * u - angle + shift).sin_cos();
                let taper = (1.0 - x * x).sqrt();
                let half = width * (0.75 + 0.25 * depth);
                ribbon[i] = (x, radius * taper * (orbit * height + half));
                ribbon[2 * SEGMENTS + 1 - i] = (x, radius * taper * (orbit * height - half));
            }
            self.polygon(&self.tint(color, strength), 1.0, &ribbon)?;
        }
        Ok(())
    }

    pub(super) fn bright_snap(&mut self, t: f64, intensity: f64) -> Result<(), RenderError> {
        // A single crossed flash shares the coil's palette and collapses toward
        // the contact point while the new molecular stroke stays visible.
        const GLINT: &[(f64, f64)] = &[
            (0.0, -1.0),
            (0.14, -0.26),
            (0.71, -0.42),
            (0.27, -0.10),
            (0.53, 0.0),
            (0.25, 0.13),
            (0.47, 0.42),
            (0.12, 0.26),
            (0.0, 1.0),
            (-0.14, 0.26),
            (-0.71, 0.42),
            (-0.27, 0.10),
            (-0.53, 0.0),
            (-0.25, -0.13),
            (-0.47, -0.42),
            (-0.12, -0.26),
        ];
        let size = (1.0 - t).powf(1.25);
        let strength = intensity * (1.0 - 0.75 * t);
        for (scale, color) in [
            (1.0, [177, 222, 255]),
            (0.83, [7, 104, 232]),
            (0.65, [84, 222, 255]),
            (0.40, [255, 255, 255]),
        ] {
            self.polygon(&self.tint(color, strength), size * scale, GLINT)?;
        }
        Ok(())
    }
}
