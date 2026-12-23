//! Rebuilds the plots of the upstream test files and compares them byte for
//! byte with the upstream golden files, in both colour modes.
mod support;
use support::StableRng;
use unicodeplots::*;

const NAN: f64 = f64::NAN;

struct Run {
    dir: String,
    seen: std::collections::BTreeSet<String>,
    failed: Vec<String>,
}

impl Run {
    fn check(&mut self, name: &str, got: String) {
        let path = format!("{}/{name}.txt", self.dir);
        let want = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        self.seen.insert(name.to_string());
        if got.trim_end_matches('\n') != want.trim_end_matches('\n') {
            if let Ok(out) = std::env::var("GOLDEN_OUT") {
                let p = format!("{out}/{name}.txt");
                std::fs::create_dir_all(std::path::Path::new(&p).parent().unwrap()).unwrap();
                std::fs::write(p, &got).unwrap();
            }
            self.failed.push(name.to_string());
        }
    }
    fn show(&mut self, name: &str, p: &Plot) {
        self.check(name, p.render(true));
    }
}

fn opt() -> Options {
    Options::default()
}
fn named(n: &str) -> Series {
    Series::named(n)
}
fn auto() -> Series {
    Series::default()
}
fn col(c: Color) -> Series {
    auto().color(c)
}
fn range(a: i32, b: i32) -> Vec<f64> {
    (a..=b).map(f64::from).collect()
}
fn map(v: &[f64], f: impl Fn(f64) -> f64) -> Vec<f64> {
    v.iter().map(|&x| f(x)).collect()
}

const X: [f64; 5] = [-1., 1., 3., 3., -1.];
const Y: [f64; 5] = [2., 0., -5., 2., -5.];

fn labelled() -> Options {
    Options { title: "Scatter".into(), xlabel: "x".into(), ylabel: "y".into(), ..opt() }
}

