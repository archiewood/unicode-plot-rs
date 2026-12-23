use crate::canvas::Canvas;
use crate::color::Color;
use crate::graphics::{Area, Bars, Boxes};
use crate::plot::{Border, HAlign, Limits, Options, Plot, Pos};
use crate::text::{nice_repr, round_sig, superscript, Scale};

/// Styling of one line or point series.
#[derive(Clone, Debug, Default)]
pub struct Series {
    /// Legend entry; omitted when empty.
    pub name: String,
    pub color: Color,
    /// Glyph drawn at each point of a scatter plot instead of a pixel.
    pub marker: Option<char>,
    pub arrow: Arrow,
    /// Share of the points whose segments are highlighted at an arrow end; 0 marks only the tip.
    pub arrow_fraction: f64,
}

impl Series {
    pub fn named(name: &str) -> Self {
        Series { name: name.into(), ..Default::default() }
    }
    pub fn color(mut self, c: Color) -> Self {
        self.color = c;
        self
    }
    pub fn marker(mut self, c: char) -> Self {
        self.marker = Some(c);
        self
    }
    pub fn arrow(mut self, a: Arrow, fraction: f64) -> Self {
        self.arrow = a;
        self.arrow_fraction = fraction;
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Arrow {
    #[default]
    None,
    Head,
    Tail,
    Both,
}

/// Which side of a step the riser is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Pre,
    Post,
}

fn extrema(v: &[f64]) -> Option<(f64, f64)> {
    v.iter().filter(|v| v.is_finite()).fold(None, |acc, &v| match acc {
        None => Some((v, v)),
        Some((lo, hi)) => Some((v.min(lo), v.max(hi))),
    })
}

/// Widens a range outwards to multiples of the largest power of ten below its span.
fn round_range((lo, hi): (f64, f64)) -> (f64, f64) {
    let exp = (hi - lo).log10().ceil() as i32 - 1;
    // Dividing by 10^n is exact where multiplying by 10^-n is not.
    if exp >= 0 {
        let s = 10f64.powi(exp);
        ((lo / s).floor() * s, (hi / s).ceil() * s)
    } else {
        let s = 10f64.powi(-exp);
        ((lo * s).floor() / s, (hi * s).ceil() / s)
    }
}

/// Final axis limits, before scaling.
fn limits(data: &[f64], lim: Limits, scale: Scale) -> (f64, f64) {
    let given = lim.filter(|&l| l != (0.0, 0.0));
    let (lo, hi) = given.or_else(|| extrema(data)).unwrap_or((0.0, 0.0));
    let (lo, hi) = if lo == hi { (lo - 1.0, hi + 1.0) } else { (lo, hi) };
    if !scale.is_identity() || given.is_some() {
        (lo, hi)
    } else {
        let r = round_range((lo, hi));
        if (r.1 - r.0).is_finite() { r } else { (lo, hi) }
    }
}

fn tick(v: f64, scale: Scale, o: &Options) -> String {
    // Without a named base there is no exponent notation: show the data value.
    let v = if scale.base().is_some() { scale.apply(v) } else { v };
    let s = nice_repr(round_sig(v), o.unicode_exponent, o.thousands_separator);
    match scale.base() {
        Some(b) if o.unicode_exponent => format!("{b}{}", superscript(&s)),
        Some(b) => format!("{b}^{s}"),
        None => s,
    }
}

/// An empty canvas plot whose limits fit `x` and `y`.
pub fn plot_for(x: &[f64], y: &[f64], o: &Options) -> Plot {
    let (xlo, xhi) = limits(x, o.xlim, o.xscale);
    let (ylo, yhi) = limits(y, o.ylim, o.yscale);
    let (x0, x1) = (o.xscale.apply(xlo), o.xscale.apply(xhi));
    let (y0, y1) = (o.yscale.apply(ylo), o.yscale.apply(yhi));
    let canvas = Canvas::new(o.canvas, o.height, o.width, (x0, y0), (x1 - x0, y1 - y0));
    let mut p = Plot::from_canvas(canvas, o);
    let gray = Color::Ansi(8);
    if o.yticks {
        p.label_left(0, &tick(yhi, o.yscale, o), gray);
        p.label_left(p.area.nrows() - 1, &tick(ylo, o.yscale, o), gray);
    }
    if o.xticks {
        p.label(Pos::BottomLeft, &tick(xlo, o.xscale, o), gray);
        p.label(Pos::BottomRight, &tick(xhi, o.xscale, o), gray);
    }
    if o.grid {
        let c = p.canvas_mut().unwrap();
        if y0 < 0.0 && 0.0 < y1 {
            c.line((x0, 0.0), (x1, 0.0), Color::Normal);
        }
        if x0 < 0.0 && 0.0 < x1 {
            c.line((0.0, y0), (0.0, y1), Color::Normal);
        }
    }
    p
}

fn check_lengths(x: &[f64], y: &[f64]) {
    assert_eq!(x.len(), y.len(), "x and y must have the same length");
}

/// Panics if `x` and `y` differ in length.
pub fn lineplot(x: &[f64], y: &[f64], o: Options, s: Series) -> Plot {
    check_lengths(x, y);
    let mut p = plot_for(x, y, &o);
    p.line(x, y, s);
    p
}

/// Panics if `x` and `y` differ in length.
pub fn scatterplot(x: &[f64], y: &[f64], o: Options, s: Series) -> Plot {
    check_lengths(x, y);
    let mut p = plot_for(x, y, &o);
    p.scatter(x, y, s);
    p
}

pub fn stairs(x: &[f64], y: &[f64], step: Step, o: Options, s: Series) -> Plot {
    let (x, y) = step_path(x, y, step);
    lineplot(&x, &y, o, s)
}

fn step_path(x: &[f64], y: &[f64], step: Step) -> (Vec<f64>, Vec<f64>) {
    check_lengths(x, y);
    let (mut xs, mut ys) = (vec![], vec![]);
    for i in 0..x.len() {
        if i > 0 {
            let corner = if step == Step::Post { (x[i], y[i - 1]) } else { (x[i - 1], y[i]) };
            xs.push(corner.0);
            ys.push(corner.1);
        }
        xs.push(x[i]);
        ys.push(y[i]);
    }
    (xs, ys)
}

/// Whether `x` is the closest double to a fraction of integers up to 2^24.
fn is_simple_fraction(x: f64) -> bool {
    const MAX: f64 = 16_777_216.0;
    let (mut y, mut a, mut b, mut c, mut d) = (x, 1.0, 0.0, 0.0, 1.0);
    while y.abs() <= MAX {
        let f = y.trunc();
        y -= f;
        (a, c) = (f * a + c, a);
        (b, d) = (f * b + d, b);
        if f64::max(f64::abs(a), f64::abs(b)) > MAX {
            return false;
        }
        if a / b == x {
            return true;
        }
        y = 1.0 / y;
    }
    false
}

/// `n` evenly spaced values, rounded like Julia's `a:step:b`: a last-bit
/// difference can move a point into the neighbouring pixel. The error of the
/// rounded step is only made up for when the range is one of simple fractions.
fn linspace(a: f64, b: f64, n: usize) -> Vec<f64> {
    fn two_sum(x: f64, y: f64) -> (f64, f64) {
        let s = x + y;
        let v = s - x;
        (s, (x - (s - v)) + (y - v))
    }
    let count = (n - 1) as f64;
    let (span, span_err) = two_sum(b, -a);
    let step = span / count;
    let exact = [a, step, b].into_iter().all(is_simple_fraction);
    let step_err = if exact { ((-step).mul_add(count, span) + span_err) / count } else { 0.0 };
    (0..n)
        .map(|i| {
            let i = i as f64;
            let offset = i * step;
            let (sum, sum_err) = two_sum(a, offset);
            sum + (sum_err + i.mul_add(step, -offset) + i * step_err)
        })
        .collect()
}

/// Plots functions over `[a, b]`; every entry is `(name, f)`.
pub fn functionplot(a: f64, b: f64, fs: &[(Series, &dyn Fn(f64) -> f64)], mut o: Options) -> Plot {
    let x = linspace(a, b, 3 * o.width + 1);
    if o.xlabel.is_empty() {
        o.xlabel = "x".into();
    }
    if o.ylabel.is_empty() {
        o.ylabel = "f(x)".into();
    }
    let first: Vec<f64> = fs[0].1.apply_all(&x);
    let mut p = plot_for(&x, &first, &o);
    for (s, f) in fs {
        p.line(&x, &f.apply_all(&x), s.clone());
    }
    p
}

trait ApplyAll {
    fn apply_all(&self, x: &[f64]) -> Vec<f64>;
}
impl<F: Fn(f64) -> f64 + ?Sized> ApplyAll for F {
    fn apply_all(&self, x: &[f64]) -> Vec<f64> {
        x.iter().map(|&v| self(v)).collect()
    }
}

impl Plot {
    fn legend(&mut self, s: &Series) -> Color {
        let c = self.resolve(s.color);
        if !s.name.is_empty() {
            self.push_right(&s.name, c);
        }
        c
    }

