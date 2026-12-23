/// Axis transformation. Data is drawn at `apply(value)`.
#[derive(Clone, Copy, Debug, Default)]
pub enum Scale {
    #[default]
    Identity,
    Ln,
    Log2,
    Log10,
    Custom(fn(f64) -> f64),
}

impl Scale {
    pub fn apply(self, v: f64) -> f64 {
        match self {
            Scale::Identity => v,
            Scale::Ln => v.ln(),
            Scale::Log2 => v.log2(),
            Scale::Log10 => v.log10(),
            Scale::Custom(f) => f(v),
        }
    }
    pub(crate) fn is_identity(self) -> bool {
        matches!(self, Scale::Identity)
    }
    pub(crate) fn base(self) -> Option<&'static str> {
        match self {
            Scale::Ln => Some("ℯ"),
            Scale::Log2 => Some("2"),
            Scale::Log10 => Some("10"),
            _ => None,
        }
    }
    pub(crate) fn name(self) -> Option<&'static str> {
        match self {
            Scale::Ln => Some("ln"),
            Scale::Log2 => Some("log2"),
            Scale::Log10 => Some("log10"),
            _ => None,
        }
    }
}

pub fn superscript(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            '+' => '⁺',
            '-' => '⁻',
            '.' => '⸱',
            'e' => 'ᵉ',
            c => c,
        })
        .collect()
}

/// Integers get digit grouping, very large or small magnitudes get an exponent.
pub fn nice_repr(v: f64, unicode_exponent: bool, separator: Option<char>) -> String {
    if !v.is_finite() {
        return if v.is_nan() { "NaN".into() } else if v > 0.0 { "Inf".into() } else { "-Inf".into() };
    }
    if v == v.trunc() && v.abs() < 1e15 {
        let digits = format!("{}", v.abs() as u64);
        let mut out = String::from(if v < 0.0 { "-" } else { "" });
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                out.extend(separator);
            }
            out.push(c);
        }
        return out;
    }
    if (1e-4..1e6).contains(&v.abs()) {
        return format!("{v}");
    }
    let s = format!("{v:e}");
    match s.split_once('e') {
        Some((m, e)) if unicode_exponent => format!("{m}e{}", superscript(e)),
        _ => s,
    }
}

/// Rounds to six significant digits, as tick labels do.
pub(crate) fn round_sig(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        v
    } else {
        format!("{v:.5e}").parse().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // tst_common.jl, "miscellaneous"
    #[test]
    fn upstream_repr_assertions() {
        assert_eq!(superscript("-10"), "⁻¹⁰");
        assert_eq!(superscript("+2"), "⁺²");
        let s = Some(' ');
        assert_eq!(nice_repr(2.1e-9, true, s), "2.1e⁻⁹");
        assert_eq!(nice_repr(1e20, false, s), "1e20");
        assert_eq!(nice_repr(1e20, true, s), "1e²⁰");
        assert_eq!(nice_repr(1.0, true, s), "1");
        assert_eq!(nice_repr(10.0, true, s), "10");
        for (v, want) in [
            (-1e9, "-1 000 000 000"),
            (-1e8, "-100 000 000"),
            (-1e5, "-100 000"),
            (-100.0, "-100"),
            (0.0, "0"),
            (1e3, "1 000"),
            (1e6, "1 000 000"),
        ] {
            assert_eq!(nice_repr(v, true, s), want);
        }
    }
}