fn lineplots(r: &mut Run) {
    r.show("lineplot/default", &lineplot(&X, &Y, opt(), auto()));
    r.show("lineplot/y_only", &lineplot(&range(1, 5), &Y, opt(), auto()));
    r.show("lineplot/range1", &lineplot(&range(1, 5), &range(6, 10), opt(), auto()));
    r.show("lineplot/range2", &lineplot(&range(11, 15), &range(6, 10), opt(), auto()));
    r.show("lineplot/scale1", &lineplot(&map(&X, |x| x * 1e3 + 15.), &map(&Y, |y| y * 1e-3 - 15.), opt(), auto()));
    r.show("lineplot/scale2", &lineplot(&map(&X, |x| x * 1e-3 + 15.), &map(&Y, |y| y * 1e3 - 15.), opt(), auto()));
    let (tx, ty) = ([-1., 2., 3., 7e5], [1., 2., 9., 4e6]);
    r.show("lineplot/scale3", &lineplot(&tx, &ty, opt(), auto()));
    r.show("lineplot/scale3_small", &lineplot(&tx, &ty, Options { height: 5, width: 18, ..opt() }, auto()));

    let mut p = lineplot(&range(1, 5), &Y, opt(), auto());
    p.abline(-3., 1., auto());
    r.show("lineplot/slope1", &p);
    p.abline(-4., 0.5, named("foo").color(Color::Cyan));
    r.show("lineplot/slope2", &p);

    let sin = |x: f64| x.sin();
    let cos = |x: f64| x.cos();
    let (s, c) = (named("sin(x)"), named("cos(x)"));
    let mut p = functionplot(-10., 10., &[(s.clone(), &sin)], opt());
    r.show("lineplot/sin", &p);
    p.function(None, cos, c.clone());
    r.show("lineplot/sincos", &p);
    let mut p = functionplot(-0.5, 6., &[(s.clone(), &sin)], opt());
    r.show("lineplot/sin2", &p);
    p.function(None, cos, c.clone());
    r.show("lineplot/sincos2", &p);
    p.function(Some((2.5, 3.5)), |x| x.tan(), named("tan(x)"));
    r.show("lineplot/sincostan2", &p);
    r.show("lineplot/sincos3", &functionplot(-0.5, 3., &[(s.clone(), &sin), (c.clone(), &cos)], opt()));
    let tmp = [-0.5, 0.6, 1.4, 2.5];
    let fo = Options { xlabel: "x".into(), ylabel: "f(x)".into(), ..opt() };
    let mut p = lineplot(&tmp, &map(&tmp, sin), fo, s.clone());
    r.show("lineplot/sin4", &p);
    p.line(&tmp, &map(&tmp, cos), c.clone());
    r.show("lineplot/sincos4", &p);
    let o = Options {
        title: "Funs".into(),
        ylabel: "f".into(),
        xlabel: "num".into(),
        xlim: Some((-0.5, 2.5)),
        ylim: Some((-0.9, 1.2)),
        ..opt()
    };
    let fs: [(Series, &dyn Fn(f64) -> f64); 2] =
        [(named("s").color(Color::Red), &sin), (named("c").color(Color::Yellow), &cos)];
    r.show("lineplot/sincos_parameters", &functionplot(-0.5, 3., &fs, o));

    let o = Options { xlim: Some((-1.5, 3.5)), ylim: Some((-5.5, 2.5)), ..opt() };
    r.show("lineplot/limits", &lineplot(&X, &Y, o.clone(), auto()));
    r.show("scatterplot/limits", &scatterplot(&X, &Y, o, auto()));
    let o = Options { grid: false, ..opt() };
    r.show("lineplot/nogrid", &lineplot(&X, &Y, o.clone(), auto()));
    r.show("scatterplot/nogrid", &scatterplot(&X, &Y, o, auto()));
    r.show("lineplot/blue", &lineplot(&X, &Y, opt(), named("points1").color(Color::Ansi(20))));
    let mut p = lineplot(&X, &Y, labelled(), named("points1"));
    r.show("lineplot/parameters1", &p);
    p.line(&range(1, 3), &[0.5, 1., 1.5], named("points2"));
    r.show("lineplot/parameters2", &p);
    p.line(&[-0.5, 0.5, 1.5], &[0.5, 1., 1.5], named("points3"));
    r.show("lineplot/parameters3", &p);
    r.check("lineplot/nocolor", p.render(false));
    let o = Options { title: "Scatter".into(), canvas: CanvasKind::Dot, height: 5, width: 10, ..opt() };
    r.show("lineplot/canvassize", &lineplot(&X, &Y, o.clone(), auto()));
    r.show("scatterplot/canvassize", &scatterplot(&X, &Y, o, auto()));

    let (sx, sy) = ([1., 2., 4., 7., 8.], [1., 3., 4., 2., 7.]);
    r.show("lineplot/stairs_pre", &stairs(&sx, &sy, Step::Pre, opt(), auto()));
    r.show("lineplot/stairs_post", &stairs(&sx, &sy, Step::Post, opt(), auto()));
    let o = Options { title: "Foo".into(), xlabel: "x".into(), ..opt() };
    let mut p = stairs(&sx, &sy, Step::Post, o, named("1").color(Color::Red));
    p.step(&map(&sx, |x| x - 0.2), &map(&sy, |y| y + 1.5), Step::Post, named("2"));
    r.show("lineplot/stairs_parameters", &p);
    p.step(&sx, &sy, Step::Pre, named("3"));
    r.show("lineplot/stairs_parameters2", &p);
    r.check("lineplot/stairs_parameters2_nocolor", p.render(false));
    r.show("lineplot/stairs_edgecase", &stairs(&sx, &[1., 3., 4., 2., 7000.], Step::Post, opt(), auto()));
    let mut p = stairs(&sx, &sy, Step::Post, Options { width: 20, ..opt() }, auto());
    for (a, b, c) in [(Pos::TopLeft, Pos::Top, Pos::TopRight), (Pos::BottomLeft, Pos::Bottom, Pos::BottomRight)] {
        p.label(a, "Hello", Color::Normal).label(b, "how are", Color::Normal).label(c, "you?", Color::Normal);
    }
    p.abline(1., 0.5, auto());
    r.show("lineplot/squeeze_annotations", &p);

    let v: Vec<f64> = (1..=100).map(|i| 10. * i as f64).collect();
    for (name, s) in [("ln", Scale::Ln), ("log2", Scale::Log2), ("log10", Scale::Log10)] {
        let o = Options { xscale: s, yscale: s, ..opt() };
        r.show(&format!("lineplot/{name}_scale"), &lineplot(&v, &v, o, auto()));
    }
    let cube = Scale::Custom(|x| x * x * x);
    let v = range(1, 10);
    r.show("lineplot/custom_xscale_x^3", &lineplot(&v, &v, Options { xscale: cube, ..opt() }, auto()));
    r.show("lineplot/custom_yscale_x^3", &lineplot(&v, &v, Options { yscale: cube, ..opt() }, auto()));
    let log = Scale::Custom(f64::log10);
    r.show("lineplot/custom_xyscale_log10", &lineplot(&v, &v, Options { xscale: log, yscale: log, ..opt() }, auto()));

    let mut p = lineplot(&[0., 1.], &[0., 1.], opt(), named("head").color(Color::Red).arrow(Arrow::Head, 0.));
    p.line(&[0., 1.], &[1., 0.], named("tail").color(Color::Green).arrow(Arrow::Tail, 0.));
    p.line(&[0., 1.], &[0.5, 0.5], named("both").color(Color::Blue).arrow(Arrow::Both, 0.));
    r.show("lineplot/arrows", &p);
    let x: Vec<f64> = (0..20).map(|i| 1. + i as f64 / 19.).collect();
    let mut p = lineplot(
        &x,
        &[0.; 20],
        Options { ylim: Some((-1., 5.)), ..opt() },
        named("5%").arrow(Arrow::Head, 0.05),
    );
    for (i, (f, n)) in [(0.1, "10%"), (0.15, "15%"), (0.2, "20%"), (0.25, "25%")].into_iter().enumerate() {
        p.line(&x, &[i as f64 + 1.; 20], named(n).arrow(Arrow::Head, f));
    }
    r.show("lineplot/arrows_fractions", &p);

    let mut p = plot_for(&[-1., 7.], &[-1., 9.], &opt());
    p.line(&[-1., 2.], &[-1., 2.], col(Color::Red));
    p.line(&[2., 3.], &[2., 9.], col(Color::Green));
    p.line(&[3., 7.], &[9., 4.], col(Color::Blue));
    r.show("lineplot/color_vector", &p);

    let x = range(0, 10);
    let ys = |a: i32| range(a, a + 10);
    let rev = |a: i32| ys(a).into_iter().rev().collect::<Vec<_>>();
    let lims = Options { ylim: Some((-2., 16.)), ..opt() };
    let series = [ys(-2), ys(2), ys(6), rev(-4), rev(8)];
    for (file, names, colors) in [
        ("matrix_auto", ["y1", "y2", "y3", "y1", "y2"], [Color::Auto; 5]),
        (
            "matrix_parameters",
            ["1", "2", "3", "4", "5"],
            [Color::Red, Color::Green, Color::Blue, Color::Yellow, Color::Cyan],
        ),
    ] {
        let mut p = plot_for(&x, &x, &lims);
        for i in 0..5 {
            p.line(&x, &series[i], named(names[i]).color(colors[i]));
        }
        r.show(&format!("lineplot/{file}"), &p);
    }

    let mut p = plot_for(&[NAN], &[NAN], &Options { xlim: Some((0., 8.)), ylim: Some((0., 8.)), ..opt() });
    for v in [2., 6.] {
        p.line(&[v, v], &[2., 6.], col(Color::Red));
    }
    for v in [2., 6.] {
        p.line(&[2., 6.], &[v, v], col(Color::White));
    }
    p.line(&[0., 8.], &[7., 7.], auto());
    p.line(&[1., 1.], &[0., 8.], auto());
    r.show("lineplot/hvline", &p);

    let tau = std::f64::consts::PI;
    let tan = |x: f64| x.tan();
    let fs: [(Series, &dyn Fn(f64) -> f64); 3] = [(c.clone(), &cos), (s.clone(), &sin), (named("tan(x)"), &tan)];
    r.show("issues/cos_sin_tan", &functionplot(-tau / 2., 2. * tau, &fs, opt()));
    let mut p = scatterplot(&range(1, 5), &[1., 2., 3., 2., 1.], opt(), auto().marker('⚬'));
    p.line(&[1., 1., 2., 2., 3., 3., 4., 4., 5.], &[1., 2., 2., 3., 3., 2., 2., 1., 1.], auto());
    r.show("issues/steps", &p);
}

