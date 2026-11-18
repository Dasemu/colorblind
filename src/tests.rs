#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;

const KINDS: [Kind; 4] = [
    Kind::Protanopia,
    Kind::Deuteranopia,
    Kind::Tritanopia,
    Kind::Achromatopsia,
];

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

fn run(p: [f32; 4], kind: Kind, severity: f64, linear: bool) -> [f32; 4] {
    pixel(&matrix(kind, severity), p, linear)
}

#[test]
fn neutral_colours_stay_neutral() {
    for kind in KINDS {
        for linear in [false, true] {
            for g in [0.0, 0.18, 0.5, 1.0] {
                let out = run([g, g, g, 1.0], kind, 1.0, linear);
                for c in &out[..3] {
                    assert!(
                        close(*c, g),
                        "{kind:?} linear={linear} grey {g} became {out:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn zero_severity_changes_nothing() {
    for kind in KINDS {
        let p = [0.8, 0.2, 0.4, 1.0];
        let out = run(p, kind, 0.0, false);
        assert!(
            out.iter().zip(p).all(|(a, b)| close(*a, b)),
            "{kind:?}: {out:?}"
        );
    }
}

#[test]
fn full_severity_matches_the_published_matrix_in_linear_light() {
    let out = run([0.0, 0.0, 1.0, 1.0], Kind::Tritanopia, 1.0, true);
    assert!(close(out[0], 0.0), "negative red clamps to 0");
    assert!(close(out[1], 0.147_602));
    assert!(close(out[2], 0.303_900));
    let out = run([1.0, 0.0, 0.0, 1.0], Kind::Protanopia, 1.0, true);
    assert!(close(out[0], 0.152_286) && close(out[1], 0.114_503) && close(out[2], 0.0));
}

#[test]
fn red_and_green_look_alike_for_protanopia_and_deuteranopia() {
    for kind in [Kind::Protanopia, Kind::Deuteranopia] {
        let red = run([1.0, 0.0, 0.0, 1.0], kind, 1.0, true);
        let green = run([0.0, 1.0, 0.0, 1.0], kind, 1.0, true);
        let hue = |p: [f32; 4]| p[0] / p[1];
        let (a, b) = (hue(red), hue(green));
        assert!(
            (a - b).abs() / b < 0.25,
            "{kind:?}: red r/g {a}, green r/g {b}"
        );
    }
}

#[test]
fn achromatopsia_is_grey() {
    for linear in [false, true] {
        let out = run([0.9, 0.3, 0.1, 1.0], Kind::Achromatopsia, 1.0, linear);
        assert!(close(out[0], out[1]) && close(out[1], out[2]), "{out:?}");
    }
}

#[test]
fn premultiplied_alpha_is_kept() {
    let out = run([0.5, 0.5, 0.5, 0.5], Kind::Deuteranopia, 1.0, false);
    assert!(out.iter().all(|v| close(*v, 0.5)), "{out:?}");
    assert_eq!(
        run([0.3, 0.2, 0.1, 0.0], Kind::Protanopia, 1.0, false),
        [0.0; 4]
    );
}

#[test]
fn hostile_values_stay_finite() {
    for p in [
        [f32::NAN, 1.0, 0.0, 1.0],
        [f32::INFINITY, 0.0, 0.0, 1.0],
        [-1.0, 5.0, 0.0, 2.0],
        [0.0, 0.0, 0.0, f32::NAN],
    ] {
        for kind in KINDS {
            for sev in [f64::NAN, -3.0, 0.5, 9.0] {
                let out = run(p, kind, sev, false);
                assert!(
                    out.iter().all(|v| v.is_finite()),
                    "{p:?} {kind:?} {sev}: {out:?}"
                );
                assert!((0.0..=1.0).contains(&out[3]));
            }
        }
    }
}

#[test]
fn transfer_round_trips() {
    for v in [-0.5, 0.0, 0.01, 0.04045, 0.2, 0.5, 1.0, 2.0] {
        // The two pieces of the sRGB curve meet only to about 1e-7 at the knee.
        assert!((encode(decode(v)) - v).abs() < 1e-6, "{v}");
    }
}

#[test]
fn kinds_parse_and_buffers_are_checked() {
    assert_eq!(Kind::from_id("tritanopia").unwrap(), Kind::Tritanopia);
    assert!(Kind::from_id("sepia").is_err());
    let mut bad = vec![0.0; 6];
    assert!(simulate(&mut bad, Kind::Protanopia, 1.0, false).is_err());
    let mut ok = vec![1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0];
    simulate(&mut ok, Kind::Achromatopsia, 1.0, true).unwrap();
    assert!(close(ok[0], 0.2126) && close(ok[4], 0.7152));
}

#[test]
fn manifest_choices_are_the_kinds_the_code_knows() {
    let manifest = include_str!("../craft-plugin.toml");
    for id in ["protanopia", "deuteranopia", "tritanopia", "achromatopsia"] {
        assert!(
            manifest.contains(&format!("id = \"{id}\"")),
            "{id} missing from the manifest"
        );
        Kind::from_id(id).unwrap();
    }
}
