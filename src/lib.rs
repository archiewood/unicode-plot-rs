//! Terminal plots, reimplemented from the behaviour pinned down by the
//! UnicodePlots.jl test suite and its golden files.
//!
//! ```
//! use unicodeplots::*;
//! let mut p = lineplot(&[-1., 1., 3.], &[2., 0., -5.], Options::default(), Series::named("a"));
//! p.line(&[0., 1.], &[0., 1.], Series::named("b"));
//! println!("{}", p.render(true));
//! ```
mod canvas;
mod color;
mod graphics;
mod interface;
mod plot;
mod text;

pub use canvas::{Canvas, CanvasKind};
pub use color::{blend, complement, set_color_mode, Color, ColorMode};
pub use graphics::{Area, Bars, Boxes};
pub use interface::*;
pub use plot::{Border, HAlign, Limits, Options, Plot, Pos};
pub use text::{nice_repr, superscript, Scale};
