//! The result of a scenario about nobody in particular, AE 1200 BC, watched to its deadline.
use super::*;

#[test]
fn every_civ_has_its_own_verdict_where_nobody_is_the_protagonist() {
    let path = "Scenario/ToT_AE-1200BC/ae-1200b.scn";
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    if !Path::new(&home).join(path).is_file() {
        return;
    }
    let (resources, mut files) = Resources::load_scenario(Path::new(&home), path).unwrap();
    // Maximum Turns, no protagonist, the four thresholds: the scenario ends after a turn here.
    let words = |limit: i16| -> Vec<u8> {
        let words = [limit, 0, 45, 30, 20, 10];
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    };
    let stored = words(150);
    let at: Vec<usize> = (0..files.bytes.len() - 12)
        .filter(|&i| files.bytes[i..i + 12] == stored[..])
        .collect();
    assert_eq!(at.len(), 1);
    files.bytes[at[0]..at[0] + 12].copy_from_slice(&words(2));

    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.watch_for_tests(resources, files, 5);
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while !matches!(c.modal, Some(Modal::Ending(_))) {
        assert!(std::time::Instant::now() < limit, "{}", c.status);
        input(&mut c, Input::Tick);
    }
    let shown = |c: &Client| match &c.modal {
        Some(Modal::Ending(s)) => s.lines.iter().map(|l| l.1.clone()).collect::<Vec<_>>(),
        _ => panic!("{}", c.status),
    };
    let lines = shown(&c);
    let session = &c.loaded.as_ref().unwrap().session;
    let board = &session.deadline().unwrap().board;
    let rule = engine::victory::ObjectiveCountRule::TotppMajorObjectives;
    for civ in 1..8 {
        let o = engine::victory::objective_score(board, civ, rule).unwrap();
        let wanted = format!("{}: {}, {}", board.civ_name(civ), o.own, o.verdict.name());
        assert!(lines.contains(&wanted), "{wanted}\n{lines:#?}");
    }
    assert!(lines.len() <= 21, "{} lines fit the box", lines.len());
    let own = |lines: &[String]| {
        let own = lines
            .iter()
            .find(|l| l.contains(" Objectives: ") && !l.starts_with("Total"));
        own.unwrap().clone()
    };
    assert!(own(&lines).starts_with("Egyptian"), "{lines:#?}");
    // F shows the next civ's.
    key(&mut c, "f");
    assert!(own(&shown(&c)).starts_with("Greek"), "{:#?}", shown(&c));
}
