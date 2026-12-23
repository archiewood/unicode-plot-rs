use crate::canvas::Canvas;
use crate::color::{paint, Color};
use crate::plot::Border;
use crate::text::{nice_repr, Scale};

/// The drawing area inside a plot's border.
#[derive(Clone, Debug)]
pub enum Area {
    Canvas(Canvas),
    Bars(Bars),
    Boxes(Boxes),
}

impl Area {
    pub fn nrows(&self) -> usize {
        match self {
            Area::Canvas(c) => c.nrows(),
            Area::Bars(b) => b.rows.len(),
            Area::Boxes(b) => b.series.len() * 3,
        }
    }
    pub fn ncols(&self) -> usize {
        match self {
            Area::Canvas(c) => c.ncols(),
            Area::Bars(b) => b.ncols(),
            Area::Boxes(b) => b.width,
        }
    }
    pub fn blank(&self) -> char {
        match self {
            Area::Canvas(c) => c.kind.blank(),
            _ => ' ',
        }
    }
    /// Appends row `row` (0-based).
    pub fn print_row(&self, out: &mut String, color: bool, row: usize) {
        match self {
            Area::Canvas(c) => c.print_row(out, color, row),
            Area::Bars(b) => b.print_row(out, color, row),
            Area::Boxes(b) => b.print_row(out, color, row),
        }
    }
    /// All rows, without a frame.
    pub fn print(&self, color: bool) -> String {
        let mut out = String::new();
        for r in 0..self.nrows() {
            if r > 0 {
                out.push('\n');
            }
            self.print_row(&mut out, color, r);
        }
        out
    }
    /// All rows inside a solid border.
    pub fn show(&self, color: bool) -> String {
        Border::Solid.frame(self, color)
    }
}

#[derive(Clone, Debug)]
pub struct Bars {
    /// `None` is a spacer row, used for the extra lines of multi-line labels.
    pub rows: Vec<(Option<f64>, Color)>,
    pub width: usize,
    /// One symbol draws whole cells; several are partial blocks, empty first.
    pub symbols: Vec<char>,
    pub scale: Scale,
    pub maximum: Option<f64>,
    pub unicode_exponent: bool,
    pub thousands_separator: Option<char>,
}

impl Bars {
    pub fn new(values: &[f64], width: usize, color: Color) -> Self {
        let mut bars = Bars {
            rows: values.iter().map(|&v| (Some(v), color)).collect(),
            width: width.max(10),
            symbols: vec!['■'],
            scale: Scale::Identity,
            maximum: None,
            unicode_exponent: true,
            thousands_separator: Some(' '),
        };
        bars.width = bars.width.max(bars.peak_label_len() + 6);
        bars
    }
    pub fn push(&mut self, value: f64, color: Color) {
        self.rows.push((Some(value), color));
    }
    pub fn ncols(&self) -> usize {
        self.width
    }
    fn repr(&self, v: f64) -> String {
        nice_repr(v, self.unicode_exponent, self.thousands_separator)
    }
    fn peak(&self) -> f64 {
        let max = self.rows.iter().filter_map(|r| r.0).fold(f64::NEG_INFINITY, f64::max);
        self.maximum.map_or(max, |m| m.max(max))
    }
    fn peak_label_len(&self) -> usize {
        self.repr(self.peak()).chars().count()
    }

    fn print_row(&self, out: &mut String, color: bool, row: usize) {
        let (value, c) = self.rows[row];
        let Some(value) = value else {
            paint(out, color, c.code(), "");
            out.push_str(&" ".repeat(self.width));
            return;
        };
        let room = self.width.saturating_sub(self.peak_label_len() + 2);
        let ratio = self.scale.apply(value) / self.scale.apply(self.peak());
        let len = if ratio.is_finite() { ratio.max(0.0) * room as f64 } else { 0.0 };
        let (bar, tip): (String, Option<char>) = if self.symbols.len() == 1 {
            (self.symbols[..1].repeat(len.round() as usize).iter().collect(), None)
        } else {
            let last = self.symbols.len() - 1;
            let full = self.symbols[last..].repeat(len.floor() as usize).iter().collect();
            let frac = len - len.floor();
            // Any non-zero remainder shows at least the thinnest partial block.
            let i = 1 + (frac * (last - 2) as f64).round_ties_even() as usize;
            (full, Some(if frac > 0.0 { self.symbols[i] } else { self.symbols[0] }))
        };
        let label = self.repr(value);
        paint(out, color, c.code(), &bar);
        if let Some(t) = tip {
            paint(out, color, c.code(), &t.to_string());
        }
        out.push(' ');
        out.push_str(&label);
        let used = bar.chars().count() + usize::from(tip.is_some()) + 1 + label.chars().count();
        out.push_str(&" ".repeat(self.width.saturating_sub(used)));
    }
}

#[derive(Clone, Debug)]
pub struct Boxes {
    /// min, lower quartile, median, upper quartile, max.
    pub series: Vec<([f64; 5], Color)>,
    pub width: usize,
    pub limits: (f64, f64),
}

fn quantile(sorted: &[f64], p: f64) -> f64 {
    let h = (sorted.len() - 1) as f64 * p;
    let i = h.floor() as usize;
    let j = (i + 1).min(sorted.len() - 1);
    sorted[i] + (h - i as f64) * (sorted[j] - sorted[i])
}

impl Boxes {
    /// Panics if `data` has no finite value.
    pub fn new(data: &[f64], width: usize, color: Color, limits: Option<(f64, f64)>) -> Self {
        let mut b = Boxes { series: vec![], width: width.max(10), limits: (f64::INFINITY, f64::NEG_INFINITY) };
        b.push(data, color);
        if let Some(l) = limits {
            b.limits = l;
        }
        b
    }
    /// Adds a series, ignoring non-finite values and growing the limits to include it.
    pub fn push(&mut self, data: &[f64], color: Color) {
        let mut v: Vec<f64> = data.iter().copied().filter(|v| v.is_finite()).collect();
        assert!(!v.is_empty(), "a boxplot series needs at least one finite value");
        v.sort_by(f64::total_cmp);
        let s = [0.0, 0.25, 0.5, 0.75, 1.0].map(|p| quantile(&v, p));
        self.limits = (self.limits.0.min(s[0]), self.limits.1.max(s[4]));
        self.series.push((s, color));
    }

    fn print_row(&self, out: &mut String, color: bool, row: usize) {
        let (stats, c) = &self.series[row / 3];
        let (mut lo, mut hi) = self.limits;
        if lo == hi {
            (lo, hi) = (lo - 1.0, hi + 1.0);
        }
        let w = self.width as f64;
        let [min, q1, med, q3, max] =
            stats.map(|v| ((v - lo) / (hi - lo) * w).round_ties_even().max(1.0).min(w) as usize - 1);
        let mut line = vec![' '; self.width];
        // Columns can coincide in narrow plots: later marks win.
        let marks = match row % 3 {
            0 => ['╷', '┌', '┬', '┐', '╷'],
            1 => ['├', '┤', '│', '├', '┤'],
            _ => ['╵', '└', '┴', '┘', '╵'],
        };
        if row % 3 == 1 {
            line[min..=q1].fill('─');
            line[q3..=max].fill('─');
        } else {
            line[q1..=q3].fill('─');
        }
        for (i, m) in [min, q1, med, q3, max].into_iter().zip(marks) {
            line[i] = m;
        }
        paint(out, color, c.code(), &line.iter().collect::<String>());
    }
}
