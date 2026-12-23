use crate::canvas::{Canvas, CanvasKind};
use crate::color::{paint, Color, BORDER, CYCLE};
use crate::graphics::Area;
use crate::text::Scale;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HAlign {
    Left,
    Center,
    Right,
}

/// Label positions around the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pos {
    TopLeft,
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Border {
    #[default]
    Solid,
    Corners,
    Barplot,
    Bold,
    Dotted,
    Dashed,
    Ascii,
    None,
}

impl Border {
    /// top-left, top, top-right, left, right, bottom-left, bottom, bottom-right
    pub(crate) fn chars(self) -> [char; 8] {
        let s = match self {
            Border::Solid => "┌─┐││└─┘",
            Border::Corners => "┌ ┐  └ ┘",
            Border::Barplot => "┌ ┐┤ └ ┘",
            Border::Bold => "┏━┓┃┃┗━┛",
            Border::Dotted => "⡤⠤⢤⡇⢸⠓⠒⠚",
            Border::Dashed => "┌╌┐┊┊└╌┘",
            Border::Ascii => "+-+||+-+",
            Border::None => "⠀⠀⠀⠀⠀⠀⠀⠀",
        };
        let mut it = s.chars();
        std::array::from_fn(|_| it.next().unwrap())
    }

    fn edge(self, bottom: bool, width: usize) -> String {
        let b = self.chars();
        let [l, m, r] = if bottom { [b[5], b[6], b[7]] } else { [b[0], b[1], b[2]] };
        let mid = m.to_string().repeat(width);
        format!("{l}{mid}{r}")
    }

    pub(crate) fn frame(self, area: &Area, color: bool) -> String {
        let [_, _, _, l, r, ..] = self.chars();
        let mut out = String::new();
        paint(&mut out, color, BORDER, &self.edge(false, area.ncols()));
        for row in 0..area.nrows() {
            out.push('\n');
            paint(&mut out, color, BORDER, &l.to_string());
            area.print_row(&mut out, color, row);
            paint(&mut out, color, BORDER, &r.to_string());
        }
        out.push('\n');
        paint(&mut out, color, BORDER, &self.edge(true, area.ncols()));
        out
    }
}

/// `None` (or equal zero bounds) selects limits from the data.
pub type Limits = Option<(f64, f64)>;

#[derive(Clone, Debug)]
pub struct Options {
    pub title: String,
    pub xlabel: String,
    pub ylabel: String,
    pub width: usize,
    pub height: usize,
    pub margin: usize,
    pub padding: usize,
    pub border: Border,
    /// Show axis labels, ticks and legend.
    pub labels: bool,
    pub compact: bool,
    pub compact_labels: bool,
    pub canvas: CanvasKind,
    /// Draw the zero lines.
    pub grid: bool,
    pub xticks: bool,
    pub yticks: bool,
    pub xlim: Limits,
    pub ylim: Limits,
    pub xscale: Scale,
    pub yscale: Scale,
    pub unicode_exponent: bool,
    pub thousands_separator: Option<char>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            title: String::new(),
            xlabel: String::new(),
            ylabel: String::new(),
            width: 40,
            height: 15,
            margin: 3,
            padding: 1,
            border: Border::Solid,
            labels: true,
            compact: false,
            compact_labels: false,
            canvas: CanvasKind::Braille,
            grid: true,
            xticks: true,
            yticks: true,
            xlim: None,
            ylim: None,
            xscale: Scale::Identity,
            yscale: Scale::Identity,
            unicode_exponent: true,
            thousands_separator: Some(' '),
        }
    }
}

type Label = Option<(String, Color)>;

/// A drawing area with title, axis labels, ticks and legend.
#[derive(Clone, Debug)]
pub struct Plot {
    pub area: Area,
    pub title: String,
    pub xlabel: String,
    pub ylabel: String,
    pub margin: usize,
    pub padding: usize,
    pub border: Border,
    pub show_labels: bool,
    pub compact: bool,
    pub compact_labels: bool,
    pub(crate) xscale: Scale,
    pub(crate) yscale: Scale,
    left: Vec<Label>,
    right: Vec<Label>,
    corners: [Label; 6],
    next_color: usize,
}

fn width(s: &str) -> usize {
    s.chars().count()
}

