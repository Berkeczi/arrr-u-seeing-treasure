use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);

fn input_file(contents: &str) -> std::path::PathBuf {
    let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "arrr-u-seeing-treasure-{}-{id}.arrr",
        std::process::id()
    ));
    fs::write(&path, contents).unwrap();
    path
}

fn run_scroll(contents: &str) -> std::process::Output {
    let path = input_file(contents);
    let output = Command::new(env!("CARGO_BIN_EXE_arrr-u-seeing-treasure"))
        .arg(&path)
        .output()
        .unwrap();
    fs::remove_file(path).unwrap();
    output
}

fn assert_case(
    name: &str,
    input: &str,
    output: &std::process::Output,
    expected_status: i32,
    expected_stdout: Option<&str>,
    expected_stderr: &str,
) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let log = format!(
        "case: {name}\ninput:\n{input}\nexit: {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status.code()
    );
    eprintln!("{log}");

    assert_eq!(output.status.code(), Some(expected_status), "{log}");
    if let Some(expected_stdout) = expected_stdout {
        assert_eq!(stdout, expected_stdout, "{log}");
    } else {
        assert!(stdout.is_empty(), "{log}");
    }
    assert!(
        stderr.contains(expected_stderr),
        "expected stderr to contain {expected_stderr:?}\n{log}"
    );
}

#[test]
fn renders_a_valid_scroll_from_the_cli() {
    let path = input_file(
        "Land on the west shore of \"Isla\" and begin your search.\n\
         March 2 paces east.\n\
         X marks the spot!\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_arrr-u-seeing-treasure"))
        .arg(&path)
        .output()
        .unwrap();
    fs::remove_file(path).unwrap();

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("|~~@-X..~~|"));
    assert!(stdout.ends_with("  -  Trail (-/|)      X  Treasure\n"));
}

#[test]
fn tree_option_prints_ast_before_rendered_chart() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("treasure.arrr");
    let expected_chart = include_str!("../examples/treasure.out");

    for tree_first in [true, false] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_arrr-u-seeing-treasure"));
        if tree_first {
            command.arg("--tree").arg(&path);
        } else {
            command.arg(&path).arg("--tree");
        }
        let output = command.output().unwrap();

        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let stdout = String::from_utf8(output.stdout).unwrap();
        let tree = stdout.strip_suffix(expected_chart).unwrap();
        assert!(tree.starts_with("Program\n"));
        assert!(tree.contains("setting: SettingStmt"));
        assert!(tree.contains("waypoints (2 items)"));
        assert!(tree.ends_with('\n'));
    }
}

#[test]
fn default_scroll_matches_its_golden_output() {
    let input = include_str!("fixtures/default.arrr");
    let expected = include_str!("fixtures/default.out");
    let output = run_scroll(input);
    assert_case(
        "default valid scroll",
        input,
        &output,
        0,
        Some(expected),
        "",
    );
}

#[test]
fn assignment_fixtures_match_their_golden_results() {
    let fixture_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("assignment");
    let executable = env!("CARGO_BIN_EXE_arrr-u-seeing-treasure");

    for (kind, expected_extension, expected_status) in [("valid", "out", 0), ("invalid", "err", 1)]
    {
        let directory = fixture_root.join(kind);
        let mut inputs = fs::read_dir(&directory)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", directory.display()))
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "arrr")
            })
            .collect::<Vec<_>>();
        inputs.sort();
        assert_eq!(inputs.len(), 10, "unexpected {kind} fixture count");

        for input_path in inputs {
            let input = fs::read_to_string(&input_path).unwrap();
            let expected_path = input_path.with_extension(expected_extension);
            let expected = fs::read_to_string(&expected_path)
                .unwrap_or_else(|error| panic!("cannot read {}: {error}", expected_path.display()));
            let output = Command::new(executable).arg(&input_path).output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let log = format!(
                "fixture: {}\ninput:\n{input}\nexit: {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
                input_path.display(),
                output.status.code()
            );
            eprintln!("{log}");

            assert_eq!(output.status.code(), Some(expected_status), "{log}");
            if kind == "valid" {
                assert_eq!(stdout, expected, "{log}");
                assert!(stderr.is_empty(), "{log}");
            } else {
                assert!(stdout.is_empty(), "{log}");
                assert_eq!(stderr, expected, "{log}");
            }
        }
    }
}

