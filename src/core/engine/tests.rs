// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn assert_cases(cases: &[(&str, &str)]) {
    let mut engine = Engine::default();
    for &(expression, expected) in cases {
        let result = engine
            .evaluate(expression, Options::default())
            .unwrap_or_else(|error| panic!("{expression}: {error}"));
        assert_eq!(result.answer, expected, "{expression}");
        assert!(
            result.warning.is_empty(),
            "{expression}: {}",
            result.warning
        );
    }
}

#[test]
fn parses_precedence_and_implicit_multiplication() {
    assert_cases(&[
        ("-2^2", "-4"),
        ("2^3^2", "512"),
        ("2(3+4)", "14"),
        ("2.5e3 * 4e-2", "100"),
        ("10+10%", "11"),
    ]);
}

#[test]
fn handles_units_fractions_and_complex_numbers() {
    assert_cases(&[
        ("1/3 + 1/6", "1/2 = 0.5"),
        ("(3 + 2i)*(3 - 2i)", "13"),
        ("sin(30 deg)", "1/2 = 0.5"),
        ("60 mph to km/h", "96.56064 km/h"),
        ("2 h + 35 min to min", "155 min"),
        ("(2+3)*4 to hex", "0x14"),
    ]);
}

#[test]
fn preserves_unicode_input_and_structured_results() {
    assert_cases(&[
        ("4 × √(2)", "≈ 5.656854249"),
        ("2−1", "1"),
        ("2 ≤ 3", "true"),
        ("2 = 3", "false"),
        ("2^3 where x = 4", "8"),
        ("\"Привет\"", "\"Привет\""),
        ("[1,2;3,4]", "[1  2; 3  4]"),
        ("x^2 = 4", "x = 2 or x = -2"),
        ("x > 2", "x > 2"),
        ("\"a = approx. b\"", "\"a = approx. b\""),
    ]);
}

#[test]
fn retains_session_state_and_reports_diagnostics() {
    let mut engine = Engine::default();
    let options = Options::default();
    assert_eq!(engine.evaluate("1/3", options).unwrap().parsed, "1 / 3");
    assert_eq!(engine.evaluate("ans * 3", options).unwrap().answer, "1");
    assert_eq!(engine.evaluate("sample := 7", options).unwrap().answer, "7");
    assert_eq!(engine.evaluate("sample^2", options).unwrap().answer, "49");
    assert!(
        engine
            .evaluate("sin(", options)
            .unwrap_err()
            .contains("argument")
    );
    assert!(
        engine
            .evaluate("2^", options)
            .unwrap()
            .warning
            .contains("Misplaced operator")
    );
    let ambiguous = engine.evaluate("1/2(2+3)", options).unwrap();
    assert_eq!(ambiguous.answer, "1/10 = 0.1");
    assert!(ambiguous.warning.contains("ambiguous"));
    assert!(engine.evaluate("1\n/quit", options).is_err());
    assert!(engine.evaluate("/quit", options).is_err());
    assert!(engine.evaluate("quit", options).is_ok());
    assert_eq!(engine.evaluate("sample + 2", options).unwrap().answer, "9");
}

#[test]
fn applies_output_and_angle_modes_through_qalc() {
    let mut engine = Engine::default();
    let mut options = Options {
        angle: Angle::Degrees,
        ..Options::default()
    };
    assert_eq!(
        engine.evaluate("sin(30)", options).unwrap().answer,
        "1/2 = 0.5"
    );
    options.exact = true;
    assert_eq!(
        engine.evaluate("sqrt(2)", options).unwrap().answer,
        "sqrt(2)"
    );
    options.fraction = true;
    assert_eq!(engine.evaluate("1/3", options).unwrap().answer, "1/3");
    options.base = Base::Hexadecimal;
    assert_eq!(engine.evaluate("31", options).unwrap().answer, "0x1F");
    assert_eq!(
        engine.evaluate("31", Options::default()).unwrap().answer,
        "31"
    );
}

#[test]
fn previews_complete_expressions_without_using_the_committed_session() {
    let options = Options::default();
    let mut committed = Engine::default();
    let mut preview = Engine::isolated_preview();
    assert_eq!(committed.evaluate("5", options).unwrap().answer, "5");
    assert_eq!(preview.preview("2+3", options).unwrap().answer, "5");
    assert_eq!(preview.preview("7*8", options).unwrap().answer, "56");
    for expression in ["2+", "ans+1", "sample:=5", "sample=5", "plot(x^2)"] {
        assert!(
            preview.preview(expression, options).is_none(),
            "{expression}"
        );
    }
    assert_eq!(committed.evaluate("ans+1", options).unwrap().answer, "6");
}
