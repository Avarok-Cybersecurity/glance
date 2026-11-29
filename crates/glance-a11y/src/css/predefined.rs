//! `color(<space> …)` with the CSS Color 4 predefined spaces: srgb, srgb-linear,
//! display-p3, a98-rgb, prophoto-rgb, rec2020, xyz, xyz-d65, xyz-d50.

use super::parse::ColorParseError;
use super::parse::args::Components;
use super::rgba::Rgba;
use super::spaces::{
    Mat, from_encoded, from_linear, from_xyz_d50, from_xyz_d65, mul, signed_pow, srgb_decode, three,
};

const LIN_P3_TO_XYZ: Mat = [
    [
        608311.0 / 1250200.0,
        189793.0 / 714400.0,
        198249.0 / 1000160.0,
    ],
    [
        35783.0 / 156275.0,
        247089.0 / 357200.0,
        198249.0 / 2500400.0,
    ],
    [0.0, 32229.0 / 714400.0, 5220557.0 / 5000800.0],
];
const LIN_A98_TO_XYZ: Mat = [
    [
        573536.0 / 994567.0,
        263643.0 / 1420810.0,
        187206.0 / 994567.0,
    ],
    [
        591459.0 / 1989134.0,
        6239551.0 / 9945670.0,
        374412.0 / 4972835.0,
    ],
    [
        53769.0 / 1989134.0,
        351524.0 / 4972835.0,
        4929758.0 / 4972835.0,
    ],
];
const LIN_PROPHOTO_TO_XYZ_D50: Mat = [
    [0.7977666449006423, 0.13518129740053308, 0.0313477341283922],
    [0.2880748288194013, 0.711835234241873, 0.00008993693872564],
    [0.0, 0.0, 0.8251046025104602],
];
const LIN_REC2020_TO_XYZ: Mat = [
    [
        63426534.0 / 99577255.0,
        20160776.0 / 139408157.0,
        47086771.0 / 278816314.0,
    ],
    [
        26158966.0 / 99577255.0,
        472592308.0 / 697040785.0,
        8267143.0 / 139408157.0,
    ],
    [0.0, 19567812.0 / 697040785.0, 295819943.0 / 278816314.0],
];

/// `color(<space> c1 c2 c3 [/ alpha])`; percentages are fractions of 1.
pub(crate) fn color_function(space: &str, args: &Components) -> Result<Rgba, ColorParseError> {
    let v = three(args, [1.0; 3])?;
    let alpha = args.alpha()?;
    let is = |n: &str| space.eq_ignore_ascii_case(n);
    let decode_with = |f: fn(f64) -> f64| v.map(f);
    Ok(if is("srgb") {
        from_encoded(v.map(|c| c.clamp(0.0, 1.0)), alpha)
    } else if is("srgb-linear") {
        from_linear(v, alpha)
    } else if is("display-p3") {
        from_xyz_d65(mul(&LIN_P3_TO_XYZ, decode_with(srgb_decode)), alpha)
    } else if is("a98-rgb") {
        let lin = v.map(|c| signed_pow(c, 563.0 / 256.0));
        from_xyz_d65(mul(&LIN_A98_TO_XYZ, lin), alpha)
    } else if is("prophoto-rgb") {
        let lin = v.map(|c| {
            if c.abs() <= 16.0 / 512.0 {
                c / 16.0
            } else {
                signed_pow(c, 1.8)
            }
        });
        from_xyz_d50(mul(&LIN_PROPHOTO_TO_XYZ_D50, lin), alpha)
    } else if is("rec2020") {
        from_xyz_d65(mul(&LIN_REC2020_TO_XYZ, decode_with(rec2020_decode)), alpha)
    } else if is("xyz") || is("xyz-d65") {
        from_xyz_d65(v, alpha)
    } else if is("xyz-d50") {
        from_xyz_d50(v, alpha)
    } else {
        return Err(ColorParseError::UnknownColorSpace);
    })
}

fn rec2020_decode(c: f64) -> f64 {
    const ALPHA: f64 = 1.09929682680944;
    const BETA: f64 = 0.018053968510807;
    if c.abs() < BETA * 4.5 {
        c / 4.5
    } else {
        signed_pow((c.abs() + ALPHA - 1.0) / ALPHA, 1.0 / 0.45) * c.signum()
    }
}