    /// Adds a polyline. Limits stay as they are.
    pub fn line(&mut self, x: &[f64], y: &[f64], s: Series) -> &mut Self {
        check_lengths(x, y);
        let color = self.legend(&s);
        let (xs, ys) = (self.xscale, self.yscale);
        let pts: Vec<_> = x.iter().zip(y).map(|(&x, &y)| (xs.apply(x), ys.apply(y))).collect();
        let Some(c) = self.canvas_mut() else { return self };
        for w in pts.windows(2) {
            c.line(w[0], w[1], color);
        }
        if let Some(last) = pts.len().checked_sub(1) {
            let n = ((s.arrow_fraction * pts.len() as f64).round() as usize).min(last);
            let mut tip = |marked: &[(f64, f64)]| {
                if let [p] = marked {
                    c.mark_tip(*p, *p, color);
                }
                for w in marked.windows(2) {
                    c.mark_tip(w[0], w[1], color);
                }
            };
            if matches!(s.arrow, Arrow::Head | Arrow::Both) {
                tip(&pts[last - n..]);
            }
            if matches!(s.arrow, Arrow::Tail | Arrow::Both) {
                tip(&pts[..=n]);
            }
        }
        self
    }

    pub fn scatter(&mut self, x: &[f64], y: &[f64], s: Series) -> &mut Self {
        check_lengths(x, y);
        let color = self.legend(&s);
        for (&x, &y) in x.iter().zip(y) {
            self.dot(x, y, s.marker, color);
        }
        self
    }

