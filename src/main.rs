use std::io::{IsTerminal, Read, Write};
use std::process::exit;
use unicodeplots::*;

const HELP: &str = "\
Plot CSV, TSV or whitespace separated data in the terminal.

Usage: unicode-plot <KIND> [OPTIONS] [FILE]

Reads standard input when FILE is missing or '-'.

Kinds:
  line, scatter  One column: values. More: x, then one series per column
  density        One column: values. Two: x and y
  bar            Label and value columns
  hist           Distribution of the first column
  box            One box per column

Options:
  -t, --title TEXT      Title
  -x, --xlabel TEXT     Label below the plot
  -y, --ylabel TEXT     Label left of the plot
  -w, --width N         Plot width in characters [default: 40]
  -h, --height N        Plot height in characters [default: 15]
  -n, --bins N          Approximate number of histogram bins
  -d, --delimiter CHAR  Column separator [default: tab, comma or whitespace, detected]
  -H, --header          First row holds names [default: detected]
      --no-header       First row holds data
      --canvas NAME     braille, octant, block, ascii or dot [default: braille]
      --color WHEN      auto, always or never [default: auto]
      --help            Print this help
  -V, --version         Print the version
";

type Res<T> = Result<T, String>;

#[derive(Default)]
struct Args {
    kind: String,
    file: Option<String>,
    title: String,
    xlabel: String,
    ylabel: String,
    width: Option<usize>,
    height: Option<usize>,
    bins: Option<usize>,
    delimiter: Option<char>,
    header: Option<bool>,
    canvas: CanvasKind,
    color: Option<bool>,
}

fn count(flag: &str, v: String) -> Res<Option<usize>> {
    match v.parse() {
        Ok(n @ 1..=10_000) => Ok(Some(n)),
        _ => Err(format!("{flag} needs a whole number from 1 to 10000, got '{v}'")),
    }
}

fn parse_args(args: impl Iterator<Item = String>) -> Res<Args> {
    let mut a = Args::default();
    let mut args = args;
    let mut positional = vec![];
    while let Some(arg) = args.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (arg, None),
        };
        let has_inline = inline.is_some();
        let mut value = || inline.clone().or_else(|| args.next()).ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "-t" | "--title" => a.title = value()?,
            "-x" | "--xlabel" => a.xlabel = value()?,
            "-y" | "--ylabel" => a.ylabel = value()?,
            "-w" | "--width" => a.width = count(&flag, value()?)?,
            "-h" | "--height" => a.height = count(&flag, value()?)?,
            "-n" | "--bins" => a.bins = count(&flag, value()?)?,
            "-d" | "--delimiter" => {
                let v = value()?;
                let v = if v == "\\t" { "\t" } else { &v };
                let mut chars = v.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => a.delimiter = Some(c),
                    _ => return Err("--delimiter needs a single character".into()),
                }
            }
            "--canvas" => {
                a.canvas = match value()?.as_str() {
                    "braille" => CanvasKind::Braille,
                    "octant" => CanvasKind::Octant,
                    "block" => CanvasKind::Block,
                    "ascii" => CanvasKind::Ascii,
                    "dot" => CanvasKind::Dot,
                    v => return Err(format!("unknown canvas '{v}'")),
                }
            }
            "--color" => {
                a.color = match value()?.as_str() {
                    "auto" => None,
                    "always" => Some(true),
                    "never" => Some(false),
                    v => return Err(format!("--color is auto, always or never, not '{v}'")),
                }
            }
            _ if has_inline => return Err(format!("unknown option '{flag}'")),
            "-H" | "--header" => a.header = Some(true),
            "--no-header" => a.header = Some(false),
            "--help" => {
                emit(HELP);
                exit(0)
            }
            "-V" | "--version" => {
                emit(concat!("unicode-plot ", env!("CARGO_PKG_VERSION"), "\n"));
                exit(0)
            }
            f if f.len() > 1 && f.starts_with('-') => return Err(format!("unknown option '{f}'")),
            _ => positional.push(flag),
        }
    }
    let mut positional = positional.into_iter();
    a.kind = positional.next().ok_or("missing plot kind")?;
    a.file = positional.next().filter(|f| f != "-");
    match positional.next() {
        Some(extra) => Err(format!("unexpected argument '{extra}'")),
        None => Ok(a),
    }
}

