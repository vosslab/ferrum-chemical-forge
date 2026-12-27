use std::ops::Range;

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

pub(super) fn decode_svg(bytes: &[u8], dimensions: (u32, u32), magnification: u16) -> Pixmap {
    let text = std::str::from_utf8(bytes).expect("SVG is UTF-8");
    assert!(text.contains("<path"), "SVG carries vector outlines");
    assert!(
        !text.contains("<text") && !text.contains("<image"),
        "SVG outline geometry should render without a font or embedded raster"
    );
    assert!(
        !["NaN", "Infinity", "-inf"]
            .iter()
            .any(|word| text.contains(word)),
        "SVG geometry must be finite"
    );
    let tree = Tree::from_data(bytes, &Options::default(), &Resolvers::default())
        .expect("independent SVG parser accepts the artifact");
    assert_eq!(tree.size().to_int_size().dimensions(), dimensions);
    let factor = u32::from(magnification);
    let mut pixmap = Pixmap::new(dimensions.0 * factor, dimensions.1 * factor)
        .expect("test pixmap dimensions fit");
    let scale = f32::from(magnification);
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap
}

pub(super) type Pixel = [u8; 4];

/// Opaque foreground chemistry, excluding colored overlays and faint antialiasing.
pub(super) fn is_dark(pixel: Pixel) -> bool {
    pixel[3] >= 250
        && pixel[..3].iter().all(|&channel| channel <= 120)
        && pixel[0].abs_diff(pixel[2]) <= 12
}

/// Return the black-ink coverage represented by one antialiased RGBA pixel.
///
/// Reaction fixtures use an opaque white canvas and neutral dark chemistry ink.
/// The darkest RGB channel therefore gives a stable subpixel coverage estimate
/// without making the measurement depend on one rasterizer's threshold.
fn dark_ink_coverage([red, green, blue, alpha]: Pixel) -> f64 {
    let darkness = 1.0 - f64::from(red.max(green).max(blue)) / 255.0;
    darkness * f64::from(alpha) / 255.0
}

const VISIBLE_COLUMN_COVERAGE: f64 = 0.08;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bounds {
    pub(super) left: u32,
    pub(super) top: u32,
    pub(super) right: u32,
    pub(super) bottom: u32,
}

impl Bounds {
    pub(super) fn height(self) -> u32 {
        self.bottom - self.top
    }

