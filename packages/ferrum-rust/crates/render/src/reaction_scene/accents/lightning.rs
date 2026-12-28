//! An opening lightning strike, two local forks and a fading storm glow.

use super::{Brush, RenderError};

// Each knot specifies x, y and the outer half-width. Forks start on their
// parent bolt. The longest sweeps lie across the bond, on the y axis.
type Knot = (f64, f64, f64);

const MAIN_STRIKE: &[&[Knot]] = &[
    // Long sweep above the bond, with forks on opposite sides of the bend.
    &[
        (0.015, 0.02, 0.063),
        (-0.13, -0.18, 0.056),
        (-0.035, -0.365, 0.050),
        (-0.265, -0.53, 0.040),
        (-0.16, -0.704, 0.033),
        (-0.35, -0.855, 0.017),
        (-0.23, -0.94, 0.0),
    ],
    &[
        (-0.035, -0.365, 0.034),
        (0.105, -0.48, 0.031),
        (0.072, -0.63, 0.020),
        (0.30, -0.78, 0.0),
    ],
    &[
        (-0.265, -0.53, 0.030),
        (-0.422, -0.551, 0.027),
        (-0.462, -0.692, 0.021),
        (-0.61, -0.728, 0.0),
    ],
    // Upper right shoulder.
    &[
        (0.038, 0.008, 0.052),
        (0.240, -0.130, 0.044),
        (0.185, -0.310, 0.039),
        (0.372, -0.410, 0.031),
        (0.422, -0.565, 0.021),
        (0.592, -0.647, 0.0),
    ],
    &[
        (0.372, -0.410, 0.026),
        (0.496, -0.351, 0.025),
        (0.657, -0.396, 0.017),
        (0.758, -0.515, 0.0),
    ],
    // Lower sweep opens wider, like a crooked Y.
    &[
        (-0.012, 0.035, 0.065),
        (0.170, 0.221, 0.056),
        (0.085, 0.404, 0.048),
        (0.359, 0.548, 0.036),
        (0.254, 0.709, 0.028),
        (0.396, 0.810, 0.017),
        (0.319, 0.899, 0.0),
    ],
    &[
        (0.085, 0.404, 0.038),
        (-0.082, 0.550, 0.035),
        (-0.015, 0.707, 0.027),
        (-0.235, 0.901, 0.0),
    ],
    &[
        (0.359, 0.548, 0.029),
        (0.515, 0.524, 0.027),
        (0.552, 0.646, 0.018),
        (0.690, 0.676, 0.0),
    ],
    // Steeper left shoulder and short side flash.
    &[
        (-0.045, 0.025, 0.054),
        (-0.235, 0.190, 0.048),
        (-0.202, 0.322, 0.039),
        (-0.453, 0.413, 0.033),
        (-0.400, 0.546, 0.023),
        (-0.565, 0.704, 0.0),
    ],
    &[
        (-0.453, 0.413, 0.027),
        (-0.570, 0.370, 0.021),
        (-0.690, 0.480, 0.017),
        (-0.790, 0.475, 0.0),
    ],
    &[
        (0.035, 0.04, 0.049),
        (0.212, 0.043, 0.041),
        (0.327, 0.158, 0.034),
        (0.465, 0.126, 0.032),
        (0.585, 0.239, 0.019),
        (0.766, 0.187, 0.0),
    ],
    &[
        (0.465, 0.126, 0.024),
        (0.576, 0.057, 0.019),
        (0.719, 0.068, 0.013),
        (0.845, -0.024, 0.0),
    ],
];

const UPPER_RESTRIKE: &[&[Knot]] = &[
    &[
        (-0.034, -0.043, 0.037),
        (-0.122, -0.216, 0.040),
        (0.013, -0.353, 0.037),
        (-0.118, -0.494, 0.029),
        (0.071, -0.637, 0.028),
        (0.036, -0.790, 0.016),
        (0.193, -0.930, 0.0),
    ],
    &[
        (-0.118, -0.494, 0.027),
        (-0.288, -0.549, 0.020),
        (-0.337, -0.727, 0.016),
        (-0.473, -0.816, 0.0),
    ],
    &[
        (0.071, -0.637, 0.025),
        (0.234, -0.661, 0.020),
        (0.297, -0.788, 0.011),
        (0.493, -0.811, 0.0),
    ],
];

const LOWER_RESTRIKE: &[&[Knot]] = &[
    &[
        (0.052, 0.048, 0.037),
        (0.092, 0.247, 0.036),
        (0.280, 0.367, 0.033),
        (0.158, 0.508, 0.031),
        (0.364, 0.676, 0.025),
        (0.265, 0.818, 0.015),
        (0.434, 0.863, 0.0),
    ],
    &[
        (0.158, 0.508, 0.025),
        (-0.046, 0.582, 0.020),
        (-0.047, 0.730, 0.014),
        (-0.230, 0.850, 0.0),
    ],
    &[
        (0.364, 0.676, 0.022),
        (0.488, 0.662, 0.017),
        (0.547, 0.743, 0.010),
        (0.654, 0.702, 0.0),
    ],
];

