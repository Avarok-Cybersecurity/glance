//! Conversions from the CSS Color 4 colour functions to sRGB, using the conversion
//! definitions and matrices of CSS Color 4 §"Sample code for color conversions" (D65 for
//! sRGB, display-p3, a98-rgb, rec2020 and xyz-d65; D50 for lab/lch, prophoto-rgb and xyz-d50,
//! adapted with the Bradford matrix). OKLab uses its published LMS matrices. Results are
//! clipped per channel to the sRGB gamut.

use super::parse::args::Components;
use super::parse::{ColorParseError, Comp};
use super::rgba::Rgba;

pub(crate) type Mat = [[f64; 3]; 3];
type Result<T> = core::result::Result<T, ColorParseError>;

pub(crate) fn mul(m: &Mat, v: [f64; 3]) -> [f64; 3] {
    let row = |r: &[f64; 3]| r[0] * v[0] + r[1] * v[1] + r[2] * v[2];
    [row(&m[0]), row(&m[1]), row(&m[2])]
}

pub(crate) fn signed_pow(c: f64, e: f64) -> f64 {
    let p = libm::pow(c.abs(), e);
    if c < 0.0 { -p } else { p }
}

/// sRGB transfer function, linear to gamma-encoded (sign preserving).
fn srgb_encode(c: f64) -> f64 {
    if c.abs() <= 0.0031308 {
        12.92 * c
    } else {
        signed_pow(c, 1.0 / 2.4) * 1.055 - 0.055 * c.signum()
    }
}

/// sRGB transfer function, gamma-encoded to linear (sign preserving).
pub(crate) fn srgb_decode(c: f64) -> f64 {
    if c.abs() <= 0.04045 {
        c / 12.92
    } else {
        signed_pow((c.abs() + 0.055) / 1.055, 2.4) * c.signum()
    }
}

pub(crate) fn from_encoded(rgb: [f64; 3], alpha: f64) -> Rgba {
    Rgba::new(rgb[0] * 255.0, rgb[1] * 255.0, rgb[2] * 255.0, alpha)
}

/// Linear-light sRGB to a colour. Matrix products carry errors near 1e-16, which would turn a
/// neutral `color(display-p3 0.5 0.5 0.5)` into 127.4999… and so `#7f8080`; snapping the
/// encoded value to 1e-9 keeps exact inputs exact.
pub(crate) fn from_linear(lin: [f64; 3], alpha: f64) -> Rgba {
    let snap = |c: f64| libm::round(c * 1e9) / 1e9;
    from_encoded(lin.map(|c| snap(srgb_encode(c.clamp(0.0, 1.0)))), alpha)
}

const XYZ_D65_TO_LIN_SRGB: Mat = [
    [12831.0 / 3959.0, -329.0 / 214.0, -1974.0 / 3959.0],
    [
        -851781.0 / 878810.0,
        1648619.0 / 878810.0,
        36519.0 / 878810.0,
    ],
    [705.0 / 12673.0, -2585.0 / 12673.0, 705.0 / 667.0],
];
const D50_TO_D65: Mat = [
    [0.955473421488075, -0.02309845494876471, 0.06325924320057072],
    [
        -0.0283697093338637,
        1.0099953980813041,
        0.021041441191917323,
    ],
    [
        0.012314014864481998,
        -0.020507649298898964,
        1.330365926242124,
    ],
];
const D50_WHITE: [f64; 3] = [0.3457 / 0.3585, 1.0, (1.0 - 0.3457 - 0.3585) / 0.3585];

pub(crate) fn from_xyz_d65(xyz: [f64; 3], alpha: f64) -> Rgba {
    from_linear(mul(&XYZ_D65_TO_LIN_SRGB, xyz), alpha)
}

pub(crate) fn from_xyz_d50(xyz: [f64; 3], alpha: f64) -> Rgba {
    from_xyz_d65(mul(&D50_TO_D65, xyz), alpha)
}

pub(crate) fn three(args: &Components, full: [f64; 3]) -> Result<[f64; 3]> {
    let [a, b, c] = args.channels;
    Ok([a.scaled(full[0])?, b.scaled(full[1])?, c.scaled(full[2])?])
}

