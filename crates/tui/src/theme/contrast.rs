//! WCAG 2 contrast ratio of two sRGB colours, and the shared contrast targets of the themes.

/// Minimum WCAG 2 AA contrast ratio for normal text.
pub(super) const MIN_TEXT_CONTRAST: f32 = 4.5;
/// Minimum WCAG 2 AAA contrast ratio for high-contrast, low-vision and fixed card faces.
pub(super) const MIN_HIGH_CONTRAST: f32 = 7.0;
/// Minimum WCAG 2 non-text contrast ratio for graphics, marks and field edges.
pub(super) const MIN_GRAPHIC_CONTRAST: f32 = 3.0;

pub(super) const SRGB_LINEAR_SLOPE: f32 = 12.92;
pub(super) const SRGB_GAMMA_OFFSET: f32 = 0.055;
pub(super) const SRGB_GAMMA_SCALE: f32 = 1.055;
pub(super) const SRGB_GAMMA: f32 = 2.4;
const SRGB_LINEAR_THRESHOLD: f32 = 0.04045;

pub(super) const LUMA_RED: f32 = 0.2126;
pub(super) const LUMA_GREEN: f32 = 0.7152;
pub(super) const LUMA_BLUE: f32 = 0.0722;
const CONTRAST_OFFSET: f32 = 0.05;

/// Converts an sRGB byte `0..=255` to linear light `0.0..=1.0`.
pub(super) fn srgb_to_linear(c: u8) -> f32 {
    let s = f32::from(c) / 255.0;
    if s <= SRGB_LINEAR_THRESHOLD {
        s / SRGB_LINEAR_SLOPE
    } else {
        ((s + SRGB_GAMMA_OFFSET) / SRGB_GAMMA_SCALE).powf(SRGB_GAMMA)
    }
}

pub(super) fn relative_luminance(rgb: [u8; 3]) -> f32 {
    let r = srgb_to_linear(rgb[0]);
    let g = srgb_to_linear(rgb[1]);
    let b = srgb_to_linear(rgb[2]);
    LUMA_RED * r + LUMA_GREEN * g + LUMA_BLUE * b
}

pub(super) fn contrast_from_luminance(a: f32, b: f32) -> f32 {
    let (lighter, darker) = if a >= b { (a, b) } else { (b, a) };
    (lighter + CONTRAST_OFFSET) / (darker + CONTRAST_OFFSET)
}

/// Computes the WCAG 2 contrast ratio between two sRGB colors.
///
/// Returns a value in the range `1.0..=21.0`. The result is symmetric with
/// respect to the argument order.
#[must_use]
pub fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f32 {
    contrast_from_luminance(relative_luminance(a), relative_luminance(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_black_on_white() {
        let black = [0, 0, 0];
        let white = [255, 255, 255];
        let ratio = contrast_ratio(black, white);
        assert!((ratio - 21.0).abs() <= 0.01);
    }

    #[test]
    fn test_identical_colors() {
        let white = [255, 255, 255];
        let black = [0, 0, 0];
        let gray = [128, 128, 128];
        let color = [42, 100, 200];
        assert_eq!(contrast_ratio(white, white), 1.0);
        assert_eq!(contrast_ratio(black, black), 1.0);
        assert_eq!(contrast_ratio(gray, gray), 1.0);
        assert_eq!(contrast_ratio(color, color), 1.0);
    }

    #[test]
    fn test_symmetry() {
        let c1 = [12, 85, 200];
        let c2 = [220, 180, 50];
        assert_eq!(contrast_ratio(c1, c2), contrast_ratio(c2, c1));
    }

    #[test]
    fn test_card_mid_gray_on_white() {
        let mid_gray = [119, 119, 119];
        let white = [255, 255, 255];
        let ratio = contrast_ratio(mid_gray, white);
        assert!((ratio - 4.48).abs() <= 0.01);
    }
}