const STORM: &[(f64, f64)] = &[
    (-0.51, -0.23),
    (-0.48, -0.34),
    (-0.38, -0.43),
    (-0.39, -0.57),
    (-0.33, -0.68),
    (-0.21, -0.73),
    (-0.17, -0.84),
    (-0.055, -0.865),
    (0.057, -0.802),
    (0.115, -0.69),
    (0.268, -0.721),
    (0.385, -0.634),
    (0.414, -0.513),
    (0.552, -0.449),
    (0.619, -0.313),
    (0.582, -0.183),
    (0.644, -0.059),
    (0.634, 0.092),
    (0.569, 0.185),
    (0.607, 0.333),
    (0.513, 0.442),
    (0.388, 0.471),
    (0.412, 0.602),
    (0.329, 0.728),
    (0.202, 0.762),
    (0.097, 0.848),
    (-0.018, 0.822),
    (-0.101, 0.724),
    (-0.244, 0.738),
    (-0.358, 0.664),
    (-0.389, 0.521),
    (-0.524, 0.501),
    (-0.613, 0.375),
    (-0.575, 0.225),
    (-0.656, 0.116),
    (-0.646, -0.033),
    (-0.562, -0.115),
];

const FLARE: &[(f64, f64)] = &[
    (-0.285, -0.097),
    (-0.093, -0.098),
    (-0.148, -0.284),
    (0.003, -0.150),
    (0.123, -0.316),
    (0.103, -0.095),
    (0.331, -0.078),
    (0.138, 0.049),
    (0.244, 0.215),
    (0.070, 0.151),
    (0.029, 0.344),
    (-0.071, 0.130),
    (-0.222, 0.179),
    (-0.144, 0.019),
];

impl Brush<'_> {
    /// Lower lightning at normalized time `t`, with the break at zero.
    pub(super) fn lightning(&mut self, t: f64, intensity: f64) -> Result<(), RenderError> {
        if t == 1.0 || intensity == 0.0 {
            return Ok(());
        }

        let strength = 0.68 + 0.32 * intensity;
        let afterglow = strength * (1.0 - t).powi(2);
        let cloud_scale = (1.0 - t) * (1.0 + 0.34 * t);
        for (width, color) in [
            (1.0, [233, 238, 255]),
            (0.84, [215, 226, 255]),
            (0.68, [197, 212, 255]),
            (0.48, [181, 202, 255]),
            (0.30, [211, 245, 255]),
        ] {
            self.polygon(&self.tint(color, afterglow), width * cloud_scale, STORM)?;
        }

        // The full silhouette hits immediately. Its tips travel a little farther
        // while the channel thins, then each restrike uses a different route.
        let channel = (1.0 - t / 0.58).max(0.0).powf(1.5);
        let reach = 1.0 + 0.025 * pulse(t, 0.0, 0.24) - 0.12 * t;
        self.lightning_bolts(MAIN_STRIKE, reach, channel * strength)?;
        for (start, duration, peak, paths) in [
            (0.16, 0.32, 0.86, UPPER_RESTRIKE),
            (0.38, 0.34, 0.69, LOWER_RESTRIKE),
        ] {
            let energy = pulse(t, start, duration);
            self.lightning_bolts(paths, 0.81 + 0.15 * energy, energy * peak * strength)?;
        }

        let core_scale = (1.0 - t).powi(2);
        for (width, color) in [
            (1.0, [142, 145, 255]),
            (0.74, [105, 232, 255]),
            (0.49, [255, 255, 255]),
        ] {
            self.polygon(&self.tint(color, afterglow), width * core_scale, FLARE)?;
        }
        Ok(())
    }

    fn lightning_bolts(
        &mut self,
        paths: &[&[Knot]],
        reach: f64,
        energy: f64,
    ) -> Result<(), RenderError> {
        if energy == 0.0 {
            return Ok(());
        }

        // Paint each layer across the whole fork so the junctions stay bright.
        let thickness = energy.sqrt();
        for (width, color) in [
            (1.0, [140, 112, 245]),
            (0.77, [62, 151, 255]),
            (0.54, [109, 234, 255]),
            (0.31, [255, 255, 255]),
        ] {
            let color = self.tint(color, energy);
            for path in paths {
                self.polygon(&color, reach, &bolt_outline(path, width * thickness))?;
            }
        }
        Ok(())
    }
}

fn bolt_outline(path: &[Knot], width: f64) -> Vec<(f64, f64)> {
    let normals: Vec<_> = path
        .windows(2)
        .map(|points| {
            let dx = points[1].0 - points[0].0;
            let dy = points[1].1 - points[0].1;
            let length = dx.hypot(dy);
            (-dy / length, dx / length)
        })
        .collect();
    let point_count = path.len() * 2;
    let mut outline = vec![(0.0, 0.0); point_count];
    for (index, &(x, y, half_width)) in path.iter().enumerate() {
        let (before_x, before_y) = normals[index.saturating_sub(1)];
        let (after_x, after_y) = normals[index.min(normals.len() - 1)];
        // Limit the join so a tight reversal never produces a long spike.
        let join = (1.0 + before_x * after_x + before_y * after_y).max(0.85);
        let offset = width * half_width / join;
        let nx = (before_x + after_x) * offset;
        let ny = (before_y + after_y) * offset;
        outline[index] = (x + nx, y + ny);
        outline[point_count - index - 1] = (x - nx, y - ny);
    }
    outline
}

fn pulse(t: f64, start: f64, duration: f64) -> f64 {
    let phase = ((t - start) / duration).clamp(0.0, 1.0);
    4.0 * phase * (1.0 - phase)
}