    /// A single point, as a pixel or as a marker glyph.
    pub fn dot(&mut self, x: f64, y: f64, marker: Option<char>, color: Color) -> &mut Self {
        if let Some(m) = marker {
            return self.annotate(x, y, &m.to_string(), color, HAlign::Center);
        }
        let (x, y) = (self.xscale.apply(x), self.yscale.apply(y));
        if let Some(c) = self.canvas_mut() {
            c.point(x, y, color);
        }
        self
    }

    pub fn step(&mut self, x: &[f64], y: &[f64], step: Step, s: Series) -> &mut Self {
        let (x, y) = step_path(x, y, step);
        self.line(&x, &y, s)
    }

    /// Adds `intercept + slope * x` across the whole axis.
    pub fn abline(&mut self, intercept: f64, slope: f64, s: Series) -> &mut Self {
        let Some((x0, x1)) = self.canvas_mut().map(|c| (c.origin.0, c.origin.0 + c.size.0)) else { return self };
        self.line(&[x0, x1], &[intercept + slope * x0, intercept + slope * x1], s)
    }

    /// Adds a function over `range`, defaulting to the visible one.
    pub fn function(&mut self, range: Option<(f64, f64)>, f: impl Fn(f64) -> f64, s: Series) -> &mut Self {
        let Some((o, w, n)) = self.canvas_mut().map(|c| (c.origin.0, c.size.0, c.ncols())) else { return self };
        let (a, b) = range.unwrap_or((o, o + w));
        let x = linspace(a, b, 3 * n + 1);
        self.line(&x, &f.apply_all(&x), s)
    }

