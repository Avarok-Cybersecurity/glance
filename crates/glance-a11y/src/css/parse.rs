//! Parsing of colour values (CSS Color 4) as `getComputedStyle` serialises them: `rgb()`,
//! `rgba()`, `transparent`, `color(<space> …)`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`,
//! `oklch()`, plus hex and named colours for specified values. Out-of-gamut results are clipped
//! per channel to sRGB, which is what a browser paints on an sRGB display without gamut
//! mapping; it is documented here because CSS Color 4 recommends a perceptual map instead.

use super::named::named_color;
use super::predefined;
use super::rgba::Rgba;
use super::spaces;
use args::Components;

/// Why a colour string could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorParseError {
    /// Empty input.
    Empty,
    /// `currentcolor` has no value without the element's `color`.
    CurrentColor,
    /// Not a colour keyword, hex colour or supported function.
    Unknown,
    /// A known function with the wrong number or kind of arguments.
    BadArguments,
    /// `color()` with a colour space this parser does not know.
    UnknownColorSpace,
}

/// One argument of a colour function.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Comp {
    Number(f64),
    Percent(f64),
    /// An angle in degrees.
    Degrees(f64),
    None,
}

impl Comp {
    /// The value with a percentage scaled so that 100% is `full`; `none` is 0.
    pub(crate) fn scaled(self, full: f64) -> Result<f64, ColorParseError> {
        match self {
            Comp::Number(n) => Ok(n),
            Comp::Percent(p) => Ok(p / 100.0 * full),
            Comp::None => Ok(0.0),
            Comp::Degrees(_) => Err(ColorParseError::BadArguments),
        }
    }

    /// A hue in degrees: a bare number is degrees.
    pub(crate) fn hue(self) -> Result<f64, ColorParseError> {
        match self {
            Comp::Number(n) | Comp::Degrees(n) => Ok(n),
            Comp::None => Ok(0.0),
            Comp::Percent(_) => Err(ColorParseError::BadArguments),
        }
    }
}

/// Parses a colour value. ASCII case-insensitive; surrounding whitespace is ignored.
pub fn parse_color(input: &str) -> Result<Rgba, ColorParseError> {
    let s = input.trim();
    if s.is_empty() {
        return Err(ColorParseError::Empty);
    }
    if s.eq_ignore_ascii_case("transparent") {
        return Ok(Rgba::TRANSPARENT);
    }
    if s.eq_ignore_ascii_case("currentcolor") {
        return Err(ColorParseError::CurrentColor);
    }
    if let Some(hex) = s.strip_prefix('#') {
        return parse_hex(hex);
    }
    if let Some(open) = s.find('(') {
        let body = s[open + 1..]
            .strip_suffix(')')
            .ok_or(ColorParseError::BadArguments)?;
        return parse_function(&s[..open], body);
    }
    named_color(s).ok_or(ColorParseError::Unknown)
}

fn parse_hex(hex: &str) -> Result<Rgba, ColorParseError> {
    let digit = |i: usize| -> Result<f64, ColorParseError> {
        let c = hex.as_bytes()[i] as char;
        c.to_digit(16)
            .map(f64::from)
            .ok_or(ColorParseError::Unknown)
    };
    let pair = |i: usize| -> Result<f64, ColorParseError> { Ok(digit(i)? * 16.0 + digit(i + 1)?) };
    let single = |i: usize| -> Result<f64, ColorParseError> { Ok(digit(i)? * 17.0) };
    let (r, g, b, a) = match hex.len() {
        3 => (single(0)?, single(1)?, single(2)?, 255.0),
        4 => (single(0)?, single(1)?, single(2)?, single(3)?),
        6 => (pair(0)?, pair(2)?, pair(4)?, 255.0),
        8 => (pair(0)?, pair(2)?, pair(4)?, pair(6)?),
        _ => return Err(ColorParseError::Unknown),
    };
    Ok(Rgba::new(r, g, b, a / 255.0))
}