/// Splits one line; double quotes protect delimiters and `""` is a quote.
fn split(line: &str, delimiter: Option<char>) -> Vec<String> {
    let Some(d) = delimiter else {
        return line.split_whitespace().map(String::from).collect();
    };
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let cell = out.last_mut().unwrap();
        if c == '"' && quoted && chars.peek() == Some(&'"') {
            cell.push('"');
            chars.next();
        } else if c == '"' && (quoted || cell.trim().is_empty()) {
            quoted = !quoted;
        } else if c == d && !quoted {
            out.push(String::new());
        } else {
            cell.push(c);
        }
    }
    out.iter().map(|c| c.trim().to_string()).collect()
}

fn is_missing(s: &str) -> bool {
    matches!(s.to_ascii_lowercase().as_str(), "" | "na" | "n/a" | "nan" | "null")
}

/// A numeric cell; missing ones are NaN.
fn number(s: &str) -> Option<f64> {
    if is_missing(s) { Some(f64::NAN) } else { s.parse().ok() }
}

struct Table {
    names: Vec<String>,
    rows: Vec<Vec<String>>,
    /// Line number of each row in the input.
    lines: Vec<usize>,
}

impl Table {
    fn parse(text: &str, a: &Args) -> Res<Table> {
        let text = text.trim_start_matches('\u{feff}');
        let content: Vec<_> = text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()).collect();
        let first = content.first().ok_or("no input data")?.1;
        let delimiter = a.delimiter.or_else(|| ['\t', ','].into_iter().find(|&c| first.contains(c)));
        let delimiter = delimiter.filter(|&d| d != ' ');
        let mut lines: Vec<usize> = content.iter().map(|(i, _)| i + 1).collect();
        let mut rows: Vec<_> = content.iter().map(|(_, l)| split(l, delimiter)).collect();
        // The label column of a bar plot says nothing about the header.
        let skip = usize::from(a.kind == "bar");
        let header = a.header.unwrap_or_else(|| rows[0].iter().skip(skip).any(|c| number(c).is_none()));
        let names = if header { rows.remove(0) } else { vec![] };
        if header {
            lines.remove(0);
        }
        if rows.is_empty() {
            return Err("no data below the header".into());
        }
        Ok(Table { names, rows, lines })
    }
    fn width(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }
    fn name(&self, i: usize) -> &str {
        self.names.get(i).map_or("", String::as_str)
    }
    fn column(&self, i: usize) -> Res<Vec<f64>> {
        let cell = |(row, line): (&Vec<String>, &usize)| {
            let s = row.get(i).map_or("", String::as_str);
            number(s).ok_or(format!("line {line}, column {}: '{s}' is not a number", i + 1))
        };
        self.rows.iter().zip(&self.lines).map(cell).collect()
    }
}

fn need_finite(v: &[f64], what: &str) -> Res<()> {
    if v.iter().any(|v| v.is_finite()) { Ok(()) } else { Err(format!("{what} has no numbers")) }
}

