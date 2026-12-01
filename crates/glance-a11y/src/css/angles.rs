//! Rotation angles of CSS `transform` and `rotate` values (CSS Transforms 1 and 2), for
//! css-orientation-lock. Pure functions of the declared text.

use alloc::vec::Vec;

/// An `<angle>` in degrees (`deg`, `grad`, `rad`, `turn`; a bare 0 is allowed).
pub fn angle_degrees(v: &str) -> Option<f64> {
    let v = v.trim().to_ascii_lowercase();
    let units: [(&str, f64); 4] = [
        ("grad", 0.9),
        ("turn", 360.0),
        ("rad", 180.0 / core::f64::consts::PI),
        ("deg", 1.0),
    ];
    for (unit, factor) in units {
        if let Some(n) = v.strip_suffix(unit) {
            return n.trim().parse::<f64>().ok().map(|x| x * factor);
        }
    }
    v.parse::<f64>().ok().filter(|x| *x == 0.0)
}

fn numbers(args: &str) -> Option<Vec<f64>> {
    args.split(',')
        .map(|a| a.trim().parse::<f64>().ok())
        .collect()
}

/// The rotation about the z axis one transform function applies, in degrees; `None` for a
/// function that rotates nothing in the screen plane.
fn function_rotation(name: &str, args: &str) -> Option<f64> {
    match name {
        "rotate" | "rotatez" => angle_degrees(args),
        "rotate3d" => {
            let parts: Vec<&str> = args.split(',').collect();
            let [x, y, z, a] = parts[..] else {
                return None;
            };
            let axis: Option<Vec<f64>> = [x, y, z].iter().map(|p| p.trim().parse().ok()).collect();
            match axis?.as_slice() {
                [x, y, z] if *x == 0.0 && *y == 0.0 && *z != 0.0 => {
                    angle_degrees(a).map(|d| if *z < 0.0 { -d } else { d })
                }
                _ => None,
            }
        }
        "matrix" => {
            let m = numbers(args)?;
            (m.len() == 6).then(|| libm::atan2(m[1], m[0]).to_degrees())
        }
        "matrix3d" => {
            let m = numbers(args)?;
            (m.len() == 16).then(|| libm::atan2(m[1], m[0]).to_degrees())
        }
        _ => None,
    }
}

/// The rotations in a `transform` value, one per rotating function, in order.
pub fn transform_rotations(value: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut rest = value.trim();
    while let Some(open) = rest.find('(') {
        let name = rest[..open].trim().to_ascii_lowercase();
        let Some(close) = rest[open..].find(')') else {
            break;
        };
        if let Some(d) = function_rotation(&name, &rest[open + 1..open + close]) {
            out.push(d);
        }
        rest = &rest[open + close + 1..];
    }
    out
}

/// The z rotation of a `rotate` property value: `<angle>`, `z <angle>`, or `0 0 <z> <angle>`.
pub fn rotate_property(value: &str) -> Option<f64> {
    let parts: Vec<&str> = value.split_whitespace().collect();
    match parts[..] {
        [a] => angle_degrees(a),
        ["z" | "Z", a] | [a, "z" | "Z"] => angle_degrees(a),
        [x, y, z, a] => function_rotation("rotate3d", &alloc::format!("{x},{y},{z},{a}")),
        _ => None,
    }
}

/// True when a rotation locks the orientation, by the observed rule: the magnitude is
/// truncated to whole degrees and taken modulo 360; it locks when it is at most `threshold`
/// from 90 on either side, or from 270 up to 270 + `threshold` (angles just below 270 do not).
pub fn locks_orientation(degrees: f64, threshold: f64) -> bool {
    let a = libm::trunc(libm::fabs(degrees)) % 360.0;
    libm::fabs(a - 90.0) <= threshold || (a >= 270.0 && a - 270.0 <= threshold)
}