fn scatterplots(r: &mut Run) {
    r.show("scatterplot/default", &scatterplot(&X, &Y, opt(), auto()));
    r.show("scatterplot/y_only", &scatterplot(&range(1, 5), &Y, opt(), auto()));
    r.show("scatterplot/range1", &scatterplot(&range(1, 5), &range(6, 10), opt(), auto()));
    r.show("scatterplot/range2", &scatterplot(&range(11, 15), &range(6, 10), opt(), auto()));
    r.show("scatterplot/scale1", &scatterplot(&map(&X, |x| x * 1e3 + 15.), &map(&Y, |y| y * 1e-3 - 15.), opt(), auto()));
    r.show("scatterplot/scale2", &scatterplot(&map(&X, |x| x * 1e-3 + 15.), &map(&Y, |y| y * 1e3 - 15.), opt(), auto()));
    let m = -1.2796649117521434e218;
    let o = Options { xlim: Some((1., 1.)), ylim: Some((m, -m)), ..opt() };
    r.show("scatterplot/scale3", &scatterplot(&[1.], &[m], o, auto()));
    r.show("scatterplot/blue", &scatterplot(&X, &Y, opt(), named("points1").color(Color::Blue)));
    let mut p = scatterplot(&X, &Y, labelled(), named("points1"));
    r.show("scatterplot/parameters1", &p);
    p.scatter(&range(1, 3), &[0.5, 1., 1.5], named("points2"));
    r.show("scatterplot/parameters2", &p);
    p.scatter(&[-0.5, 0.5, 1.5], &[0.5, 1., 1.5], named("points3"));
    r.show("scatterplot/parameters3", &p);
    r.check("scatterplot/nocolor", p.render(false));

    let mut p = plot_for(&X, &Y, &Options { title: "Vector of markers".into(), ..opt() });
    let colors = [Color::Red, Color::Green, Color::Yellow, Color::Blue, Color::Cyan];
    for (i, m) in "⚬!.★|".chars().enumerate() {
        p.dot(X[i], Y[i], Some(m), colors[i]);
    }
    r.show("scatterplot/markers_vector", &p);
    let n = range(1, 20);
    let mut p = plot_for(&n, &n, &Options { title: "Supported markers".into(), ..opt() });
    for (x, m) in n.iter().zip("⚬▫◇⬡✚✖△▽▷◁⬠✦★✶✴|―+⨯".chars()) {
        p.dot(*x, *x, Some(m), Color::Green);
    }
    for k in ["Braille", "Octant", "Dot", "Ascii"] {
        r.show(&format!("scatterplot/markers_{k}Canvas"), &p);
    }
    let x = range(1, 3);
    let o = Options { ylim: Some((0., 8.)), ..opt() };
    let ys = [[0., 2., 4.], [4., 6., 8.], [3.; 3], [5.; 3]];
    let mut p = plot_for(&x, &x, &o);
    for (i, y) in ys.iter().enumerate() {
        let s = named(["y1", "y2", "y3", "y4"][i]);
        p.scatter(&x, y, if i < 2 { s } else { s.marker('⬠') });
    }
    r.show("scatterplot/matrix_auto", &p);
    let mut p = plot_for(&x, &x, &o);
    let colors = [Color::Red, Color::Green, Color::Yellow, Color::Cyan];
    for (i, m) in "△▫⚬✚".chars().enumerate() {
        p.scatter(&x, &ys[i], named(&(i + 1).to_string()).color(colors[i]).marker(m));
    }
    r.show("scatterplot/matrix_parameters", &p);
}