pub(crate) fn rgb(args: &Components) -> Result<Rgba> {
    let [r, g, b] = three(args, [255.0; 3])?;
    Ok(Rgba::new(r, g, b, args.alpha()?))
}

fn hue_rgb(h: f64, s: f64, l: f64) -> [f64; 3] {
    let f = |n: f64| {
        let k = (n + h / 30.0) % 12.0;
        let a = s * l.min(1.0 - l);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    [f(0.0), f(8.0), f(4.0)]
}

fn hue_degrees(c: Comp) -> Result<f64> {
    let h = c.hue()? % 360.0;
    Ok(if h < 0.0 { h + 360.0 } else { h })
}

pub(crate) fn hsl(args: &Components) -> Result<Rgba> {
    let [h, s, l] = args.channels;
    let (s, l) = (s.scaled(100.0)? / 100.0, l.scaled(100.0)? / 100.0);
    let rgb = hue_rgb(hue_degrees(h)?, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    Ok(from_encoded(rgb, args.alpha()?))
}

pub(crate) fn hwb(args: &Components) -> Result<Rgba> {
    let [h, w, b] = args.channels;
    let (w, b) = (w.scaled(100.0)? / 100.0, b.scaled(100.0)? / 100.0);
    if w + b >= 1.0 {
        let gray = w / (w + b);
        return Ok(from_encoded([gray; 3], args.alpha()?));
    }
    let base = hue_rgb(hue_degrees(h)?, 1.0, 0.5);
    Ok(from_encoded(
        base.map(|c| c * (1.0 - w - b) + w),
        args.alpha()?,
    ))
}

fn lab_to_xyz_d50(l: f64, a: f64, b: f64) -> [f64; 3] {
    const KAPPA: f64 = 24389.0 / 27.0;
    const EPSILON: f64 = 216.0 / 24389.0;
    let f1 = (l + 16.0) / 116.0;
    let f0 = a / 500.0 + f1;
    let f2 = f1 - b / 200.0;
    let cube_or_linear = |f: f64| {
        let f3 = f * f * f;
        if f3 > EPSILON {
            f3
        } else {
            (116.0 * f - 16.0) / KAPPA
        }
    };
    let y = if l > KAPPA * EPSILON {
        f1 * f1 * f1
    } else {
        l / KAPPA
    };
    let xyz = [cube_or_linear(f0), y, cube_or_linear(f2)];
    [xyz[0] * D50_WHITE[0], xyz[1], xyz[2] * D50_WHITE[2]]
}

fn polar(c: f64, h_deg: f64) -> (f64, f64) {
    let h = h_deg.to_radians();
    (c * libm::cos(h), c * libm::sin(h))
}

pub(crate) fn lab(args: &Components) -> Result<Rgba> {
    let [l, a, b] = three(args, [100.0, 125.0, 125.0])?;
    Ok(from_xyz_d50(lab_to_xyz_d50(l, a, b), args.alpha()?))
}

pub(crate) fn lch(args: &Components) -> Result<Rgba> {
    let [l, c, h] = args.channels;
    let (a, b) = polar(c.scaled(150.0)?.max(0.0), h.hue()?);
    Ok(from_xyz_d50(
        lab_to_xyz_d50(l.scaled(100.0)?, a, b),
        args.alpha()?,
    ))
}

fn oklab_to_linear_srgb(l: f64, a: f64, b: f64) -> [f64; 3] {
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.291485548 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    [
        4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3,
        -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3,
        -0.0041960863 * l3 - 0.7034186147 * m3 + 1.707614701 * s3,
    ]
}

pub(crate) fn oklab(args: &Components) -> Result<Rgba> {
    let [l, a, b] = three(args, [1.0, 0.4, 0.4])?;
    Ok(from_linear(oklab_to_linear_srgb(l, a, b), args.alpha()?))
}

pub(crate) fn oklch(args: &Components) -> Result<Rgba> {
    let [l, c, h] = args.channels;
    let (a, b) = polar(c.scaled(0.4)?.max(0.0), h.hue()?);
    Ok(from_linear(
        oklab_to_linear_srgb(l.scaled(1.0)?, a, b),
        args.alpha()?,
    ))
}
