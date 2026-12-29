//! Exercise the public command with a redistributable application and external scripts.
#![cfg(feature = "gui")]
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
fn fixture() -> PathBuf {
    root().join("tests/toolbox-showcase/toolbox-showcase.sit")
}
fn invoke(archive: &Path, script: &Path, output: &Path, reference: Option<&Path>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_systemless"));
    cmd.arg(archive)
        .args(["--headless", "--prefer-classic-68k", "--play-script"])
        .arg(script)
        .arg("--play-output")
        .arg(output);
    if let Some(reference) = reference {
        cmd.arg("--play-reference").arg(reference);
    }
    cmd.output().expect("run Systemless")
}
fn report(output: &Path) -> Value {
    serde_json::from_slice(&fs::read(output.join("report.json")).unwrap()).unwrap()
}

#[test]
fn showcase_inputs_captures_and_exact_replay() {
    let temp = tempfile::tempdir().unwrap();
    let script = root().join("tests/play/toolbox-showcase.json");
    let first = temp.path().join("first");
    let output = invoke(&fixture(), &script, &first, None);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result = report(&first);
    assert_eq!(result["status"], "passed");
    assert_eq!(result["assertions"], 2);
    assert_eq!(result["architecture"], "68k");
    let graphics = image::open(first.join("graphics.png")).unwrap().to_rgb8();
    let controls = image::open(first.join("controls.png")).unwrap().to_rgb8();
    assert_ne!(
        graphics, controls,
        "the input sequence must change the page"
    );
    let replay = temp.path().join("replay");
    let output = invoke(&fixture(), &script, &replay, Some(&first));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(report(&replay)["assertions"], 4);
    for checkpoint in report(&replay)["checkpoints"].as_array().unwrap() {
        assert_eq!(checkpoint["differing_pixels"], 0);
    }
    let retained = fs::read(first.join("report.json")).unwrap();
    assert!(!invoke(&fixture(), &script, &first, None).status.success());
    assert_eq!(retained, fs::read(first.join("report.json")).unwrap());
    fs::remove_file(first.join("graphics.png")).unwrap();
    let missing = temp.path().join("missing-reference");
    assert!(!invoke(&fixture(), &script, &missing, Some(&first))
        .status
        .success());
    assert!(report(&missing)["error"]
        .as_str()
        .unwrap()
        .contains("reference"));
}

#[test]
fn failures_are_nonzero_with_machine_readable_reports() {
    let temp = tempfile::tempdir().unwrap();
    let cases = [
        (
            "assertion",
            json!([{"type":"assert_pixel","x":100000,"y":0,"rgb":[0,0,0]}]),
            "outside",
        ),
        (
            "timeout",
            json!([{"type":"run_until_pixel","x":0,"y":0,"rgb":[1,2,3],"timeout_ticks":1}]),
            "timed out",
        ),
        ("budget", json!([{"type":"run","ticks":3}]), "max_ticks"),
        (
            "unknown",
            json!([{"type":"run","ticks":1,"ignored_typo":true}]),
            "unknown field",
        ),
    ];
    for (name, actions, expected) in cases {
        let script = temp.path().join(format!("{name}.json"));
        fs::write(
            &script,
            serde_json::to_vec(
                &json!({"version":1,"clock":"frontend_ticks","max_ticks":2,"actions":actions}),
            )
            .unwrap(),
        )
        .unwrap();
        let output = temp.path().join(name);
        assert!(
            !invoke(&fixture(), &script, &output, None).status.success(),
            "{name}"
        );
        let result = report(&output);
        assert_eq!(result["status"], "failed");
        assert!(
            result["error"].as_str().unwrap().contains(expected),
            "{result}"
        );
    }
    let output = temp.path().join("missing-archive");
    assert!(!invoke(
        &temp.path().join("missing.sit"),
        &root().join("tests/play/toolbox-showcase.json"),
        &output,
        None
    )
    .status
    .success());
    assert!(report(&output)["error"].as_str().unwrap().contains("load"));
}

/// A resource fork holding one resource, ID 0.
fn resource_fork(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let data_len = 4 + data.len() as u32;
    let mut fork = vec![0; 256];
    for (at, value) in [(0, 256), (4, 256 + data_len), (8, data_len), (12, 50)] {
        fork[at..at + 4].copy_from_slice(&u32::to_be_bytes(value));
    }
    fork.extend((data.len() as u32).to_be_bytes());
    fork.extend(data);
    let map = fork.len();
    fork.resize(map + 50, 0);
    fork[map + 24..map + 28].copy_from_slice(&[0, 28, 0, 50]);
    fork[map + 30..map + 34].copy_from_slice(kind);
    fork[map + 36..map + 38].copy_from_slice(&[0, 10]);
    fork[map + 40..map + 42].copy_from_slice(&[0xFF, 0xFF]);
    fork
}

/// A MacBinary application whose `CODE` 0 resource is `code0`.
fn macbinary_application(name: &str, code0: &[u8]) -> Vec<u8> {
    let fork = resource_fork(b"CODE", code0);
    let mut file = vec![0; 128];
    file[1] = name.len() as u8;
    file[2..2 + name.len()].copy_from_slice(name.as_bytes());
    file[65..73].copy_from_slice(b"APPLTEST");
    file[87..91].copy_from_slice(&(fork.len() as u32).to_be_bytes());
    file.extend(&fork);
    file.resize(file.len().next_multiple_of(128), 0);
    file
}