fn barplots(r: &mut Run) {
    let bar = |l: &[&str], v: &[f64], s: Series| barplot(l, v, bar_options(), BarStyle::default(), s);
    let mut p = bar(&["bar", "foo"], &[23., 37.], auto());
    r.show("barplot/default", &p);
    r.check("barplot/nocolor", p.render(false));
    p.bars(&["zoom"], &[90.], col(Color::Green));
    r.show("barplot/default2", &p);
    r.show("barplot/default_mixed", &bar(&["2.1", "bar", "foo"], &[10., 23., 37.], auto()));
    let mut p = bar(&["2", "3", "4", "5", "6"], &range(11, 15), auto());
    r.show("barplot/ranges", &p);
    p.bars(&["9", "10"], &[20., 21.], col(Color::Green));
    r.show("barplot/ranges2", &p);
    let (l, v) = (["a", "b", "c", "d", "e"], [0., 1., 10., 100., 1000.]);
    let o = Options { title: "Logscale Plot".into(), xscale: Scale::Log10, ..bar_options() };
    r.show("barplot/log10", &barplot(&l, &v, o.clone(), BarStyle::default(), auto()));
    let o = Options { xlabel: "custom label".into(), ..o };
    r.show("barplot/log10_label", &barplot(&l, &v, o, BarStyle::default(), auto()));
    let (l, v) = (["Paris", "New York", "Moskau", "Madrid"], [2.244, 8.406, 11.92, 3.165]);
    let base = Options { title: "Relative sizes of cities".into(), xlabel: "population [in mil]".into(), ..bar_options() };
    let o = Options { margin: 7, padding: 3, ..base.clone() };
    r.show("barplot/parameters1", &barplot(&l, &v, o.clone(), BarStyle::default(), col(Color::Blue)));
    let o = Options { labels: false, ..o };
    r.show("barplot/parameters1_nolabels", &barplot(&l, &v, o, BarStyle::default(), col(Color::Rgb(0, 0, 255))));
    let o = Options { border: Border::Solid, width: 60, ..base };
    let st = BarStyle { symbols: Some(vec!['=']), ..Default::default() };
    r.show("barplot/parameters2", &barplot(&l, &v, o, st, col(Color::Yellow)));
    r.show("barplot/edgecase_zeros", &bar(&["5", "4", "3", "2", "1"], &[0.; 5], auto()));
    r.show("barplot/edgecase_onelarge", &bar(&["a", "b", "c", "d"], &[1., 1., 1., 1e6], auto()));
    r.show("barplot/col1", &bar(&["B", "A"], &[2., 1.], col(Color::Ansi(9))));
    r.show("barplot/col2", &bar(&["B", "A"], &[2., 1.], col(Color::Rgb(200, 50, 0))));
    let mut p = bar(&[], &[], col(Color::Red));
    let colors = [Color::Red, Color::Green, Color::Blue, Color::Yellow, Color::Normal];
    for (i, l) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
        p.bars(&[l], &[[20., 30., 60., 50., 40.][i]], col(colors[i]));
    }
    r.show("barplot/colors", &p);
    let st = BarStyle { maximum: Some(10.), ..Default::default() };
    let mut p = barplot(&["1", "2", "3"], &range(1, 3), bar_options(), st, named("1ˢᵗ series").color(Color::Blue));
    r.show("barplot/maximum_series1", &p);
    p.bars(&["4", "5", "6"], &[6., 1., 10.], named("2ⁿᵈ series").color(Color::Red));
    r.show("barplot/maximum_series2", &p);
    let l = ["I need a\nbreak", "I don't but could", "Hello", "Again"];
    r.show("issues/barplot_nl", &bar(&l, &[30., 40., 20., 10.], auto()));
}