impl Plot {
    pub fn new(area: Area, o: &Options) -> Self {
        Plot {
            area,
            title: o.title.clone(),
            xlabel: o.xlabel.clone(),
            ylabel: o.ylabel.clone(),
            margin: o.margin,
            padding: o.padding,
            border: o.border,
            show_labels: o.labels,
            compact: o.compact,
            compact_labels: o.compact_labels,
            xscale: o.xscale,
            yscale: o.yscale,
            left: vec![],
            right: vec![],
            corners: Default::default(),
            next_color: 0,
        }
    }

    pub fn from_canvas(canvas: Canvas, o: &Options) -> Self {
        Self::new(Area::Canvas(canvas), o)
    }

    /// The canvas, for line and scatter style plots.
    pub fn canvas_mut(&mut self) -> Option<&mut Canvas> {
        match &mut self.area {
            Area::Canvas(c) => Some(c),
            _ => None,
        }
    }

    /// Resolves `Color::Auto`, advancing the cycle only when it is used.
    pub(crate) fn resolve(&mut self, c: Color) -> Color {
        if c != Color::Auto {
            return c;
        }
        self.next_color += 1;
        CYCLE[(self.next_color - 1) % CYCLE.len()]
    }

    pub fn label(&mut self, pos: Pos, text: &str, color: Color) -> &mut Self {
        self.corners[pos as usize] = (!text.is_empty()).then(|| (text.to_string(), color));
        self
    }

    pub fn label_left(&mut self, row: usize, text: &str, color: Color) -> &mut Self {
        set(&mut self.left, row, text, color);
        self
    }
    pub fn label_right(&mut self, row: usize, text: &str, color: Color) -> &mut Self {
        set(&mut self.right, row, text, color);
        self
    }
    /// Uses the first free row on the left; dropped when none is left.
    pub fn push_left(&mut self, text: &str, color: Color) -> &mut Self {
        let row = free(&self.left);
        if row < self.area.nrows() {
            set(&mut self.left, row, text, color);
        }
        self
    }
    pub fn push_right(&mut self, text: &str, color: Color) -> &mut Self {
        let row = free(&self.right);
        if row < self.area.nrows() {
            set(&mut self.right, row, text, color);
        }
        self
    }

    pub fn annotate(&mut self, x: f64, y: f64, text: &str, color: Color, align: HAlign) -> &mut Self {
        let (x, y) = (self.xscale.apply(x), self.yscale.apply(y));
        if let Some(c) = self.canvas_mut() {
            c.annotate(x, y, text, color, align);
        }
        self
    }