    pub(super) fn translate(self, dx: u32, dy: u32) -> Self {
        Self {
            left: self.left + dx,
            top: self.top + dy,
            right: self.right + dx,
            bottom: self.bottom + dy,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pixels<'a> {
    data: &'a [u8],
    width: u32,
    height: u32,
}

impl<'a> Pixels<'a> {
    pub(super) fn new(data: &'a [u8], (width, height): (u32, u32)) -> Self {
        assert_eq!(data.len(), width as usize * height as usize * 4);
        Self {
            data,
            width,
            height,
        }
    }

    pub(super) fn get(self, x: u32, y: u32) -> Pixel {
        assert!(x < self.width && y < self.height);
        let index = (y as usize * self.width as usize + x as usize) * 4;
        self.data[index..index + 4].try_into().expect("RGBA pixel")
    }

    pub(super) fn count(
        self,
        columns: Range<u32>,
        rows: Range<u32>,
        matches: impl Fn(Pixel) -> bool,
    ) -> usize {
        rows.flat_map(|y| columns.clone().map(move |x| self.get(x, y)))
            .filter(|&pixel| matches(pixel))
            .count()
    }

    /// Recover separate glyphs and horizontal bonds from blank columns in a fixed row.
    pub(super) fn horizontal_ink(self, rows: Range<u32>) -> Vec<Bounds> {
        let mut components = Vec::new();
        let mut current: Option<Bounds> = None;
        for x in 0..self.width {
            let mut ink_rows = rows.clone().filter(|&y| is_dark(self.get(x, y)));
            if let Some(top) = ink_rows.next() {
                let bottom = ink_rows.next_back().unwrap_or(top) + 1;
                let component = current.get_or_insert(Bounds {
                    left: x,
                    top,
                    right: x + 1,
                    bottom,
                });
                component.top = component.top.min(top);
                component.bottom = component.bottom.max(bottom);
                component.right = x + 1;
            } else if let Some(component) = current.take() {
                components.push(component);
            }
        }
        components.extend(current);
        components
    }

    /// Recover horizontal components from visible antialiased ink, not only dark cores.
    pub(super) fn horizontal_visible_ink(self, rows: Range<u32>) -> Vec<Bounds> {
        let mut components = Vec::new();
        let mut current: Option<Bounds> = None;
        for x in 0..self.width {
            let mut ink_rows = rows
                .clone()
                .filter(|&y| dark_ink_coverage(self.get(x, y)) > 0.0);
            let coverage = rows
                .clone()
                .map(|y| dark_ink_coverage(self.get(x, y)))
                .sum::<f64>();
            if coverage >= VISIBLE_COLUMN_COVERAGE {
                let top = ink_rows.next().expect("visible column has visible ink");
                let bottom = ink_rows.next_back().unwrap_or(top) + 1;
                let component = current.get_or_insert(Bounds {
                    left: x,
                    top,
                    right: x + 1,
                    bottom,
                });
                component.top = component.top.min(top);
                component.bottom = component.bottom.max(bottom);
                component.right = x + 1;
            } else if let Some(component) = current.take() {
                components.push(component);
            }
        }
        components.extend(current);
        components
    }

    /// Return whether the corridor contains a genuinely blank antialiased column.
    pub(super) fn has_visible_blank_column(
        self,
        mut columns: Range<u32>,
        rows: Range<u32>,
    ) -> bool {
        columns.any(|x| {
            rows.clone()
                .map(|y| dark_ink_coverage(self.get(x, y)))
                .sum::<f64>()
                < VISIBLE_COLUMN_COVERAGE
        })
    }

    /// Return whether a 1x export preserves a fully empty dark-ink column.
    pub(super) fn has_dark_blank_column(self, mut columns: Range<u32>, rows: Range<u32>) -> bool {
        columns.any(|x| rows.clone().all(|y| !is_dark(self.get(x, y))))
    }

    /// Measure a horizontal line's thickness from antialias-weighted coverage.
    ///
    /// The middle three fifths excludes round caps and neighboring glyph edges.
    pub(super) fn horizontal_stroke_thickness(self, line: Bounds) -> f64 {
        let inset = (line.right - line.left) / 5;
        let columns = line.left + inset..line.right - inset;
        let rows = line.top.saturating_sub(2)..(line.bottom + 2).min(self.height);
        let mut widths = columns
            .map(|x| {
                rows.clone()
                    .map(|y| dark_ink_coverage(self.get(x, y)))
                    .sum::<f64>()
            })
            .collect::<Vec<_>>();
        widths.sort_by(f64::total_cmp);
        widths[widths.len() / 2]
    }

    /// Compare the interior ink to allow independent rasterizers to differ at edges.
    pub(super) fn assert_same_dark_geometry(self, other: Self) {
        assert_eq!((self.width, self.height), (other.width, other.height));
        let mut shared = 0;
        let mut union = 0;
        let (first_pixels, _) = self.data.as_chunks::<4>();
        let (second_pixels, _) = other.data.as_chunks::<4>();
        for (&first, &second) in first_pixels.iter().zip(second_pixels) {
            let first = is_dark(first);
            let second = is_dark(second);
            shared += usize::from(first && second);
            union += usize::from(first || second);
        }
        assert!(
            union > 0 && shared * 100 >= union * 90,
            "dark pixels shared {shared}/{union}"
        );
    }
}

pub(super) fn contrast(first: Pixel, second: Pixel) -> f64 {
    fn luminance(pixel: Pixel) -> f64 {
        let linear = pixel[..3].iter().map(|&channel| {
            let srgb = f64::from(channel) / 255.0;
            if srgb <= 0.04045 {
                srgb / 12.92
            } else {
                ((srgb + 0.055) / 1.055).powf(2.4)
            }
        });
        linear
            .zip([0.2126, 0.7152, 0.0722])
            .map(|(channel, weight)| channel * weight)
            .sum()
    }

    let [first, second] = [luminance(first), luminance(second)];
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}