fn graphics(r: &mut Run) {
    let row = |a: &Area, i| {
        let mut s = String::new();
        a.print_row(&mut s, true, i);
        s
    };
    let evens = [0., 2., 4., 6., 8., 10.];
    let mut b = Bars::new(&evens, 30, Color::Green);
    let a = Area::Bars(b.clone());
    r.check("graphics/bar_print_row", row(&a, 2));
    r.check("graphics/bar_print", a.print(true));
    r.check("graphics/bar_print_nocolor", a.print(false));
    r.check("graphics/bar_show", a.show(true));
    r.check("graphics/bar_show_nocolor", a.show(false));
    b.push(3., Color::Green);
    r.check("graphics/bar_addrow_scalar", Area::Bars(b.clone()).show(true));
    b.push(50., Color::Green);
    b.push(7., Color::Green);
    r.check("graphics/bar_addrow_vector", Area::Bars(b.clone()).show(true));
    b.push(25., Color::Blue);
    b.push(12., Color::Red);
    r.check("graphics/bar_addrow_vector_colors", Area::Bars(b).show(true));
    let bar = |v: &[f64], w| Bars::new(v, w, Color::Green);
    r.check("graphics/bar_empty", Area::Bars(bar(&[0., 0.], 20)).show(true));
    r.check("graphics/bar_blue", Area::Bars(Bars::new(&[1., 1.], 20, Color::Blue)).show(true));
    let mut b = bar(&[0., 1., 10., 100., 1000.], 20);
    b.scale = Scale::Log10;
    r.check("graphics/bar_log10", Area::Bars(b).show(true));
    let mut b = bar(&[0., 1., 10.], 20);
    b.symbols = vec!['#'];
    r.check("graphics/bar_symb", Area::Bars(b).show(true));
    r.check("graphics/bar_short", Area::Bars(bar(&[0., 1., 9.], 1)).show(true));
    r.check("graphics/bar_short2", Area::Bars(bar(&[0., 1., 1e5], 1)).show(true));

    let d = [1., 2., 2., 4., 5., 6.];
    let bx = |v: &[f64], w, l| Boxes::new(v, w, Color::Green, l);
    let mut b = bx(&d, 30, None);
    let a = Area::Boxes(b.clone());
    r.check("graphics/box_print_row", row(&a, 2));
    r.check("graphics/box_print", a.print(true));
    r.check("graphics/box_print_nocolor", a.print(false));
    r.check("graphics/box_show", a.show(true));
    r.check("graphics/box_show_nocolor", a.show(false));
    b.push(&[3., 3., 2., 4., 0., 1.], Color::Green);
    r.check("graphics/box_addseries", Area::Boxes(b.clone()).show(true));
    b.push(&[2.; 3], Color::Green);
    r.check("graphics/box_addseries_small", Area::Boxes(b).show(true));
    r.check("graphics/box_empty", Area::Boxes(bx(&[0., 0.], 20, None)).show(true));
    r.check("graphics/box_blue", Area::Boxes(Boxes::new(&[1., 2.], 20, Color::Blue, None)).show(true));
    r.check("graphics/box_short", Area::Boxes(bx(&[0., 1., 9.], 1, None)).show(true));
    r.check("graphics/box_minmax1", Area::Boxes(bx(&d, 30, Some((2., 8.)))).show(true));
    r.check("graphics/box_minmax2", Area::Boxes(bx(&d, 30, Some((0., 7.)))).show(true));
}

fn boxplots(r: &mut Run) {
    let d = range(1, 5);
    let e = range(2, 9);
    r.show("boxplot/default", &boxplot(&[("", &d)], &[], box_options()));
    r.show("boxplot/default_name", &boxplot(&[("series1", &d)], &[], box_options()));
    let o = Options {
        xlim: Some((-1., 8.)),
        title: "Test".into(),
        width: 50,
        border: Border::Solid,
        xlabel: "foo".into(),
        ..opt()
    };
    let p = boxplot(&[("series1", &d)], &[Color::Blue], o);
    r.show("boxplot/default_parameters", &p);
    r.check("boxplot/default_parameters_nocolor", p.render(false));
    for (i, m) in [5., 6., 10., 20., 40.].into_iter().enumerate() {
        let o = Options { xlim: Some((0., m)), ..box_options() };
        r.show(&format!("boxplot/scale{}", i + 1), &boxplot(&[("", &d)], &[], o));
    }
    let o = Options { title: "Multi-series".into(), xlabel: "foo".into(), ..box_options() };
    let mut p = boxplot(&[("one", &d), ("two", &e)], &[Color::Yellow], o);
    r.show("boxplot/multi1", &p);
    p.boxes("one more", &[-1., 2., 3., 4., 11.], None);
    r.show("boxplot/multi2", &p);
    p.boxes("last one", &[4., 2., 2.5, 4., 14.], None);
    r.show("boxplot/multi3", &p);
    r.show("boxplot/multi4", &boxplot(&[("", &d), ("", &e)], &[], box_options()));
    let two: [(&str, &[f64]); 2] = [("one", &[1., 2., 3.]), ("two", &[4., 5., 6.])];
    r.show("boxplot/col1", &boxplot(&two, &[Color::Ansi(214)], box_options()));
    r.show("boxplot/col2", &boxplot(&two, &[Color::Rgb(187, 0, 187)], box_options()));
    r.show("boxplot/colors", &boxplot(&two, &[Color::Red, Color::Green], box_options()));
}