/// Run `game` with `args`, choosing `program` if given; return the exit status
/// and stderr.
fn failed_launch(game: &Path, args: &[&str], program: Option<&str>) -> (Option<i32>, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_systemless"));
    cmd.arg(game)
        .args(args)
        .env_remove("SYSTEMLESS_LOAD_EXECUTABLE")
        .env_remove("SYSTEMLESS_DESKTOP_RUNTIME");
    if let Some(program) = program {
        cmd.env("SYSTEMLESS_LOAD_EXECUTABLE", program);
    }
    let output = cmd.output().expect("run Systemless");
    let stderr = String::from_utf8(output.stderr).unwrap();
    (output.status.code(), stderr)
}

#[test]
fn failed_launch_names_the_selected_program_and_the_others() {
    let temp = tempfile::tempdir().unwrap();
    let disc = temp.path().join("Titanic1");
    fs::create_dir(&disc).unwrap();
    // `CODE` 0 is too short to launch from.
    fs::write(
        disc.join("Click Me"),
        macbinary_application("Click Me", &[0; 2]),
    )
    .unwrap();
    fs::write(
        disc.join("Titanic"),
        macbinary_application("Titanic", &[0; 128]),
    )
    .unwrap();
    let script = root().join("tests/play/toolbox-showcase.json");
    let play = temp.path().join("play");

    for (args, status, error) in [
        (
            vec!["--headless", "--max-ticks", "1"],
            101,
            "Failed to load game: \"Failed to load app\"",
        ),
        (
            vec!["--headless", "--max-instructions", "1"],
            101,
            "Failed to load game: \"Failed to load app\"",
        ),
        (
            vec![
                "--headless",
                "--play-script",
                script.to_str().unwrap(),
                "--play-output",
                play.to_str().unwrap(),
            ],
            1,
            "Failed to load app",
        ),
    ] {
        let (code, stderr) = failed_launch(&disc, &args, Some("Click Me"));
        assert_eq!(code, Some(status), "{args:?}: {stderr}");
        assert!(stderr.contains(error), "{args:?}: {stderr}");
        assert_eq!(
            stderr.matches("Selected executable: Click Me\n").count(),
            1,
            "{args:?}: {stderr}"
        );
        assert!(stderr.contains("  * Click Me\n"), "{args:?}: {stderr}");
        assert!(stderr.contains("    Titanic\n"), "{args:?}: {stderr}");
    }
}

/// The loader panics on some malformed programs instead of returning an error.
#[test]
fn launch_that_panics_names_the_programs() {
    let temp = tempfile::tempdir().unwrap();
    let disc = temp.path().join("Titanic1");
    fs::create_dir(&disc).unwrap();
    // An odd size above A5 puts `CODE` 0 at an odd address.
    let mut code0 = [0; 128];
    code0[3] = 1;
    fs::write(
        disc.join("Click Me"),
        macbinary_application("Click Me", &code0),
    )
    .unwrap();
    fs::write(
        disc.join("Titanic"),
        macbinary_application("Titanic", &[0; 128]),
    )
    .unwrap();

    let mut launches = vec![
        vec!["--headless", "--max-ticks", "1"],
        vec!["--headless", "--max-instructions", "1"],
    ];
    // The native identity check loads the program before any window opens. Keep
    // this last: the launches above prove that loading it panics.
    if cfg!(target_os = "macos") {
        launches.push(vec![]);
    }
    for args in launches {
        let (code, stderr) = failed_launch(&disc, &args, Some("Click Me"));
        assert_eq!(code, Some(101), "{args:?}: {stderr}");
        for (line, count) in [
            ("CODE allocation must be word-aligned", 1),
            ("Selected executable: Click Me\n", 1),
            ("  * Click Me\n", 1),
            ("    Titanic\n", 1),
        ] {
            assert_eq!(stderr.matches(line).count(), count, "{args:?}: {stderr}");
        }
    }
}

#[test]
fn unreadable_file_names_no_programs() {
    let temp = tempfile::tempdir().unwrap();
    let notes = temp.path().join("notes.txt");
    fs::write(&notes, "not a Mac file\n").unwrap();
    let (code, stderr) = failed_launch(&notes, &["--headless", "--max-ticks", "1"], None);
    assert_eq!(code, Some(101), "{stderr}");
    assert!(stderr.contains("Failed to load game"), "{stderr}");
    assert!(!stderr.contains("executable"), "{stderr}");
    assert!(!stderr.contains("candidates"), "{stderr}");
}

/// Opening a file for its resource fork records its path before anything shows
/// that it is a program.
#[test]
#[cfg(target_os = "macos")]
fn document_with_a_resource_fork_is_not_named_as_a_program() {
    let temp = tempfile::tempdir().unwrap();
    let letter = temp.path().join("letter.txt");
    fs::write(&letter, "Dear Sir\n".repeat(40)).unwrap();
    fs::write(
        letter.join("..namedfork/rsrc"),
        resource_fork(b"STR ", b"\x05Hello"),
    )
    .unwrap();
    for args in [
        ["--headless", "--max-ticks", "1"],
        ["--headless", "--max-instructions", "1"],
    ] {
        let (code, stderr) = failed_launch(&letter, &args, None);
        assert_eq!(code, Some(101), "{stderr}");
        assert!(stderr.contains("Failed to load app"), "{stderr}");
        assert!(!stderr.contains("executable"), "{stderr}");
    }
}