#[test]
fn invalid_scroll_cases_log_input_and_diagnostics() {
    let header = "Land on the west shore of \"Isla\" and begin your search.\n";
    let cases: Vec<(&str, String, &str)> = vec![
        ("empty input", String::new(), "expected \"Land on the\""),
        (
            "empty string",
            format!("{header}March 1 pace east to find \"\".\nX marks the spot!"),
            "string literal cannot be empty",
        ),
        (
            "unterminated string",
            format!("{header}March 1 pace east to find \"Hill\nX marks the spot!"),
            "unterminated string literal",
        ),
        (
            "unexpected character",
            format!("{header}March 1 pace east @\nX marks the spot!"),
            "unexpected character '@'",
        ),
        (
            "joined tokens",
            format!("{header}March1 pace east.\nX marks the spot!"),
            "expected whitespace between tokens",
        ),
        (
            "missing number",
            format!("{header}March east.\nX marks the spot!"),
            "expected an integer",
        ),
        (
            "leading zero integer",
            format!("{header}March 01 paces east.\nX marks the spot!"),
            "integer literals cannot have leading zeroes",
        ),
        (
            "missing direction",
            format!("{header}March 1 pace\nX marks the spot!"),
            "expected a direction",
        ),
        (
            "missing singular/plural unit",
            format!("{header}March 1 east.\nX marks the spot!"),
            "expected \"pace\" or \"paces\"",
        ),
        (
            "wrong closing phrase",
            format!("{header}March 1 pace east.\nX marks the treasure!"),
            "expected \"X marks the spot!\"",
        ),
        (
            "trailing input",
            format!("{header}March 1 pace east.\nX marks the spot!\nExtra"),
            "unexpected input after",
        ),
        (
            "zero paces",
            format!("{header}March 0 paces east.\nX marks the spot!"),
            "at least 1 pace",
        ),
        (
            "wrong singular unit",
            format!("{header}March 2 pace east.\nX marks the spot!"),
            "use plural \"paces\"",
        ),
        (
            "wrong plural unit",
            format!("{header}March 1 paces east.\nX marks the spot!"),
            "use singular \"pace\"",
        ),
        (
            "pace count exceeds coordinate range",
            format!(
                "{header}March {} paces east.\nX marks the spot!",
                "9".repeat(200)
            ),
            "pace count exceeds the supported coordinate range",
        ),
        (
            "March into sea",
            "Land on the west shore of \"Isla\" and begin your search.\nMarch 1 pace west.\nX marks the spot!"
                .to_owned(),
            "location lies in the sea",
        ),
        (
            "duplicate island name",
            format!(
                "{header}March 1 pace east to find \"Isla\".\nMarch 1 pace east.\nX marks the spot!"
            ),
            "duplicate landmark name",
        ),
        (
            "sighting on starting shore",
            format!(
                "{header}March 1 pace east to find \"Hill\" from there\n\"Shore\" lies 1 pace west.\nMarch 1 pace east.\nX marks the spot!"
            ),
            "starting shore",
        ),
        (
            "sighting on trail",
            format!(
                "{header}March 2 paces east to find \"Hill\" from there\n\"Trail\" lies 1 pace west.\nMarch 1 pace east.\nX marks the spot!"
            ),
            "on the trail",
        ),
        (
            "sighting in sea",
            format!(
                "{header}March 1 pace east to find \"Hill\" from there\n\"Sea\" lies 2 paces west.\nMarch 1 pace east.\nX marks the spot!"
            ),
            "location lies in the sea",
        ),
        (
            "duplicate sighting coordinate",
            format!(
                "{header}March 2 paces east to find \"Hill\" from there\n\"Tree A\" lies 1 pace north,\n\"Tree B\" lies 1 pace north.\nMarch 1 pace east.\nX marks the spot!"
            ),
            "landmarks cannot share a coordinate",
        ),
        (
            "March blocked by landmark",
            format!(
                "{header}March 1 pace east to find \"Hill\" from there\n\"Tree\" lies 1 pace east.\nMarch 1 pace east.\nX marks the spot!"
            ),
            "blocked by a landmark",
        ),
        (
            "March revisits trail",
            format!(
                "{header}March 2 paces east to find \"Hill\".\nMarch 1 pace west to find \"Backtrack\".\nMarch 1 pace east.\nX marks the spot!"
            ),
            "revisit an existing trail",
        ),
        (
            "March revisits shore",
            format!(
                "{header}March 1 pace east to find \"Hill\".\nMarch 1 pace west to find \"Back\".\nMarch 1 pace east.\nX marks the spot!"
            ),
            "revisit the starting shore",
        ),
        (
            "missing from-there sighting",
            format!(
                "{header}March 1 pace east to find \"Hill\" from there\nMarch 1 pace east.\nX marks the spot!"
            ),
            "expected a sighting after \"from there\"",
        ),
    ];

    for (name, input, expected) in cases {
        let output = run_scroll(&input);
        assert_case(name, &input, &output, 1, None, expected);
    }

    let too_many = (0..11)
        .map(|index| format!("March 1 pace east to find \"Landmark {index}\".\n"))
        .collect::<String>();
    let input = format!("{header}{too_many}March 1 pace east.\nX marks the spot!");
    let output = run_scroll(&input);
    assert_case(
        "more than ten landmarks",
        &input,
        &output,
        1,
        None,
        "supports at most 10 landmarks",
    );
}

#[test]
fn runs_the_checked_in_example_scroll() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("treasure.arrr");
    let output = Command::new(env!("CARGO_BIN_EXE_arrr-u-seeing-treasure"))
        .arg(path)
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("    ISLA DE MUERTA\n"));
    assert!(stdout.contains("|~~@----^---#.....~~|"));
    assert!(stdout.contains("  #  Jaguar Temple    &  Sunken Altar"));
}

#[test]
fn reports_semantic_errors_on_stderr_with_failure_status() {
    let path = input_file(
        "Land on the west shore of \"Isla\" and begin your search.\n\
         March 0 paces east.\n\
         X marks the spot!\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_arrr-u-seeing-treasure"))
        .arg(&path)
        .output()
        .unwrap();
    fs::remove_file(path).unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "arrr: 2:7: error: a march or bearing must be at least 1 pace\n"
    );
}

#[test]
fn reports_invocation_errors_with_status_two() {
    let output = Command::new(env!("CARGO_BIN_EXE_arrr-u-seeing-treasure"))
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("usage: ")
    );
}

#[test]
fn rejects_more_than_one_path_argument() {
    let output = Command::new(env!("CARGO_BIN_EXE_arrr-u-seeing-treasure"))
        .arg("first.arrr")
        .arg("second.arrr")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("usage: "));
}

#[test]
fn reports_file_read_errors_without_source_positions() {
    let path = std::env::temp_dir().join(format!(
        "arrr-u-seeing-treasure-missing-{}.arrr",
        std::process::id()
    ));
    let _ = fs::remove_file(&path);
    let output = Command::new(env!("CARGO_BIN_EXE_arrr-u-seeing-treasure"))
        .arg(&path)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("arrr: error: cannot read "));
    assert!(stderr.contains(&path.to_string_lossy().to_string()));
}