fn histograms(r: &mut Run) {
    let x = StableRng::new(1337).normals(4000);
    let hist = |d: &[f64], o: Options| histogram(&Histogram::fit(d, None, false), o, BarStyle::default(), auto());
    let base = histogram_options;
    let p = hist(&x, base());
    r.show("histogram/default", &p);
    r.check("histogram/default_nocolor", p.render(false));
    r.show("histogram/default_1e2", &hist(&map(&x, |v| v * 100.), base()));
    r.show("histogram/default_1e-2", &hist(&map(&x, |v| v * 0.01), base()));
    let o = Options { xscale: Scale::Log10, ..base() };
    r.show("histogram/log10", &hist(&x, o.clone()));
    r.show("histogram/log10_label", &hist(&x, Options { xlabel: "custom label".into(), ..o }));
    r.show("histogram/float32", &hist(&[0.1, 0.1, 0.], base()));
    let given = |edges: Vec<f64>, counts: Vec<u64>| Histogram { edges, counts, closed_right: false };
    let plain = |h: &Histogram| histogram(h, base(), BarStyle::default(), auto());
    r.show("histogram/nonuniformbins", &plain(&given(vec![0., 0.1, 1., 10., 100.], vec![1, 2, 3, 4])));
    r.show("histogram/fraction", &plain(&given(range(1, 15), (1..=13).chain([400]).collect())));
    r.show("histogram/hist_params", &plain(&Histogram::fit(&x, Some(5), true)));
    r.show("issues/signed_zero", &hist(&[-1., -0., 1.], base()));
    let h = Histogram::fit(&x, None, false);
    let titled = |t: &str| Options { title: t.into(), ..base() };
    let o = Options { xlabel: "Absolute Frequency".into(), margin: 7, padding: 3, ..titled("My Histogram") };
    r.show("histogram/parameters1", &histogram(&h, o.clone(), BarStyle::default(), col(Color::Blue)));
    let o = Options { labels: false, ..o };
    r.show("histogram/parameters1_nolabels", &histogram(&h, o, BarStyle::default(), col(Color::Blue)));
    let o = Options { xlabel: "Absolute Frequency".into(), border: Border::Solid, width: 50, ..titled("My Histogram") };
    let st = BarStyle { symbols: Some(vec!['=']), ..Default::default() };
    r.show("histogram/parameters2", &histogram(&h, o, st, col(Color::Yellow)));
    r.show("histogram/col1", &histogram(&h, titled("Gray color"), BarStyle::default(), col(Color::Ansi(240))));
    r.show("histogram/col2", &histogram(&h, titled("Green color"), BarStyle::default(), col(Color::Rgb(0, 135, 95))));
}

fn canvases(r: &mut Run) {
    let mut g = StableRng::new(1337);
    let (x1, y1) = (g.uniforms(20), g.uniforms(20));
    let (x2, y2) = (g.uniforms(50), g.uniforms(50));
    for (kind, name) in [
        (CanvasKind::Braille, "braille"),
        (CanvasKind::Density, "density"),
        (CanvasKind::Block, "block"),
        (CanvasKind::Ascii, "ascii"),
        (CanvasKind::Dot, "dot"),
        (CanvasKind::Heatmap, "heatmap"),
    ] {
        let mut c = Canvas::new(kind, 10, 40, (0., 0.), (1., 1.));
        let empty = match name {
            "braille" | "heatmap" => format!("canvas/empty_{name}_show"),
            _ => "canvas/empty_show".into(),
        };
        r.check(&empty, Area::Canvas(c.clone()).show(true));
        c.line((0., 0.), (1., 1.), Color::Blue);
        (0..20).for_each(|i| c.point(x1[i], y1[i], Color::White));
        c.pixel(2, 4, Color::Cyan);
        (0..50).for_each(|i| c.point(x2[i], y2[i], Color::Red));
        c.line((0., 1.), (0.5, 0.), Color::Green);
        c.point(0.05, 0.3, Color::Cyan);
        c.line((1., 2.), (2., 1.), Color::Normal);
        c.line((0., 0.), (0.9, 9999.), Color::Yellow);
        c.line((0., 0.), (1., 1.), Color::Blue);
        c.line((0.1, 0.7), (0.9, 0.6), Color::Red);
        let a = Area::Canvas(c);
        let mut row = String::new();
        a.print_row(&mut row, true, 2);
        r.check(&format!("canvas/{name}_print_row"), row);
        r.check(&format!("canvas/{name}_print"), a.print(true));
        r.check(&format!("canvas/{name}_print_nocolor"), a.print(false));
        r.check(&format!("canvas/{name}_show"), a.show(true));
        r.check(&format!("canvas/{name}_show_nocolor"), a.show(false));
    }
    let bright: Vec<Color> = (8..16).map(Color::Ansi).collect();
    let rgb: Vec<Color> = [(0, 0, 0), (255, 0, 0), (0, 255, 0), (255, 255, 0), (0, 0, 255), (255, 0, 255), (0, 255, 255), (255, 255, 255)]
        .map(|(r, g, b)| Color::Rgb(r, g, b))
        .to_vec();
    for (name, colors) in [("4bit", &bright), ("8bit", &bright), ("24bit", &rgb)] {
        let m = 1.4;
        let mut c = Canvas::new(CanvasKind::Braille, 15, 40, (0., 0.), (m, m));
        let at = [0., 0.2, 0.4, 0.6, 0.8, 1., 1.2, 1.4];
        at.iter().zip(colors).for_each(|(&v, &k)| c.line((v, 0.), (v, m), k));
        at.iter().zip(colors).for_each(|(&v, &k)| c.line((0., v), (m, v), k));
        r.check(&format!("canvas/color_mixing_{name}"), Area::Canvas(c).print(true));
    }
}