    pub fn bars(&mut self, labels: &[&str], values: &[f64], s: Series) -> &mut Self {
        assert_eq!(labels.len(), values.len(), "labels and values must have the same length");
        assert!(values.iter().all(|&v| v >= 0.0), "bar values must not be negative");
        let color = self.resolve(s.color);
        for (label, &v) in labels.iter().zip(values) {
            let lines: Vec<&str> = label.split('\n').collect();
            for (i, line) in lines.iter().enumerate() {
                let Area::Bars(b) = &mut self.area else { return self };
                b.rows.push(((i + 1 == lines.len()).then_some(v), color));
                let row = b.rows.len() - 1;
                self.label_left(row, line, Color::Normal);
            }
        }
        if !s.name.is_empty() {
            self.push_right(&s.name, color);
        }
        self
    }

    pub fn boxes(&mut self, name: &str, data: &[f64], color: Option<Color>) -> &mut Self {
        let Area::Boxes(b) = &mut self.area else { return self };
        let color = color.or(b.series.last().map(|s| s.1)).unwrap_or(Color::Green);
        b.push(data, color);
        let row = b.series.len() * 3 - 2;
        let lim = b.limits;
        self.label_left(row, name, Color::Normal);
        self.box_ticks(lim, Color::Normal);
        self
    }