fn draw(a: &Args, t: &Table) -> Res<Plot> {
    let options = |base: Options| Options {
        title: a.title.clone(),
        xlabel: a.xlabel.clone(),
        ylabel: a.ylabel.clone(),
        width: a.width.unwrap_or(base.width),
        height: a.height.unwrap_or(base.height),
        canvas: a.canvas,
        ..base
    };
    let or_name = |label: &mut String, i: usize| {
        if label.is_empty() {
            *label = t.name(i).to_string();
        }
    };
    match a.kind.as_str() {
        "line" | "scatter" | "density" => {
            let density = a.kind == "density";
            let mut o = options(Options::default());
            if density {
                o.canvas = CanvasKind::Density;
                o.grid = false;
                if t.width() > 2 {
                    return Err("density takes at most two columns".into());
                }
            }
            let single = t.width() == 1;
            let x: Vec<f64> = if single { (1..=t.rows.len()).map(|i| i as f64).collect() } else { t.column(0)? };
            need_finite(&x, "the x column")?;
            let series = (usize::from(!single)..t.width())
                .map(|i| Ok((t.name(i), t.column(i)?)))
                .collect::<Res<Vec<_>>>()?;
            let all: Vec<f64> = series.iter().flat_map(|s| s.1.iter().copied()).collect();
            need_finite(&all, "the data")?;
            if !single {
                or_name(&mut o.xlabel, 0);
            }
            if series.len() == 1 {
                or_name(&mut o.ylabel, usize::from(!single));
            }
            let mut p = plot_for(&x, &all, &o);
            for (name, y) in &series {
                let s = Series::named(if series.len() > 1 { name } else { "" });
                if a.kind == "line" { p.line(&x, y, s) } else { p.scatter(&x, y, s) };
            }
            Ok(p)
        }
        "bar" => {
            if t.width() < 2 {
                return Err("bar needs a label and a value column".into());
            }
            let mut o = options(bar_options());
            or_name(&mut o.xlabel, 1);
            let v = t.column(1)?;
            if let Some(i) = v.iter().position(|v| !v.is_finite() || *v < 0.0) {
                return Err(format!("line {}: bar values must be numbers of at least 0", t.lines[i]));
            }
            let labels: Vec<&str> = t.rows.iter().map(|r| r[0].as_str()).collect();
            Ok(barplot(&labels, &v, o, BarStyle::default(), Series::default()))
        }
        "hist" => {
            let v: Vec<f64> = t.column(0)?.into_iter().filter(|v| v.is_finite()).collect();
            need_finite(&v, "the first column")?;
            let mut o = options(histogram_options());
            or_name(&mut o.title, 0);
            Ok(histogram(&Histogram::fit(&v, a.bins, false), o, BarStyle::default(), Series::default()))
        }
        "box" => {
            let cols = (0..t.width()).map(|i| t.column(i)).collect::<Res<Vec<_>>>()?;
            for (i, c) in cols.iter().enumerate() {
                need_finite(c, &format!("column {}", i + 1))?;
            }
            let series: Vec<(&str, &[f64])> = cols.iter().enumerate().map(|(i, c)| (t.name(i), &c[..])).collect();
            Ok(boxplot(&series, &[], options(box_options())))
        }
        k => Err(format!("unknown plot kind '{k}'")),
    }
}

fn read(file: Option<&str>) -> Res<String> {
    let mut bytes = vec![];
    match file {
        Some(f) => bytes = std::fs::read(f).map_err(|e| format!("{f}: {e}"))?,
        None => {
            std::io::stdin().read_to_end(&mut bytes).map_err(|e| format!("standard input: {e}"))?;
        }
    }
    String::from_utf8(bytes).map_err(|_| "input is not UTF-8 text".into())
}

/// Ignores failures, so that `| head` ends quietly.
fn emit(s: &str) {
    let _ = std::io::stdout().write_all(s.as_bytes());
}

fn run() -> Res<()> {
    let a = parse_args(std::env::args().skip(1))?;
    if !["line", "scatter", "density", "bar", "hist", "box"].contains(&a.kind.as_str()) {
        return Err(format!("unknown plot kind '{}'", a.kind));
    }
    let t = Table::parse(&read(a.file.as_deref())?, &a)?;
    let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let color = a.color.unwrap_or(!no_color && std::io::stdout().is_terminal());
    // Only blended colours are RGB; most terminals do 256 colours.
    if !std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit") {
        set_color_mode(ColorMode::Ansi256);
    }
    emit(&(draw(&a, &t)?.render(color) + "\n"));
    Ok(())
}

fn main() {
    if std::env::args().len() == 1 && std::io::stdin().is_terminal() {
        return emit(HELP);
    }
    if let Err(e) = run() {
        eprintln!("unicode-plot: {e}\nTry 'unicode-plot --help'.");
        exit(2);
    }
}