fn plots(r: &mut Run) {
    let blank = |h, w| Plot::from_canvas(Canvas::new(CanvasKind::Braille, h, w, (0., 0.), (1., 1.)), &opt());
    r.show("plot/empty", &blank(10, 40));
    r.show("plot/empty_small", &blank(5, 30));
    let o = Options { xlim: Some((-3., 5.)), ylim: Some((-10., 2.)), ..opt() };
    r.show("plot/empty_xylim", &plot_for(&[], &[], &o));
    r.show("plot/noxticks", &plot_for(&[0., 1.], &[0., 1.], &Options { xticks: false, ..opt() }));
    r.show("plot/noyticks", &plot_for(&[0., 1.], &[0., 1.], &Options { yticks: false, ..opt() }));

    let canvas = |xflip, yflip| {
        let mut c = Canvas::new(CanvasKind::Braille, 10, 40, (0., 0.), (1., 1.));
        c.xflip = xflip;
        c.yflip = yflip;
        c.line((0., 0.), (1., 1.), Color::Blue);
        c.line((0.2, 0.7), (1., 0.), Color::Red);
        c.line((0., 2.), (0.5, 0.), Color::Green);
        c.point(0.5, 0.8, Color::Normal);
        c
    };
    let with = |o: Options| Plot::from_canvas(canvas(false, false), &o);
    r.show("plot/canvas_only", &with(opt()));
    for (n, border) in [
        ("solid", Border::Solid),
        ("corners", Border::Corners),
        ("barplot", Border::Barplot),
        ("bold", Border::Bold),
        ("ascii", Border::Ascii),
        ("none", Border::None),
        ("dashed", Border::Dashed),
        ("dotted", Border::Dotted),
    ] {
        r.show(&format!("plot/border_{n}"), &with(Options { border, ..opt() }));
    }
    let xy = Options { xlabel: "x".into(), ylabel: "y".into(), ..opt() };
    r.show("plot/xylabel", &with(xy.clone()));
    r.show("plot/xylabel_compact_labels", &with(Options { compact_labels: true, ..xy.clone() }));
    r.show("plot/compact", &with(Options { compact: true, ..opt() }));
    r.show("plot/xflip", &Plot::from_canvas(canvas(true, false), &opt()));
    r.show("plot/yflip", &Plot::from_canvas(canvas(false, true), &opt()));
    r.show("plot/xyflip", &Plot::from_canvas(canvas(true, true), &opt()));
    for (n, labels) in [("padding", true), ("padding_nolabels", false)] {
        let mut p = with(Options { title: "testtitle".into(), margin: 4, padding: 5, labels, ..xy.clone() });
        p.push_left(":l auto 1", Color::Normal).push_right(":r auto 1", Color::Red);
        r.show(&format!("plot/{n}"), &p);
    }

    let mut p = with(Options { title: "testtitle".into(), ..opt() });
    r.show("plot/title", &p);
    p.push_left(":l auto 1", Color::Normal).push_right(":r auto 1", Color::Red);
    p.push_left(":l auto 2", Color::Green).push_right(":r auto 2", Color::Blue);
    r.show("plot/title_auto", &p);
    for i in 0..10 {
        let t = (i + 1).to_string();
        p.label_left(i, &t, Color::Green).label_right(i, &t, Color::Yellow);
    }
    p.label_left(4, ":l  5", Color::Red).label_right(4, "5  :r", Color::Blue);
    p.label(Pos::Top, ":t", Color::Yellow).label(Pos::TopLeft, ":tl", Color::Cyan).label(Pos::TopRight, ":tr", Color::Normal);
    p.label(Pos::BottomLeft, ":bl", Color::Blue).label(Pos::Bottom, ":b", Color::Green).label(Pos::BottomRight, ":br", Color::White);
    let c = p.canvas_mut().unwrap();
    c.line((0., 1.), (1., 0.), Color::Rgb(0, 0, 255));
    c.pixel(10, 1, Color::Rgb(255, 255, 0));
    c.point(0.05, 0.75, Color::Rgb(0, 255, 0));
    p.title = "title!(plot, text)".into();
    p.xlabel = "xlabel!(plot, text)".into();
    p.ylabel = "ylabel!(plot, text)".into();
    r.show("plot/full_deco", &p);
    r.check("plot/full_deco_nocolor", p.render(false));

    use HAlign::*;
    let notes = [
        (0.5, 0.5, "Origin", Center), (0.5, 1., "North", Center), (1., 1., "North East", Right),
        (1., 0.5, "East", Right), (1., 0., "South East", Right), (0.5, 0., "South", Center),
        (0., 0., "South West", Left), (0., 0.5, "West", Left), (0., 1., "North West", Left),
    ];
    let mut p = with(opt());
    for (x, y, t, h) in notes {
        p.annotate(x, y, t, Color::Normal, h);
    }
    p.annotate(0., 0.25, "🗹", Color::Normal, Center);
    r.show("plot/annotations_BrailleCanvas", &p);
    for canvas in [CanvasKind::Octant, CanvasKind::Ascii, CanvasKind::Dot, CanvasKind::Block] {
        let mut p = lineplot(&[-1., 1.], &[-1., 1.], Options { canvas, ..opt() }, auto());
        for (x, y, t, h) in notes {
            p.annotate(2. * x - 1., 2. * y - 1., t, Color::Normal, h);
        }
        r.show(&format!("plot/annotations_{canvas:?}Canvas"), &p);
    }

    let v = range(1, 4);
    let o = Options { xscale: Scale::Log10, yscale: Scale::Ln, unicode_exponent: false, ..opt() };
    r.show("plot/no_unicode_exponent", &lineplot(&v, &v, o, auto()));
    let l = Some((1e3, 1e6));
    let o = Options { xlim: l, ylim: l, thousands_separator: None, ..opt() };
    r.show("plot/no_thousands_separator", &lineplot(&[1.], &[1.], o.clone(), auto()));
    let o = Options { thousands_separator: Some('_'), ..o };
    r.show("plot/underscore_thousands_separator", &lineplot(&[1.], &[1.], o, auto()));
}