    /// Renders the plot; `color` enables ANSI escapes.
    pub fn render(&self, color: bool) -> String {
        let (margin, pad) = if self.compact { (0, 0) } else { (self.margin, self.padding) };
        let tight = self.compact || self.compact_labels;
        let labels = self.show_labels;
        let ncols = self.area.ncols();
        let nrows = self.area.nrows();
        let blank = self.fill();

        let side = |v: &[Label]| {
            if labels { v.iter().flatten().map(|l| width(&l.0)).max().unwrap_or(0) } else { 0 }
        };
        let (wl, wr) = (side(&self.left), side(&self.right));
        // Rows without a label still carry an (empty) one if there is text beside or below the frame.
        let has_side = labels
            && (!(self.left.is_empty() && self.right.is_empty() && self.xlabel.is_empty())
                || !self.ylabel.is_empty()
                || self.corners.iter().any(|l| l.is_some()));
        let ylabel = if labels { self.ylabel.as_str() } else { "" };
        let wy = if ylabel.is_empty() { 0 } else { width(ylabel) + usize::from(!tight) };
        let offset = " ".repeat(margin + wy + wl + pad);
        let trail = " ".repeat(pad + wr);

        let mut lines: Vec<String> = vec![];
        let centered = |text: &str, bold: bool| {
            let free = (ncols + 2).saturating_sub(width(text));
            let before = free.div_ceil(2);
            let fill = |n: usize| blank.to_string().repeat(n);
            let body = if bold && color { format!("\x1b[97;1m{text}\x1b[0m") } else { text.to_string() };
            format!("{offset}{}{body}{}{trail}", fill(before), fill(free - before))
        };
        if !self.title.is_empty() {
            lines.push(centered(&self.title, true));
        }
        if labels {
            lines.extend(self.corner_line(&self.corners[..3], color).map(|l| format!("{offset}{l}{trail}")));
        }
        let edge = |bottom: bool| {
            let mut s = offset.clone();
            paint(&mut s, color, BORDER, &self.border.edge(bottom, ncols));
            s + &trail
        };
        let [_, _, _, bl, br, ..] = self.border.chars();
        lines.push(edge(false));
        for row in 0..nrows {
            let mut s = " ".repeat(margin);
            if !ylabel.is_empty() {
                let mid = row == nrows.saturating_sub(1) / 2;
                s.push_str(&if mid { ylabel.to_string() } else { " ".repeat(width(ylabel)) });
                s.push_str(if tight { "" } else { " " });
            }
            let none = (String::new(), Color::Ansi(8));
            let (text, c) = self.left.get(row).and_then(|l| l.as_ref()).filter(|l| !l.0.is_empty()).unwrap_or(&none);
            // A tight axis label takes the place of the row's own label.
            let taken = tight && !ylabel.is_empty() && row == nrows.saturating_sub(1) / 2 && text.is_empty();
            if taken {
                s.push_str(&" ".repeat(wl));
            } else if has_side {
                s.push_str(&" ".repeat(wl - width(text)));
                paint(&mut s, color, c.code(), text);
            }
            s.push_str(&" ".repeat(pad));
            paint(&mut s, color, BORDER, &bl.to_string());
            self.area.print_row(&mut s, color, row);
            paint(&mut s, color, BORDER, &br.to_string());
            s.push_str(&" ".repeat(pad));
            let (text, c) = self.right.get(row).and_then(|l| l.as_ref()).filter(|l| !l.0.is_empty()).unwrap_or(&none);
            if has_side {
                paint(&mut s, color, c.code(), text);
                s.push_str(&" ".repeat(wr - width(text)));
            }
            lines.push(s);
        }
        lines.push(edge(true));
        if labels {
            // Tight layouts put the axis label between the ticks if that spot is free.
            let inline = tight && !self.xlabel.is_empty() && self.corners[Pos::Bottom as usize].is_none();
            let mut below = self.corners[3..].to_vec();
            if inline {
                below[1] = Some((self.xlabel.clone(), Color::Normal));
            }
            lines.extend(self.corner_line(&below, color).map(|l| format!("{offset}{l}{trail}")));
            if !self.xlabel.is_empty() && !inline {
                lines.push(centered(&self.xlabel, false));
            }
        }
        lines.join("\n")
    }

    /// Fills the lines above and below the frame; only braille needs its own blank there.
    fn fill(&self) -> char {
        if self.area.blank() == '\u{2800}' { '\u{2800}' } else { ' ' }
    }

    /// One line of left, centre and right labels.
    fn corner_line(&self, set: &[Label], color: bool) -> Option<String> {
        if set.iter().all(|l| l.is_none()) {
            return None;
        }
        let total = self.area.ncols() + 2;
        let len = |i: usize| set[i].as_ref().map_or(0, |l: &(String, Color)| width(&l.0));
        let starts = [1, (total.saturating_sub(len(1) + 1)) / 2, total.saturating_sub(1 + len(2))];
        let blank = self.fill();
        let mut s = String::new();
        let mut at = 0;
        for i in 0..3 {
            let none = (String::new(), Color::Ansi(8));
            let (text, c) = set[i].as_ref().unwrap_or(&none);
            // Crowded labels keep at least one separating blank.
            let start = starts[i].max(at + usize::from(at > 0 && !text.is_empty()));
            s.extend(std::iter::repeat_n(blank, start - at));
            paint(&mut s, color, c.code(), text);
            at = start + width(text);
        }
        s.extend(std::iter::repeat_n(blank, total.saturating_sub(at)));
        Some(s)
    }
}

fn set(v: &mut Vec<Label>, row: usize, text: &str, color: Color) {
    if v.len() <= row {
        v.resize(row + 1, None);
    }
    v[row] = Some((text.to_string(), color));
}

fn free(v: &[Label]) -> usize {
    v.iter().position(|l| l.is_none()).unwrap_or(v.len())
}
