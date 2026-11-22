//! Mirror test for `measure/process.rs` (measure V1, V10).

use puzzle_notation::eval::{Measures, Value};
use puzzle_notation::measure::process::sha256_hex;
use puzzle_notation::measure::{Context, Measure, Output, Priority, ProcessMeasure, Registry};
use puzzle_notation::syntax::ast::{Fill, Given, Name};
use std::path::{Path, PathBuf};

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

/// An executable shell script in its own directory.
fn script(test: &str, body: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("measure-process")
        .join(test);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let path = dir.join("measure.sh");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap_or_else(|e| panic!("{e}"));
    let mut perms = std::fs::metadata(&path)
        .unwrap_or_else(|e| panic!("{e}"))
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    std::fs::set_permissions(&path, perms).unwrap_or_else(|e| panic!("{e}"));
    path
}

fn measure(test: &str, body: &str, timeout: u64) -> ProcessMeasure {
    let path = script(test, body).display().to_string();
    let sha256 = sha256_hex(&path).unwrap_or_else(|e| panic!("{e}"));
    ProcessMeasure {
        name: n(test),
        path,
        sha256,
        timeout,
        priority: Priority::Background,
    }
}

fn ctx_run(m: &ProcessMeasure, args: &[Value]) -> Result<Vec<Output>, String> {
    let given = Given {
        puzzle: n("p"),
        lines: vec![],
    };
    let fill = Fill {
        puzzle: n("p"),
        finds: vec![],
    };
    m.eval_batch(
        &Context {
            given: &given,
            fill: &fill,
        },
        args,
    )
}

#[test]
fn a_process_answers_one_value_per_input() {
    let m = measure(
        "answers",
        "cat > request.json\ncase \"$(cat request.json)\" in *'\"func\":\"seat\"'*) echo '{\"values\":[{\"float\":0.75},{\"exact\":\"1/2\"}]}';; *) echo '{\"values\":[]}';; esac",
        5,
    );
    let out = ctx_run(&m, &[Value::Func(n("seat")), Value::Elem(n("ana"))]);
    let half = puzzle_notation::exact::Rational::parse("1/2").unwrap_or_else(|e| panic!("{e:?}"));
    let real = puzzle_notation::exact::Interval::new(0.25, 0.5).unwrap_or_else(|e| panic!("{e:?}"));
    let typed = ctx_run(
        &m,
        &[Value::Func(n("seat")), Value::Num(half), Value::Real(real)],
    );
    assert!(
        typed.is_err_and(|e| e.contains("answered 2 values for 3 inputs")),
        "numbers and reals are sent as typed inputs"
    );
    assert_eq!(
        out,
        Ok(vec![
            Output::Float(0.75),
            Output::Exact(
                puzzle_notation::exact::Rational::parse("1/2").unwrap_or_else(|e| panic!("{e:?}"))
            )
        ])
    );
}

#[test]
fn the_environment_is_cleared_and_the_directory_fresh() {
    let m = measure(
        "env",
        "cat > /dev/null\nif [ -z \"$HOME$USER$LOGNAME\" ] && [ -z \"$(ls)\" ]; then echo '{\"values\":[{\"exact\":\"1\"}]}'; else echo '{\"values\":[{\"exact\":\"0\"}]}'; fi",
        5,
    );
    let one = puzzle_notation::exact::Rational::from_integer(1);
    assert_eq!(
        ctx_run(&m, &[Value::Elem(n("a"))]),
        Ok(vec![Output::Exact(one)])
    );
}

/// What a refusal of `m` starts with (measure V11).
fn says(m: &ProcessMeasure) -> String {
    format!("measure `{}` ({}): ", m.name.0, m.path)
}

/// `m`'s refusal on `args`, which it must refuse.
fn refusal(m: &ProcessMeasure, args: &[Value]) -> String {
    match ctx_run(m, args) {
        Err(e) => e,
        Ok(v) => panic!("{} answered {v:?}", m.name.0),
    }
}

#[test]
fn a_changed_executable_is_refused_before_it_runs() {
    let mut m = measure("hash", "echo '{\"values\":[]}'", 30);
    m.sha256 = "0".repeat(64);
    assert_eq!(
        refusal(&m, &[]),
        format!(
            "{}the executable changed: its sha256 no longer matches the allowlist",
            says(&m)
        )
    );
}