fn densities(r: &mut Run) {
    let mut g = StableRng::new(1337);
    let (x, y) = (g.normals(4000), g.normals(4000));
    let o = Options { canvas: CanvasKind::Density, grid: false, ..opt() };
    let shift = |v: &[f64]| map(v, |a| a + 2.);
    let mut p = scatterplot(&x, &y, o.clone(), auto());
    p.scatter(&shift(&x), &shift(&y), auto());
    r.show("densityplot/densityplot", &p);
    let labelled = Options { title: "Title".into(), xlabel: "x".into(), ..o.clone() };
    let mut p = scatterplot(&x, &y, labelled, named("foo").color(Color::Red));
    p.scatter(&shift(&x), &shift(&y), named("bar"));
    r.show("densityplot/densityplot_parameters", &p);
    let peak = x.iter().cloned().fold(0., f64::max);
    let mut x2 = x.clone();
    x2[399..2400].fill(0.5 * peak);
    let scales: [(&str, fn(f64) -> f64); 4] =
        [("identity", |v| v), ("sqrt", f64::sqrt), ("log", |v| (1. + v).ln()), ("custom", |v| v / (v + 1.))];
    for (n, f) in scales {
        let mut p = scatterplot(&x2, &y, o.clone(), auto());
        p.canvas_mut().unwrap().dscale = f;
        r.show(&format!("densityplot/densityplot_dscale_{n}"), &p);
    }
}

/// One test, because the colour mode is process-wide.
#[test]
fn golden_files() {
    let mut failed = vec![];
    for (mode, n) in [(ColorMode::TrueColor, 24), (ColorMode::Ansi256, 8)] {
        set_color_mode(mode);
        let dir = format!("{}/tests/references_{n}", env!("CARGO_MANIFEST_DIR"));
        let mut r = Run { dir, seen: Default::default(), failed: vec![] };
        for f in [lineplots, scatterplots, barplots, graphics, boxplots, histograms, canvases, plots, densities] {
            f(&mut r);
        }
        for entry in std::fs::read_dir(&r.dir).unwrap() {
            let group = entry.unwrap().file_name().into_string().unwrap();
            for file in std::fs::read_dir(format!("{}/{group}", r.dir)).unwrap() {
                let file = file.unwrap().file_name().into_string().unwrap();
                let name = format!("{group}/{}", file.trim_end_matches(".txt"));
                if !r.seen.contains(&name) {
                    failed.push(format!("{n}: {name} is never checked"));
                }
            }
        }
        println!("{n}-bit: {}/{} goldens match", r.seen.len() - r.failed.len(), r.seen.len());
        failed.extend(r.failed.into_iter().map(|f| format!("{n}: {f}")));
    }
    assert!(failed.is_empty(), "{} mismatches:\n{}", failed.len(), failed.join("\n"));
}
