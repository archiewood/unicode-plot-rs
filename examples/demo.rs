//! `cargo run --example demo`
use unicodeplots::*;

fn main() {
    let o = Options { title: "Trig".into(), ..Default::default() };
    let fs: [(Series, &dyn Fn(f64) -> f64); 2] = [(Series::named("sin"), &f64::sin), (Series::named("cos"), &f64::cos)];
    println!("{}\n", functionplot(-3.0, 6.0, &fs, o).render(true));

    let bars = barplot(&["Paris", "Madrid"], &[2.2, 3.2], bar_options(), BarStyle::default(), Series::default());
    println!("{}\n", bars.render(true));

    let data: Vec<f64> = (0..500).map(|i| (i as f64 * 0.7).sin() * 3.0 + (i as f64 * 0.11).cos()).collect();
    let h = Histogram::fit(&data, None, false);
    println!("{}\n", histogram(&h, histogram_options(), BarStyle::default(), Series::default()).render(true));

    println!("{}", boxplot(&[("a", &data), ("b", &[1.0, 2.0, 4.0])], &[], box_options()).render(true));
}