    fn box_ticks(&mut self, (lo, hi): (f64, f64), c: Color) {
        for (pos, v) in [(Pos::BottomLeft, lo), (Pos::Bottom, (lo + hi) / 2.0), (Pos::BottomRight, hi)] {
            self.label(pos, &nice_repr(round_sig(v), true, Some(' ')), c);
        }
    }
}

/// Bar plot settings beyond `Options`.
#[derive(Clone, Debug, Default)]
pub struct BarStyle {
    pub symbols: Option<Vec<char>>,
    /// Value a full-width bar stands for.
    pub maximum: Option<f64>,
}

/// Defaults for bar plots: open frame.
pub fn bar_options() -> Options {
    Options { border: Border::Barplot, ..Default::default() }
}

/// Panics on negative values or mismatched lengths.
pub fn barplot(labels: &[&str], values: &[f64], mut o: Options, st: BarStyle, s: Series) -> Plot {
    if let (true, Some(n)) = (o.xlabel.is_empty(), o.xscale.name()) {
        o.xlabel = format!("[{n}]");
    }
    let mut b = Bars::new(values, o.width, Color::Normal);
    b.rows.clear();
    b.scale = o.xscale;
    b.maximum = st.maximum;
    if let Some(sym) = st.symbols {
        b.symbols = sym;
    }
    b.unicode_exponent = o.unicode_exponent;
    b.thousands_separator = o.thousands_separator;
    let mut p = Plot::new(Area::Bars(b), &o);
    p.bars(labels, values, s);
    p
}

/// Defaults for box plots: corners only.
pub fn box_options() -> Options {
    Options { border: Border::Corners, ..Default::default() }
}

/// One box per `(name, data)`. Panics if a series has no finite value.
pub fn boxplot(series: &[(&str, &[f64])], colors: &[Color], o: Options) -> Plot {
    let color = |i: usize| match colors.get(i % colors.len().max(1)) {
        None | Some(Color::Auto) => Color::Green,
        Some(&c) => c,
    };
    let mut b = Boxes::new(series[0].1, o.width, color(0), None);
    for (i, s) in series.iter().enumerate().skip(1) {
        b.push(s.1, color(i));
    }
    b.limits = o.xlim.unwrap_or(b.limits);
    let lim = b.limits;
    let mut p = Plot::new(Area::Boxes(b), &o);
    for (i, s) in series.iter().enumerate() {
        p.label_left(3 * i + 1, s.0, Color::Normal);
    }
    p.box_ticks(lim, Color::Ansi(8));
    p
}

/// Bin edges and counts.
#[derive(Clone, Debug)]
pub struct Histogram {
    pub edges: Vec<f64>,
    pub counts: Vec<u64>,
    /// Bins are `(a, b]` instead of `[a, b)`.
    pub closed_right: bool,
}

impl Histogram {
    /// Bins `data` at round edges, aiming for `nbins` (Sturges' rule by default).
    pub fn fit(data: &[f64], nbins: Option<usize>, closed_right: bool) -> Self {
        let edges = nice_edges(data, nbins.unwrap_or_else(|| (data.len() as f64).log2().ceil() as usize + 1), closed_right);
        let mut counts = vec![0; edges.len() - 1];
        for &v in data {
            let i = edges.partition_point(|&e| if closed_right { e < v } else { e <= v });
            if (1..edges.len()).contains(&i) {
                counts[i - 1] += 1;
            }
        }
        Histogram { edges, counts, closed_right }
    }
}

fn nice_edges(data: &[f64], n: usize, closed_right: bool) -> Vec<f64> {
    let (lo, hi) = extrema(data).unwrap_or((0.0, 0.0));
    // Too wide, too narrow, or too far from zero for round edges.
    let bw = hi / n as f64 - lo / n as f64;
    if hi > lo && !(bw > 1e-300 && bw < 1e300 && bw > 1e-12 * lo.abs().max(hi.abs())) {
        let mut edges = vec![lo, hi];
        if closed_right {
            edges[0] = lo.next_down();
        } else {
            edges[1] = hi.next_up();
        }
        return edges;
    }
    // Edges are `k * step / divisor` so that decimal steps stay exact.
    let (step, divisor) = if hi > lo {
        let bw = (hi - lo) / n as f64;
        let exp = bw.log10().floor() as i32;
        let r = if exp >= 0 { bw / 10f64.powi(exp) } else { bw * 10f64.powi(-exp) };
        let m = if r <= 1.1 { 1.0 } else if r <= 2.2 { 2.0 } else if r <= 5.5 { 5.0 } else { 10.0 };
        if exp >= 0 { (m * 10f64.powi(exp), 1.0) } else { (1.0, 10f64.powi(-exp) / m) }
    } else {
        // One value: unit bins, or wider ones where 1 is lost to rounding.
        ((lo.abs() * 1e-12).max(1.0), 1.0)
    };
    let edge = |k: i64| k as f64 * step / divisor;
    let mut first = (lo * divisor / step).floor() as i64;
    while if closed_right { lo <= edge(first) } else { lo < edge(first) } {
        first -= 1;
    }
    let mut last = first + 1;
    while if closed_right { edge(last) < hi } else { edge(last) <= hi } {
        last += 1;
    }
    (first..=last).map(edge).collect()
}

/// Defaults for histograms: open frame, "Frequency" axis.
pub fn histogram_options() -> Options {
    bar_options()
}

/// Horizontal histogram.
pub fn histogram(h: &Histogram, mut o: Options, st: BarStyle, s: Series) -> Plot {
    if o.xlabel.is_empty() {
        o.xlabel = "Frequency".into();
        if let Some(n) = o.xscale.name() {
            o.xlabel += &format!(" [{n}]");
        }
    }
    // Pad edges on both sides of the decimal point so that they line up.
    let parts: Vec<(String, String)> = h
        .edges
        .iter()
        .map(|&e| {
            let s = format!("{:?}", if e == 0.0 { 0.0 } else { round_sig(e) });
            let (a, b) = s.split_once('.').unwrap_or((&s, ""));
            (a.to_string(), b.to_string())
        })
        .collect();
    let wa = parts.iter().map(|p| p.0.len()).max().unwrap_or(0);
    let wb = parts.iter().map(|p| p.1.len()).max().unwrap_or(0);
    let edge = |i: usize| format!("{:>wa$}.{:<wb$}", parts[i].0, parts[i].1);
    let (l, r) = if h.closed_right { ('(', ']') } else { ('[', ')') };
    let labels: Vec<String> = (0..h.counts.len()).map(|i| format!("{l}{}, {}{r}", edge(i), edge(i + 1))).collect();
    let labels: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
    let values: Vec<f64> = h.counts.iter().map(|&c| c as f64).collect();
    let st = BarStyle { symbols: st.symbols.or_else(|| Some(" ▏▎▍▌▋▊▉█".chars().collect())), ..st };
    barplot(&labels, &values, o, st, s)
}
