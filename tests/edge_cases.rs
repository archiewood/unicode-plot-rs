//! Inputs the upstream reference files do not cover: these must not panic.
use unicodeplots::*;

const KINDS: [CanvasKind; 7] = [
    CanvasKind::Braille,
    CanvasKind::Octant,
    CanvasKind::Block,
    CanvasKind::Ascii,
    CanvasKind::Dot,
    CanvasKind::Density,
    CanvasKind::Heatmap,
];

#[test]
fn odd_inputs_do_not_panic() {
    let nan = f64::NAN;
    let inf = f64::INFINITY;
    let data: [&[f64]; 9] =
        [&[], &[1.0], &[2.0, 2.0], &[nan, 1.0, 3.0], &[inf, -inf, 1.0], &[nan, nan], &[1e300, -1e300], &[f64::MAX, f64::MIN], &[1e-310, 0.0]];
    for canvas in KINDS {
        for (width, height) in [(1, 1), (2, 1), (40, 15)] {
            for v in data {
                let o = Options { canvas, width, height, title: "a long title".into(), xlabel: "x".into(), ..Default::default() };
                lineplot(v, v, o.clone(), Series::named("n")).render(true);
                scatterplot(v, v, o, Series::default()).render(false);
            }
        }
    }
    for v in data {
        let h = Histogram::fit(v, None, false);
        histogram(&h, histogram_options(), BarStyle::default(), Series::default()).render(true);
        if v.iter().any(|v| v.is_finite()) {
            boxplot(&[("b", v)], &[], box_options()).render(true);
        }
    }
    barplot(&[], &[], bar_options(), BarStyle::default(), Series::default()).render(true);
    barplot(&["z"], &[0.0], bar_options(), BarStyle::default(), Series::default()).render(true);
    functionplot(0.0, 0.0, &[(Series::default(), &|x| 1.0 / x)], Options::default()).render(true);
}
