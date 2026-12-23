use std::fmt::Write;
use std::sync::atomic::{AtomicU8, Ordering};

/// Colour as stored in a canvas cell: 24-bit RGB below `THRESHOLD`,
/// `THRESHOLD + n` for terminal palette entry `n`, `NONE` for uncoloured.
pub(crate) const THRESHOLD: u32 = 0x0100_0000;
pub(crate) const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    Ansi256,
    TrueColor,
}

static MODE: AtomicU8 = AtomicU8::new(24);

/// Selects how `Color::Rgb` is stored and emitted. Process-wide; applies to
/// colours drawn after the call.
pub fn set_color_mode(mode: ColorMode) {
    MODE.store(if mode == ColorMode::Ansi256 { 8 } else { 24 }, Ordering::Relaxed);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Color {
    /// Next colour of the plot's cycle.
    #[default]
    Auto,
    /// The terminal's default foreground.
    Normal,
    /// Entry of the 256-colour palette.
    Ansi(u8),
    Rgb(u8, u8, u8),
}

#[allow(non_upper_case_globals)]
impl Color {
    pub const Black: Color = Color::Ansi(0);
    pub const Red: Color = Color::Ansi(1);
    pub const Green: Color = Color::Ansi(2);
    pub const Yellow: Color = Color::Ansi(3);
    pub const Blue: Color = Color::Ansi(4);
    pub const Magenta: Color = Color::Ansi(5);
    pub const Cyan: Color = Color::Ansi(6);
    pub const DarkGray: Color = Color::Ansi(8);
    pub const LightRed: Color = Color::Ansi(9);
    pub const LightGreen: Color = Color::Ansi(10);
    pub const LightYellow: Color = Color::Ansi(11);
    pub const LightBlue: Color = Color::Ansi(12);
    pub const LightMagenta: Color = Color::Ansi(13);
    pub const LightCyan: Color = Color::Ansi(14);
    pub const White: Color = Color::Ansi(15);

    pub(crate) fn code(self) -> u32 {
        match self {
            Color::Auto | Color::Normal => NONE,
            Color::Ansi(n) => THRESHOLD + n as u32,
            Color::Rgb(r, g, b) => {
                if MODE.load(Ordering::Relaxed) == 8 {
                    THRESHOLD + rgb_to_256(r, g, b) as u32
                } else {
                    (r as u32) << 16 | (g as u32) << 8 | b as u32
                }
            }
        }
    }
}

pub(crate) const CYCLE: [Color; 6] =
    [Color::Green, Color::Blue, Color::Red, Color::Magenta, Color::Yellow, Color::Cyan];

/// Nearest entry among the 6x6x6 cube and the grey ramp.
fn rgb_to_256(r: u8, g: u8, b: u8) -> u8 {
    if (r, g, b) == (0, 0, 0) {
        return 0;
    }
    const LEVELS: [i32; 6] = [0, 95, 135, 175, 215, 255];
    let near = |v: u8| (0..6).min_by_key(|&i| (LEVELS[i] - v as i32).abs()).unwrap();
    let dist = |c: [i32; 3]| {
        let d = [c[0] - r as i32, c[1] - g as i32, c[2] - b as i32];
        d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
    };
    let (ir, ig, ib) = (near(r), near(g), near(b));
    let cube = dist([LEVELS[ir], LEVELS[ig], LEVELS[ib]]);
    let gray = (0..24).min_by_key(|&i| dist([8 + 10 * i; 3])).unwrap();
    if dist([8 + 10 * gray; 3]) < cube {
        232 + gray as u8
    } else {
        (16 + 36 * ir + 6 * ig + ib) as u8
    }
}

/// Mixes two stored colours: palette entries are OR-ed, RGB is averaged in
/// quadrature, and a palette entry wins over RGB.
pub fn blend(a: u32, b: u32) -> u32 {
    if a == NONE {
        b
    } else if b == NONE {
        a
    } else if a >= THRESHOLD && b >= THRESHOLD {
        THRESHOLD + ((a | b) & 0xff)
    } else if a < THRESHOLD && b < THRESHOLD {
        let ch = |s: u32| {
            let (x, y) = ((a >> s & 0xff) as f64, (b >> s & 0xff) as f64);
            (((x * x + y * y) / 2.0).sqrt().floor() as u32) << s
        };
        ch(16) | ch(8) | ch(0)
    } else {
        a.max(b)
    }
}

pub fn complement(c: u32) -> u32 {
    if c == NONE {
        NONE
    } else if c >= THRESHOLD {
        THRESHOLD + (!c & 0xff)
    } else {
        !c & 0xff_ffff
    }
}

fn sgr(c: u32) -> String {
    if c >= THRESHOLD {
        format!("5;{}", c - THRESHOLD)
    } else {
        format!("2;{};{};{}", c >> 16, c >> 8 & 0xff, c & 0xff)
    }
}

pub(crate) const BORDER: u32 = THRESHOLD + 8;

pub(crate) fn paint(out: &mut String, enabled: bool, c: u32, text: &str) {
    if !enabled || c == NONE {
        out.push_str(text);
    } else {
        let _ = write!(out, "\x1b[38;{}m{}\x1b[0m", sgr(c), text);
    }
}

pub(crate) fn paint_fg_bg(out: &mut String, enabled: bool, fg: u32, bg: Option<u32>, text: &str) {
    match (enabled, bg) {
        (false, _) => out.push_str(text),
        (true, None) => paint(out, true, fg, text),
        (true, Some(bg)) => {
            let _ = write!(out, "\x1b[38;{};48;{}m{}\x1b[0m", sgr(fg), sgr(bg), text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // tst_common.jl, "colors"
    #[test]
    fn upstream_colour_assertions() {
        assert_eq!(blend(0, 255), 180);
        assert_eq!(blend(0xff0000, 0x00ff00), 0xb4b400);
        assert_eq!(blend(0x00ff00, 0x0000ff), 0x00b4b4);
        assert_eq!(complement(NONE), NONE);
        assert_eq!(complement(0x3ae1c3), 0xc51e3c);
        assert_eq!(rgb_to_256(0, 0, 0), 0);
        assert_eq!(rgb_to_256(255, 255, 255), 231);
        assert_eq!(rgb_to_256(64, 64, 64), 238);
        assert_eq!(rgb_to_256(191, 191, 191), 250);
    }
}
