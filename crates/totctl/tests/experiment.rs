//! `totctl experiment check|run` (#203, generated-world slice).
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Output};

fn totctl(args: &[&str], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_totctl"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn ok(out: &Output) -> String {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout.clone()).unwrap()
}

fn err(out: &Output) -> String {
    assert!(
        !out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    String::from_utf8(out.stderr.clone()).unwrap()
}

#[test]
fn manifests_validate_expand_run_reproducibly_and_never_overwrite() {
    let dir = std::env::temp_dir().join(format!("totengine-experiment-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(
        dir.join("Rules.txt"),
        format!(
            "{}\n{}",
            include_str!("../../engine/tests/fixtures/campaign-rules.txt"),
            include_str!("../../engine/tests/fixtures/builtin-settings.txt")
        ),
    )
    .unwrap();
    let manifest = serde_json::json!({
        "format": "totengine-experiment 1",
        "name": "difficulty-sweep",
        "start": {"kind": "generated", "rules": "Rules.txt", "width": 40, "height": 30},
        "policies": {"default": "builtin-1"},
        "rounds": 6,
        "seeds": [3, 5],
        "variants": [
            {"name": "easy", "difficulty": 0},
            {"name": "hard", "difficulty": 4, "policy": "ai-v1"}
        ]
    });
    let write = |name: &str, value: &serde_json::Value| {
        std::fs::write(dir.join(name), serde_json::to_string_pretty(value).unwrap()).unwrap();
    };
    write("m.json", &manifest);

    // check: four runs, seed variation separate from deliberate changes.
    let check = ok(&totctl(&["experiment", "check", "m.json"], &dir));
    assert!(check.contains("runs        : 4\n"), "{check}");
    assert!(check.contains("easy-s3"), "{check}");
    assert!(check.contains("changed difficulty=0"), "{check}");
    assert!(
        check.contains("changed difficulty=4,policy=\"ai-v1\""),
        "{check}"
    );

    // run: every run completes and writes a verifiable recording.
    let text = ok(&totctl(
        &["experiment", "run", "m.json", "--out", "out1"],
        &dir,
    ));
    assert_eq!(
        text,
        std::fs::read_to_string(dir.join("out1/summary.txt")).unwrap()
    );
    let summary: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("out1/summary.json")).unwrap())
            .unwrap();
    assert_eq!(summary["format"], "totengine-experiment-summary 1");
    let runs = summary["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 4);
    for run in runs {
        assert_eq!(run["status"], "completed", "{run}");
        let recording = format!("out1/{}", run["recording"].as_str().unwrap());
        let verified = ok(&totctl(
            &["record", "verify", &recording, "Rules.txt"],
            &dir,
        ));
        assert!(
            verified.contains(&format!(
                "fingerprint {}",
                run["fingerprint"].as_str().unwrap()
            )),
            "{verified}"
        );
    }

    // A run equals the plain `totctl campaign` with the same options.
    let hard = runs.iter().find(|r| r["id"] == "hard-s3").unwrap();
    let campaign = ok(&totctl(
        &[
            "campaign",
            "Rules.txt",
            "--policy",
            "ai-v1",
            "--seed",
            "3",
            "--difficulty",
            "4",
            "--width",
            "40",
            "--height",
            "30",
            "--turns",
            "6",
        ],
        &dir,
    ));
    assert!(
        campaign.contains(&format!(
            "fingerprint : {}",
            hard["fingerprint"].as_str().unwrap()
        )),
        "{campaign}"
    );

    // The same manifest reproduces byte-identical outputs.
    ok(&totctl(
        &["experiment", "run", "m.json", "--out", "out2"],
        &dir,
    ));
    for file in [
        "summary.json",
        "summary.txt",
        "easy-s3.totrec",
        "hard-s5.totrec",
    ] {
        assert_eq!(
            std::fs::read(dir.join("out1").join(file)).unwrap(),
            std::fs::read(dir.join("out2").join(file)).unwrap(),
            "{file}"
        );
    }

    // Existing outputs are never overwritten.
    let before = std::fs::read(dir.join("out1/summary.json")).unwrap();
    let again = err(&totctl(
        &["experiment", "run", "m.json", "--out", "out1"],
        &dir,
    ));
    assert!(again.contains("never overwritten"), "{again}");
    assert_eq!(
        std::fs::read(dir.join("out1/summary.json")).unwrap(),
        before
    );

    // Invalid manifests are rejected before anything runs.
    let with = |patch: serde_json::Value| {
        let mut m = manifest.clone();
        for (k, v) in patch.as_object().unwrap() {
            m[k] = v.clone();
        }
        m
    };
    let mut start_bad = manifest.clone();
    start_bad["start"]["width"] = serde_json::json!(5);
    let mut pinned = manifest.clone();
    pinned["start"]["rules_identity"] = serde_json::json!("1 0000000000000000");
    let mut extra = manifest.clone();
    extra["start"]["sea"] = serde_json::json!(true);
    let cases = [
        (
            with(serde_json::json!({"format": "totengine-experiment 2"})),
            "unsupported manifest format",
        ),
        (
            with(serde_json::json!({"start": {"kind": "scenario", "path": "X.SCN"}})),
            "admitted scenario entry",
        ),
        (
            with(
                serde_json::json!({"policies": {"default": "builtin-1", "per_civ": {"3": "ai-v1"}}}),
            ),
            "mixed policies are not supported",
        ),
        (
            with(serde_json::json!({"policies": {"default": "random"}})),
            "policy",
        ),
        (with(serde_json::json!({"seeds": []})), "at least one seed"),
        (
            with(serde_json::json!({"seeds": [1, 1]})),
            "must not repeat",
        ),
        (with(serde_json::json!({"rounds": 0})), "rounds must be"),
        (with(serde_json::json!({"engine": "0.0.1"})), "pins engine"),
        (
            with(serde_json::json!({"variants": [{"name": "a"}, {"name": "a"}]})),
            "unique",
        ),
        (
            with(serde_json::json!({"variants": [{"name": "a b"}]})),
            "letters, digits",
        ),
        (
            with(serde_json::json!({"variants": [{"name": "x", "colour": 1}]})),
            "invalid manifest",
        ),
        (
            with(serde_json::json!({"seeds": (0..300).collect::<Vec<u32>>()})),
            "exceeds 256 runs",
        ),
        (start_bad, "run easy-s3"),
        (pinned, "Rules identity differs"),
        (extra, "invalid manifest"),
    ];
    for (i, (bad, message)) in cases.into_iter().enumerate() {
        let name = format!("bad{i}.json");
        write(&name, &bad);
        let e = err(&totctl(&["experiment", "check", &name], &dir));
        assert!(e.contains(message), "case {i}: {message:?} not in {e}");
        let out = format!("never{i}");
        err(&totctl(&["experiment", "run", &name, "--out", &out], &dir));
        assert!(
            !dir.join(&out).exists(),
            "a rejected manifest creates no output"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// A fresh folder holding Rules.txt and `m.json`: two variants x two seeds.
fn batch_dir(tag: &str, rounds: u32) -> (std::path::PathBuf, serde_json::Value) {
    let dir =
        std::env::temp_dir().join(format!("totengine-experiment-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(
        dir.join("Rules.txt"),
        format!(
            "{}\n{}",
            include_str!("../../engine/tests/fixtures/campaign-rules.txt"),
            include_str!("../../engine/tests/fixtures/builtin-settings.txt")
        ),
    )
    .unwrap();
    let manifest = serde_json::json!({
        "format": "totengine-experiment 1",
        "name": "batch",
        "start": {"kind": "generated", "rules": "Rules.txt", "width": 40, "height": 30},
        "rounds": rounds,
        "seeds": [3, 5],
        "variants": [
            {"name": "easy", "difficulty": 0},
            {"name": "hard", "difficulty": 4, "policy": "ai-v1"}
        ]
    });
    write_json(&dir.join("m.json"), &manifest);
    (dir, manifest)
}

fn write_json(path: &Path, value: &serde_json::Value) {
    std::fs::write(path, serde_json::to_string_pretty(value).unwrap()).unwrap();
}

/// Every file of a folder with its bytes.
fn contents(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().into_string().unwrap(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect()
}

fn assert_same(a: &Path, b: &Path) {
    let (a, b) = (contents(a), contents(b));
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "file lists differ"
    );
    for (name, bytes) in &a {
        assert!(*bytes == b[name], "{name} differs");
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir(to).unwrap();
    for (name, bytes) in contents(from) {
        std::fs::write(to.join(name), bytes).unwrap();
    }
}

fn remove(dir: &Path, names: &[&str]) {
    for name in names {
        std::fs::remove_file(dir.join(name)).unwrap();
    }
}

const RUN: [&str; 5] = ["experiment", "run", "m.json", "--out", "full"];

fn resume(dir: &Path, out: &str) -> Output {
    totctl(&["experiment", "resume", "m.json", "--out", out], dir)
}

/// Rewrite a recording's order log, keeping the file well formed (section and
/// log fingerprints recomputed), so only its content differs.
fn plant(from: &Path, to: &Path, edit: impl Fn(&mut Vec<String>)) {
    let mut bundle = tot_record::Bundle::decode(&std::fs::read_to_string(from).unwrap()).unwrap();
    let gameplay = bundle.gameplay.take().unwrap();
    let (head, rest) = gameplay.split_once("\nlog ").unwrap();
    let (_, log) = rest.split_once('\n').unwrap();
    let mut lines: Vec<String> = log.lines().map(str::to_string).collect();
    edit(&mut lines);
    let log: String = lines.iter().map(|l| format!("{l}\n")).collect();
    bundle.gameplay = Some(format!("{head}\nlog {}\n{log}", tot_record::identity(&log)));
    std::fs::write(to, bundle.encode().unwrap()).unwrap();
}

#[test]
fn an_interrupted_batch_resumes_byte_identically() {
    let (dir, _) = batch_dir("resume", 8);
    ok(&totctl(&RUN, &dir));
    let full = dir.join("full");

    // Resuming a finished batch verifies it and changes nothing.
    let before = contents(&full);
    let text = ok(&resume(&dir, "full"));
    assert_eq!(
        text.matches("kept (recording verified)").count(),
        4,
        "{text}"
    );
    assert_eq!(before, contents(&full));

    // Interrupted between two runs: two finished, two not started.
    let between = dir.join("between");
    copy_dir(&full, &between);
    remove(
        &between,
        &[
            "summary.json",
            "summary.txt",
            "hard-s3.totrec",
            "hard-s5.totrec",
        ],
    );
    let text = ok(&resume(&dir, "between"));
    assert_eq!(
        text.matches("kept (recording verified)").count(),
        2,
        "{text}"
    );
    assert_eq!(text.matches("run (no recording)").count(), 2, "{text}");
    assert!(text.ends_with(&std::fs::read_to_string(full.join("summary.txt")).unwrap()));
    assert_same(&full, &between);

    // Interrupted inside a run, during the write of its recording.
    let inside = dir.join("inside");
    copy_dir(&full, &inside);
    let whole = std::fs::read(inside.join("easy-s5.totrec")).unwrap();
    remove(
        &inside,
        &[
            "summary.json",
            "summary.txt",
            "easy-s5.totrec",
            "hard-s3.totrec",
            "hard-s5.totrec",
        ],
    );
    std::fs::write(inside.join("easy-s5.running"), "run in progress\n").unwrap();
    std::fs::write(
        inside.join(".totrec-partial-abc123"),
        &whole[..whole.len() / 2],
    )
    .unwrap();
    let text = ok(&resume(&dir, "inside"));
    assert!(
        text.contains(&format!(
            "removed     : partial write .totrec-partial-abc123 ({} bytes)",
            whole.len() / 2
        )),
        "{text}"
    );
    assert!(
        text.contains("rerun (was interrupted while running)"),
        "{text}"
    );
    assert_same(&full, &inside);

    // Interrupted between the two summaries.
    remove(&inside, &["summary.txt"]);
    ok(&resume(&dir, "inside"));
    assert_same(&full, &inside);

    // Interrupted before anything was written.
    std::fs::create_dir(dir.join("empty")).unwrap();
    ok(&resume(&dir, "empty"));
    assert_same(&full, &dir.join("empty"));

    // A folder that is not a batch is left alone.
    std::fs::create_dir(dir.join("other")).unwrap();
    std::fs::write(dir.join("other/notes.txt"), "mine").unwrap();
    let e = err(&resume(&dir, "other"));
    assert!(e.contains("no batch.json"), "{e}");
    assert_eq!(contents(&dir.join("other")).len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_killed_run_resumes_byte_identically() {
    let (dir, _) = batch_dir("kill", 100);
    ok(&totctl(&RUN, &dir));
    let killed = dir.join("killed");
    // Kill the process while its second run is computing. Should a loaded
    // machine let that run finish first, try again.
    let inside = |attempt: u32| {
        let _ = std::fs::remove_dir_all(&killed);
        let mut child = Command::new(env!("CARGO_BIN_EXE_totctl"))
            .args(["experiment", "run", "m.json", "--out", "killed"])
            .current_dir(&dir)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        while !killed.join("easy-s5.running").exists() && child.try_wait().unwrap().is_none() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let _ = child.kill();
        child.wait().unwrap();
        let hit =
            killed.join("easy-s5.running").exists() && !killed.join("easy-s5.totrec").exists();
        assert!(hit || attempt < 9, "never interrupted inside a run");
        hit
    };
    assert!((0..10).any(inside));
    assert!(!killed.join("summary.json").exists());
    let text = ok(&resume(&dir, "killed"));
    assert!(
        text.contains("rerun (was interrupted while running)"),
        "{text}"
    );
    assert_same(&dir.join("full"), &killed);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn resume_rejects_changes_and_never_overwrites_a_bad_recording() {
    let (dir, manifest) = batch_dir("reject", 6);
    ok(&totctl(&RUN, &dir));
    let full = dir.join("full");
    let out = dir.join("part");
    copy_dir(&full, &out);
    remove(&out, &["summary.json", "summary.txt", "hard-s5.totrec"]);
    let before = contents(&out);

    // A changed manifest or Rules is refused and nothing is touched.
    let mut rounds = manifest.clone();
    rounds["rounds"] = serde_json::json!(7);
    let mut seeds = manifest.clone();
    seeds["seeds"] = serde_json::json!([3, 5, 7]);
    for (changed, field) in [(rounds, "rounds"), (seeds, "runs")] {
        write_json(&dir.join("m.json"), &changed);
        let e = err(&resume(&dir, "part"));
        assert!(e.contains("different batch"), "{e}");
        assert!(e.contains("manifest (folder"), "{e}");
        assert!(e.contains(&format!("{field} (folder")), "{e}");
        assert_eq!(before, contents(&out));
    }
    write_json(&dir.join("m.json"), &manifest);
    let rules = std::fs::read_to_string(dir.join("Rules.txt")).unwrap();
    let changed = rules.replacen("Runners,", "Walkers,", 1);
    assert_ne!(rules, changed);
    std::fs::write(dir.join("Rules.txt"), changed).unwrap();
    let e = err(&resume(&dir, "part"));
    assert!(e.contains("rules (folder"), "{e}");
    assert_eq!(before, contents(&out));
    std::fs::write(dir.join("Rules.txt"), &rules).unwrap();

    // Bad finished recordings: truncated, altered but well formed, and one
    // copied from another run. Each is reported and kept; the rest finishes.
    let whole = std::fs::read(full.join("easy-s3.totrec")).unwrap();
    std::fs::write(out.join("easy-s3.totrec"), &whole[..whole.len() - 20]).unwrap();
    plant(
        &full.join("easy-s5.totrec"),
        &out.join("easy-s5.totrec"),
        |lines| {
            lines.pop();
        },
    );
    std::fs::copy(full.join("easy-s3.totrec"), out.join("hard-s3.totrec")).unwrap();
    let bad = contents(&out);
    let output = resume(&dir, "part");
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.matches("REJECTED, left as it is").count(), 3, "{text}");
    assert!(
        text.contains("incomplete  : 3 of 4 runs rejected"),
        "{text}"
    );
    let after = contents(&out);
    for name in ["easy-s3.totrec", "easy-s5.totrec", "hard-s3.totrec"] {
        assert_eq!(after[name], bad[name], "{name} was touched");
    }
    assert_eq!(after["hard-s5.totrec"], contents(&full)["hard-s5.totrec"]);
    assert!(!after.contains_key("summary.json"));
    remove(
        &out,
        &["easy-s3.totrec", "easy-s5.totrec", "hard-s3.totrec"],
    );
    ok(&resume(&dir, "part"));
    assert_same(&full, &out);

    // An existing summary that disagrees is not replaced either.
    std::fs::write(out.join("summary.txt"), "edited\n").unwrap();
    let e = err(&resume(&dir, "part"));
    assert!(e.contains("left as it is"), "{e}");
    assert_eq!(contents(&out)["summary.txt"], b"edited\n");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compare_names_the_first_divergence() {
    let (dir, _) = batch_dir("compare", 6);
    ok(&totctl(&RUN, &dir));
    ok(&totctl(
        &["experiment", "run", "m.json", "--out", "again"],
        &dir,
    ));
    let compare = |a: &str, b: &str| {
        let out = totctl(&["experiment", "compare", a, b], &dir);
        (
            out.status.code(),
            String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap(),
        )
    };
    for id in ["easy-s3", "hard-s5"] {
        let (code, text) = compare(&format!("full/{id}.totrec"), &format!("again/{id}.totrec"));
        assert_eq!(code, Some(0), "{text}");
        assert!(text.contains("divergence  : none (6 rounds, "), "{text}");
        assert!(
            text.contains("same engine, rules, setup and policy"),
            "{text}"
        );
    }

    // Plant a different third order in round 4.
    let source = dir.join("full/easy-s3.totrec");
    let third_of_round_4 = |lines: &[String]| {
        let mut ends = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.starts_with("R "));
        ends.nth(2).unwrap().0 + 3
    };
    let planted = std::cell::RefCell::new((String::new(), String::new()));
    plant(&source, &dir.join("order.totrec"), |lines| {
        let at = third_of_round_4(lines);
        let old = lines[at].clone();
        assert!(old.starts_with("T 4 C "), "{old}");
        let civ = old.split(' ').nth(3).unwrap().to_string();
        lines[at] = format!("T 4 C {civ} revolution = revolution-started");
        *planted.borrow_mut() = (old, civ);
    });
    let (old, civ) = planted.into_inner();
    let (code, text) = compare("full/easy-s3.totrec", "order.totrec");
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains(&format!(
            "divergence  : round 4, order 3 of the round, civ {civ}\n  a         : {old}\n  \
             b         : T 4 C {civ} revolution = revolution-started\n"
        )),
        "{text}"
    );

    // The same orders but a different state at the end of round 2.
    plant(&source, &dir.join("state.totrec"), |lines| {
        let at = lines.iter().position(|l| l.starts_with("R 3 ")).unwrap();
        lines[at] = "R 3 0000000000000000".into();
    });
    let (code, text) = compare("full/easy-s3.totrec", "state.totrec");
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("divergence  : round 2, state at the end of the round"),
        "{text}"
    );

    // One log stops early.
    plant(&source, &dir.join("short.totrec"), |lines| {
        let at = lines.iter().position(|l| l.starts_with("R 6 ")).unwrap();
        lines.truncate(at + 1);
    });
    let (code, text) = compare("full/easy-s3.totrec", "short.totrec");
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("divergence  : round 6, order 1: b has no more orders"),
        "{text}"
    );

    // Controlled runs: the declared differences and the first divergence.
    let (code, text) = compare("full/easy-s3.totrec", "full/hard-s3.totrec");
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("differ in setup, policy"), "{text}");
    assert!(text.contains("divergence  : round "), "{text}");

    let (code, text) = compare("full/easy-s3.totrec", "m.json");
    assert_eq!(code, Some(2), "{text}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reports_state_stops_and_stalls_and_leaves_objectives_unknown() {
    let (dir, _) = batch_dir("report", 6);
    ok(&totctl(&RUN, &dir));
    let report = |extra: &[&str]| {
        let mut args = vec!["experiment", "report", "full"];
        args.extend_from_slice(extra);
        ok(&totctl(&args, &dir))
    };
    let json = |extra: &[&str]| -> serde_json::Value {
        let mut args = vec!["--json"];
        args.extend_from_slice(extra);
        serde_json::from_str(&report(&args)).unwrap()
    };
    let before = contents(&dir.join("full"));
    let value = json(&[]);
    assert_eq!(value["format"], "totengine-experiment-report 1");
    assert_eq!(value["stall_rounds"], 10);
    for run in value["runs"].as_array().unwrap() {
        assert_eq!(run["status"], "completed", "{run}");
        assert_eq!(run["stop"], "turn-limit");
        assert_eq!(run["rounds_played"], 6);
        assert_eq!(run["objective"], "unknown");
        assert_eq!(run["halted"], false);
        assert_eq!(run["stalled"], false);
    }
    assert!(report(&[]).contains("easy-s3"));
    assert_eq!(before, contents(&dir.join("full")), "report writes nothing");

    // Rounds 3 to 6 with no accepted order but `end`: idle from round 3 on.
    let path = dir.join("full/easy-s3.totrec");
    plant(&path.clone(), &path, |lines| {
        let from = lines.iter().position(|l| l.starts_with("R 3 ")).unwrap();
        let mut at = 0;
        lines.retain(|l| {
            at += 1;
            at <= from + 1 || !l.starts_with("T ") || l.ends_with(" = ended")
        });
    });
    let stalled = json(&["--stall-rounds", "4"]);
    assert_eq!(stalled["runs"][0]["idle_rounds"], 4, "{stalled}");
    assert_eq!(stalled["runs"][0]["last_action_round"], 2);
    assert_eq!(stalled["runs"][0]["stalled"], true);
    assert_eq!(json(&["--stall-rounds", "5"])["runs"][0]["stalled"], false);

    // Missing and damaged recordings keep the others' rows.
    remove(&dir.join("full"), &["easy-s5.totrec", "summary.json"]);
    std::fs::write(dir.join("full/hard-s3.totrec"), "junk\n").unwrap();
    let value = json(&[]);
    let status: Vec<&str> = value["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["status"].as_str().unwrap())
        .collect();
    assert_eq!(
        status,
        ["completed", "unfinished", "unreadable", "completed"]
    );
    err(&totctl(&["experiment", "report", "nowhere"], &dir));
    err(&totctl(
        &["experiment", "report", "full", "--stall-rounds", "0"],
        &dir,
    ));
    std::fs::remove_dir_all(dir).unwrap();
}

/// #567: the new-game choices in the base start and in variants.
#[test]
fn manifests_take_the_new_game_choices() {
    let dir = std::env::temp_dir().join(format!("totengine-choices-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(
        dir.join("Rules.txt"),
        format!(
            "{}\n{}",
            include_str!("../../engine/tests/fixtures/campaign-rules.txt"),
            include_str!("../../engine/tests/fixtures/builtin-settings.txt")
        ),
    )
    .unwrap();
    let manifest = serde_json::json!({
        "format": "totengine-experiment 1",
        "name": "choices",
        "start": {"kind": "generated", "rules": "Rules.txt", "width": 40, "height": 30,
                  "choices": {"barbarians": 3, "tribes": true}},
        "rounds": 2,
        "seeds": [3],
        "variants": [
            {"name": "plain"},
            {"name": "wet", "choices": {"climate": 1, "barbarians": 0}}
        ]
    });
    std::fs::write(dir.join("m.json"), manifest.to_string()).unwrap();
    let check = ok(&totctl(&["experiment", "check", "m.json"], &dir));
    assert!(check.contains("barbarians"), "{check}");
    let text = ok(&totctl(
        &["experiment", "run", "m.json", "--out", "out"],
        &dir,
    ));
    assert!(
        text.contains("plain-s3") && text.contains("wet-s3"),
        "{text}"
    );
    let results = std::fs::read_to_string(dir.join("out/summary.json")).unwrap();
    assert!(results.contains("barbarians=3 tribes=1"), "{results}");
    assert!(results.contains("tribes=1 climate=1"), "{results}");
    let _ = std::fs::remove_dir_all(&dir);
}