#[test]
fn hangs_crashes_and_nonsense_are_refusals_that_say_which_and_why() {
    let a = [Value::Elem(n("a"))];
    let ab = [Value::Elem(n("a")), Value::Elem(n("b"))];
    let cases: [(&str, &str, u64, &[Value], &str); 9] = [
        ("slow", "sleep 5", 1, &a, "timed out after 1 s"),
        (
            "crash",
            "cat > /dev/null; echo 'no table named red' >&2; exit 3",
            30,
            &[],
            "exited with status 3: no table named red",
        ),
        ("silent-crash", "exit 4", 30, &[], "exited with status 4"),
        ("killed", "kill -9 $$", 30, &[], "was stopped by a signal"),
        (
            "short",
            "cat > /dev/null; echo '{\"values\":[]}'",
            30,
            &a,
            "answered 0 values for 1 input",
        ),
        (
            "long",
            "cat > /dev/null; echo '{\"values\":[{\"exact\":\"1\"}]}'",
            30,
            &ab,
            "answered 1 value for 2 inputs",
        ),
        (
            "odd",
            "cat > /dev/null; echo '{\"values\":[{\"exact\":\"1\"},{\"exact\":\"x\"}]}'",
            5,
            &ab,
            "value 2: `x`: not a number: write an integer, n/d, a decimal or 1e-9",
        ),
        (
            "other",
            "cat > /dev/null; echo '{\"values\":[{\"other\":1}]}'",
            5,
            &a,
            "value 1: {\"other\":1} has neither `exact` nor `float`",
        ),
        (
            "empty",
            "cat > /dev/null; echo '{}'",
            5,
            &[],
            "answered no `values` list",
        ),
    ];
    for (name, body, timeout, args, why) in cases {
        let m = measure(name, body, timeout);
        assert_eq!(refusal(&m, args), format!("{}{why}", says(&m)));
    }
    let nonsense = measure("nonsense", "cat > /dev/null; echo not json", 30);
    let got = refusal(&nonsense, &[]);
    assert!(
        got.starts_with(&format!("{}did not answer JSON: ", says(&nonsense))),
        "{got}"
    );
    assert!(sha256_hex("/nonexistent/measure").is_err());
}

#[test]
fn an_executable_that_cannot_start_is_a_refusal() {
    let mut m = measure("unstartable", "echo '{\"values\":[]}'", 5);
    let mut perms = std::fs::metadata(&m.path)
        .unwrap_or_else(|e| panic!("{e}"))
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o644);
    std::fs::set_permissions(&m.path, perms).unwrap_or_else(|e| panic!("{e}"));
    m.sha256 = sha256_hex(&m.path).unwrap_or_else(|e| panic!("{e}"));
    let got = refusal(&m, &[]);
    assert!(
        got.starts_with(&format!("{}cannot start: ", says(&m))),
        "{got}"
    );
}

#[test]
fn an_allowlist_registers_its_processes() {
    let m = measure(
        "allow",
        "cat > /dev/null; echo '{\"values\":[{\"exact\":\"7\"}]}'",
        5,
    );
    let text = format!(
        "puzzle-notation 1\nmeasures\n  allow seven = {} sha256-{} licence MIT timeout 5\n",
        m.path, m.sha256
    );
    let reg = Registry::from_allowlist("measures", &text, Priority::Background)
        .unwrap_or_else(|e| panic!("{e}"));
    let given = Given {
        puzzle: n("p"),
        lines: vec![],
    };
    let fill = Fill {
        puzzle: n("p"),
        finds: vec![],
    };
    let seven = reg
        .get(&n("seven"))
        .unwrap_or_else(|| panic!("not registered"));
    assert!(
        seven
            .eval_batch(
                &Context {
                    given: &given,
                    fill: &fill
                },
                &[Value::Elem(n("a"))]
            )
            .is_ok()
    );
    for bad in [
        "puzzle-notation 1\nmeasures\n  allow x = /bin/true\n",
        "puzzle-notation 1\nnot-measures\n",
        "measures\n",
        "puzzle-notation 1\nmeasures\n  allow x = /p sha256-ab licence MIT timeout soon\n",
    ] {
        assert!(
            Registry::from_allowlist("m", bad, Priority::Background).is_err(),
            "{bad:?}"
        );
    }
    let _: Option<&dyn Measures> = None;
}

/// The niceness of process `pid`, as `ps` reports it.
fn nice_of(pid: u32) -> String {
    let out = std::process::Command::new("ps")
        .args(["-o", "nice=", "-p", &pid.to_string()])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn workers_start_in_the_background_unless_foreground() {
    let mut m = measure(
        "nice",
        "cat > /dev/null; n=$(ps -o nice= -p $$ | tr -d ' '); echo \"{\\\"values\\\":[{\\\"exact\\\":\\\"$n\\\"}]}\"",
        5,
    );
    let nice = |m: &ProcessMeasure| match ctx_run(m, &[Value::Elem(n("a"))]).as_deref() {
        Ok([Output::Exact(q)]) => q.to_string(),
        other => panic!("{other:?}"),
    };
    assert_eq!(nice(&m), "19", "background is nice 19 (V8)");
    m.priority = Priority::Foreground;
    assert_eq!(
        nice(&m),
        nice_of(std::process::id()),
        "foreground keeps ours"
    );
}

#[test]
fn priority_never_changes_a_result() {
    let mut m = measure(
        "same",
        "cat > /dev/null; echo '{\"values\":[{\"exact\":\"3/4\"}]}'",
        5,
    );
    let background = ctx_run(&m, &[Value::Elem(n("a"))]);
    m.priority = Priority::Foreground;
    assert_eq!(ctx_run(&m, &[Value::Elem(n("a"))]), background);
}

#[test]
fn the_request_names_the_implementation() {
    let m = measure(
        "named-impl",
        "case \"$(cat)\" in *'\"measure\":\"named-impl\"'*) echo '{\"values\":[{\"exact\":\"1\"}]}';; *) echo '{\"values\":[{\"exact\":\"0\"}]}';; esac",
        30,
    );
    assert_eq!(
        ctx_run(&m, &[Value::Func(n("seat"))]),
        Ok(vec![Output::Exact(
            puzzle_notation::exact::Rational::from_integer(1)
        )])
    );
}