fn parse_function(name: &str, body: &str) -> Result<Rgba, ColorParseError> {
    let name = name.trim();
    let is = |n: &str| name.eq_ignore_ascii_case(n);
    if is("color") {
        let body = body.trim_start();
        let end = body
            .find(char::is_whitespace)
            .ok_or(ColorParseError::BadArguments)?;
        let args = Components::parse(&body[end..])?;
        return predefined::color_function(&body[..end], &args);
    }
    let args = Components::parse(body)?;
    if is("rgb") || is("rgba") {
        spaces::rgb(&args)
    } else if is("hsl") || is("hsla") {
        spaces::hsl(&args)
    } else if is("hwb") {
        spaces::hwb(&args)
    } else if is("lab") {
        spaces::lab(&args)
    } else if is("lch") {
        spaces::lch(&args)
    } else if is("oklab") {
        spaces::oklab(&args)
    } else if is("oklch") {
        spaces::oklch(&args)
    } else {
        Err(ColorParseError::Unknown)
    }
}

/// Three channel arguments and an optional alpha, without allocation.
pub(crate) mod args {
    use super::{ColorParseError, Comp};

    pub(crate) struct Components {
        pub(crate) channels: [Comp; 3],
        pub(crate) alpha: Option<Comp>,
    }

    impl Components {
        /// Splits on commas, whitespace and one `/` before the alpha.
        pub(crate) fn parse(body: &str) -> Result<Components, ColorParseError> {
            let mut out = [Comp::None; 4];
            let mut n = 0;
            let mut slash_at = None;
            for part in body.split([',', ' ', '\t', '\n', '\r', '\x0c']) {
                let mut part = part;
                while let Some(i) = part.find('/') {
                    push(&mut out, &mut n, &part[..i])?;
                    if slash_at.replace(n).is_some() {
                        return Err(ColorParseError::BadArguments);
                    }
                    part = &part[i + 1..];
                }
                push(&mut out, &mut n, part)?;
            }
            let valid = match slash_at {
                Some(at) => at == 3 && n == 4,
                None => n == 3 || n == 4,
            };
            if !valid {
                return Err(ColorParseError::BadArguments);
            }
            Ok(Components {
                channels: [out[0], out[1], out[2]],
                alpha: (n == 4).then_some(out[3]),
            })
        }

        /// The alpha in 0–1 (a percentage is divided by 100); 1 when absent.
        pub(crate) fn alpha(&self) -> Result<f64, ColorParseError> {
            match self.alpha {
                None => Ok(1.0),
                Some(c) => c.scaled(1.0),
            }
        }
    }

    fn push(out: &mut [Comp; 4], n: &mut usize, token: &str) -> Result<(), ColorParseError> {
        if token.is_empty() {
            return Ok(());
        }
        if *n == 4 {
            return Err(ColorParseError::BadArguments);
        }
        out[*n] = component(token)?;
        *n += 1;
        Ok(())
    }

    fn component(t: &str) -> Result<Comp, ColorParseError> {
        if t.eq_ignore_ascii_case("none") {
            return Ok(Comp::None);
        }
        let num = |s: &str| match s.parse::<f64>() {
            Ok(v) if v.is_finite() => Ok(v),
            _ => Err(ColorParseError::BadArguments),
        };
        let unit = |suffix: &str| {
            t.len() > suffix.len()
                && t.is_char_boundary(t.len() - suffix.len())
                && t[t.len() - suffix.len()..].eq_ignore_ascii_case(suffix)
        };
        let body = |suffix: &str| num(&t[..t.len() - suffix.len()]);
        if let Some(p) = t.strip_suffix('%') {
            return Ok(Comp::Percent(num(p)?));
        }
        let deg = if unit("deg") {
            body("deg")?
        } else if unit("grad") {
            body("grad")? * 0.9
        } else if unit("rad") {
            body("rad")? * (180.0 / core::f64::consts::PI)
        } else if unit("turn") {
            body("turn")? * 360.0
        } else {
            return Ok(Comp::Number(num(t)?));
        };
        Ok(Comp::Degrees(deg))
    }
}
