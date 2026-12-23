use crate::color::{self, blend, complement, Color, NONE};
use crate::plot::HAlign;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CanvasKind {
    #[default]
    Braille,
    Octant,
    Block,
    Ascii,
    Dot,
    Density,
    Heatmap,
}

impl CanvasKind {
    /// Pixels per character, (x, y).
    pub fn resolution(self) -> (usize, usize) {
        match self {
            CanvasKind::Braille | CanvasKind::Octant => (2, 4),
            CanvasKind::Block => (2, 2),
            CanvasKind::Ascii => (3, 3),
            CanvasKind::Dot | CanvasKind::Density | CanvasKind::Heatmap => (1, 2),
        }
    }
    pub fn blank(self) -> char {
        match self {
            CanvasKind::Braille => '\u{2800}',
            CanvasKind::Octant => '\u{a0}',
            _ => ' ',
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Cell {
    /// Pixel bitmask in row-major order, or hit count for `Density`.
    bits: u32,
    glyph: Option<char>,
    color: u32,
}

/// A character grid addressed in data coordinates.
#[derive(Clone, Debug)]
pub struct Canvas {
    pub kind: CanvasKind,
    rows: usize,
    cols: usize,
    pub(crate) origin: (f64, f64),
    pub(crate) size: (f64, f64),
    pub xflip: bool,
    pub yflip: bool,
    /// Remaps hit counts before shading a `Density` canvas.
    pub dscale: fn(f64) -> f64,
    cells: Vec<Cell>,
}

impl Canvas {
    pub fn new(kind: CanvasKind, rows: usize, cols: usize, origin: (f64, f64), size: (f64, f64)) -> Self {
        let cell = Cell { bits: 0, glyph: None, color: NONE };
        Canvas {
            kind,
            rows,
            cols,
            origin,
            size,
            xflip: false,
            yflip: false,
            dscale: |x| x,
            cells: vec![cell; rows * cols],
        }
    }

    /// Printed rows; `Heatmap` packs two grid rows into each.
    pub fn nrows(&self) -> usize {
        if self.kind == CanvasKind::Heatmap { self.rows.div_ceil(2) } else { self.rows }
    }
    pub fn ncols(&self) -> usize {
        self.cols
    }
    pub fn pixel_width(&self) -> usize {
        self.cols * self.kind.resolution().0
    }
    pub fn pixel_height(&self) -> usize {
        self.rows * self.kind.resolution().1
    }

    fn to_px(&self, x: f64) -> f64 {
        let t = (x - self.origin.0) / self.size.0;
        (if self.xflip { 1.0 - t } else { t }) * self.pixel_width() as f64
    }
    fn to_py(&self, y: f64) -> f64 {
        let t = (y - self.origin.1) / self.size.1;
        // Flipping before scaling decides which pixel a point on a boundary falls in.
        (if self.yflip { t } else { 1.0 - t }) * self.pixel_height() as f64
    }

    /// Cell index and sub-pixel of a pixel; the far edges belong to the last pixel.
    fn locate(&self, px: i64, py: i64) -> Option<(usize, usize, usize)> {
        let (w, h) = (self.pixel_width() as i64, self.pixel_height() as i64);
        if px < 0 || py < 0 || px > w || py > h {
            return None;
        }
        let (px, py) = (px.min(w - 1) as usize, py.min(h - 1) as usize);
        let (rx, ry) = self.kind.resolution();
        Some((py / ry * self.cols + px / rx, px % rx, py % ry))
    }

    pub(crate) fn pixel_code(&mut self, px: i64, py: i64, c: u32) {
        let Some((i, sx, sy)) = self.locate(px, py) else { return };
        let rx = self.kind.resolution().0;
        let cell = &mut self.cells[i];
        if self.kind == CanvasKind::Density {
            cell.bits += 1;
        } else {
            cell.bits |= 1 << (sy * rx + sx);
        }
        cell.color = blend(cell.color, c);
    }

    pub fn pixel(&mut self, px: i64, py: i64, c: Color) {
        self.pixel_code(px, py, c.code());
    }

    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.origin.0
            && x <= self.origin.0 + self.size.0
            && y >= self.origin.1
            && y <= self.origin.1 + self.size.1
    }

    pub fn point(&mut self, x: f64, y: f64, c: Color) {
        if x.is_finite() && y.is_finite() {
            self.pixel_code(self.to_px(x).floor() as i64, self.to_py(y).floor() as i64, c.code());
        }
    }

    pub fn line(&mut self, a: (f64, f64), b: (f64, f64), c: Color) {
        self.line_code(a, b, c.code());
    }

    pub(crate) fn line_code(&mut self, a: (f64, f64), b: (f64, f64), c: u32) {
        if ![a.0, a.1, b.0, b.1].iter().all(|v| v.is_finite()) {
            return;
        }
        let (x0, y0) = self.origin;
        let (x1, y1) = (x0 + self.size.0, y0 + self.size.1);
        if (a.0 < x0 && b.0 < x0) || (a.0 > x1 && b.0 > x1) || (a.1 < y0 && b.1 < y0) || (a.1 > y1 && b.1 > y1) {
            return;
        }
        let (mut px, mut py) = (self.to_px(a.0), self.to_py(a.1));
        let (dx, dy) = (self.to_px(b.0) - px, self.to_py(b.1) - py);
        let steps = dx.abs().max(dy.abs()).min(i32::MAX as f64);
        let (sx, sy) = if steps > 0.0 { (dx / steps, dy / steps) } else { (0.0, 0.0) };
        let (w, h) = (self.pixel_width() as f64, self.pixel_height() as f64);
        let mut mark = |px: f64, py: f64| {
            if px <= w && py <= h {
                self.pixel_code(px.floor() as i64, py.floor() as i64, c);
            }
        };
        mark(px, py);
        // Stay responsive for segments that leave the canvas by a huge margin.
        for _ in 0..(steps.floor() as usize).min(i16::MAX as usize) {
            px += sx;
            py += sy;
            mark(px, py);
        }
    }

    pub(crate) fn mark_tip(&mut self, a: (f64, f64), b: (f64, f64), c: Color) {
        self.line_code(a, b, complement(c.code()));
    }

    /// Writes `text` on the row containing `y`, anchored at `x`.
    pub fn annotate(&mut self, x: f64, y: f64, text: &str, c: Color, align: HAlign) {
        if !self.contains(x, y) {
            return;
        }
        let at = self.locate(self.to_px(x).floor() as i64, self.to_py(y).floor() as i64);
        let Some((i, _, _)) = at else { return };
        let (row, col) = (i / self.cols, (i % self.cols) as i64);
        let n = text.chars().count() as i64;
        let start = match align {
            HAlign::Left => col,
            HAlign::Center => col - n / 2,
            HAlign::Right => col - n + 1,
        };
        for (k, ch) in text.chars().enumerate() {
            let col = start + k as i64;
            if (0..self.cols as i64).contains(&col) {
                let cell = &mut self.cells[row * self.cols + col as usize];
                cell.glyph = Some(ch);
                cell.color = c.code();
            }
        }
    }

    pub fn is_blank(&self, row: usize, col: usize) -> bool {
        let c = &self.cells[row * self.cols + col];
        c.bits == 0 && c.glyph.is_none()
    }

    pub(crate) fn print_row(&self, out: &mut String, color: bool, row: usize) {
        if self.kind == CanvasKind::Heatmap {
            let code = |r: usize, c: usize| {
                let v = self.cells[r * self.cols + c].color;
                if v == NONE { color::THRESHOLD } else { v }
            };
            for c in 0..self.cols {
                let (top, bottom) = (2 * row, 2 * row + 1);
                if bottom < self.rows {
                    color::paint_fg_bg(out, color, code(bottom, c), Some(code(top, c)), "▄");
                } else {
                    color::paint_fg_bg(out, color, code(top, c), None, "▄");
                }
            }
            return;
        }
        let peak = if self.kind == CanvasKind::Density {
            self.cells.iter().map(|c| (self.dscale)(c.bits as f64)).fold(0.0, f64::max)
        } else {
            0.0
        };
        let mut buf = [0u8; 4];
        for cell in &self.cells[row * self.cols..(row + 1) * self.cols] {
            let ch = cell.glyph.unwrap_or_else(|| self.glyph(cell.bits, peak));
            color::paint(out, color, cell.color, ch.encode_utf8(&mut buf));
        }
    }

    fn glyph(&self, bits: u32, peak: f64) -> char {
        match self.kind {
            CanvasKind::Braille => {
                const DOTS: [u32; 8] = [0x01, 0x08, 0x02, 0x10, 0x04, 0x20, 0x40, 0x80];
                let v = (0..8).filter(|i| bits >> i & 1 == 1).map(|i| DOTS[i]).sum::<u32>();
                char::from_u32(0x2800 + v).unwrap()
            }
            CanvasKind::Block => [
                ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
            ][bits as usize],
            CanvasKind::Dot => [' ', '\'', '.', ':'][bits as usize],
            CanvasKind::Octant => OCTANTS[bits as usize],
            CanvasKind::Ascii => ascii_glyph(bits),
            CanvasKind::Density => {
                const SHADES: [char; 5] = [' ', '░', '▒', '▓', '█'];
                if bits == 0 {
                    return ' ';
                }
                let t = (self.dscale)(bits as f64) / peak * 4.0;
                SHADES[(t.round() as usize).clamp(0, 4)]
            }
            CanvasKind::Heatmap => unreachable!(),
        }
    }
}

include!("glyphs.rs");
