use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &str) -> (bool, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_unicode-plot"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The process may exit on bad arguments before reading its input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    let text = |b| String::from_utf8(b).unwrap();
    (out.status.success(), text(out.stdout), text(out.stderr))
}

fn plot(args: &[&str], input: &str) -> String {
    let (ok, out, err) = run(args, input);
    assert!(ok, "{args:?}: {err}");
    out
}

#[test]
fn bar_reads_quoted_csv_with_header() {
    let out = plot(&["bar"], "city,population\n\"Paris, FR\",2\nMadrid,4\n");
    assert!(out.contains("Paris, FR ┤■■■■■■■■■■■■■■■■■■■ 2 "), "{out}");
    assert!(out.contains("Madrid ┤■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■ 4 "), "{out}");
    assert!(out.contains("population"), "{out}");
}

#[test]
fn line_limits_cover_every_series() {
    let out = plot(&["line", "--title=T"], "t,low,high\n0,1,50\n1,2,\n2,3,90\n");
    for s in ["T", "low", "high", " 90 ", "t"] {
        assert!(out.contains(s), "{s} missing in\n{out}");
    }
    assert!(!out.contains('\x1b'));
    assert!(plot(&["line", "--color", "always"], "1\n2\n").contains('\x1b'));
}

#[test]
fn every_kind_and_separator_works() {
    for kind in ["line", "scatter", "density", "box", "bar"] {
        for input in ["1 2\n3 4\n", "1\t2\n3\t4\n", "1;2\n3;4\n", "\u{feff}a,b\r\n1,2\r\n3,4\r\n"] {
            let args: &[&str] = if input.contains(';') { &[kind, "-d", ";"] } else { &[kind, "-"] };
            assert!(plot(args, input).lines().count() > 3);
        }
    }
    assert!(plot(&["hist", "-n", "4"], "1\n2\n2\n3\n").contains("Frequency"));
}

#[test]
fn bad_input_is_reported() {
    for (args, input, want) in [
        (&["line"][..], "", "no input data"),
        (&["line"], "a\n1\n\nx\n", "line 4, column 1: 'x' is not a number"),
        (&["pie"], "1\n", "unknown plot kind 'pie'"),
        (&["bar"], "a,-1\n", "at least 0"),
        (&["bar"], "a\n", "label and a value"),
        (&["line", "-w", "0"], "1\n", "whole number"),
        (&["line", "--nope"], "1\n", "unknown option"),
        (&["line", "/no/such/file"], "", "/no/such/file"),
        (&["hist"], "NA\n", "no numbers"),
        (&[], "", "missing plot kind"),
    ] {
        let (ok, out, err) = run(args, input);
        assert!(!ok && out.is_empty() && err.contains(want), "{args:?}: {err}");
    }
}
