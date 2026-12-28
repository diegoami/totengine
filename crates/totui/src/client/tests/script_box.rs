//! A scenario of our own whose script asks things and listens to keys, played as a person does it in the window.
use super::*;

const SCRIPT: &str = "
    local function box(title, lines, options, ticks)
      local d = civ.ui.createDialog()
      d.title = title
      for i = 1, lines do d:addText('Line ' .. i) end
      for i = 1, options do d:addOption('Choice ' .. i, 10 * i) end
      for i = 1, ticks do d:addCheckbox('Tick ' .. i, i, i == 1) end
      local got = tostring(d:show())
      for i = 1, ticks do got = got .. ' ' .. tostring(d:getCheckboxState(i)) end
      return got
    end
    civ.scen.onScenarioLoaded(function()
      for x = 4, 6, 2 do civ.createUnit(civ.getUnitType(2), civ.getTribe(1), civ.getTile(x, 2, 0)) end
      civ.ui.text('first this')
      civ.ui.text('side ' .. box('Which side?', 1, 2, 0) .. ' ' .. civ.getTurn())
    end)
    civ.scen.onTurn(function(turn)
      if turn == 2 then civ.ui.text('got ' .. box('Which way?', 40, 3, 2)) end
    end)
    civ.scen.onGetFormattedDate(function(turn, default)
      if turn == 2 then return 'Spring after ' .. default end
      return default
    end)
    civ.scen.onKeyPress(function(key)
      if key == 49 then civ.ui.text('one ' .. box('Many', 0, 14, 0)) end
      if key == 75 then
        for unit in civ.iterateUnits() do
          if unit.owner.id == 1 and unit ~= civ.getActiveUnit() then unit:activate() return end
        end
      end
    end)";

fn begun(f: &Fixture) -> Client {
    let folder = f.rules_root().join("Scenario/Own");
    fs::create_dir_all(&folder).unwrap();
    let mut save = engine::tests_support::synthetic_save_bytes();
    save[660] = 0x50;
    save.extend([0; 1453 + 60 + 100]);
    fs::write(folder.join("Own.scn"), save).unwrap();
    fs::write(folder.join("events.lua"), SCRIPT).unwrap();
    let mut c = f.client();
    c.pick_scenario("Scenario/Own/Own.scn").unwrap();
    button(&mut c, "Start experimental game");
    c
}

fn labels(c: &Client) -> Vec<String> {
    c.buttons().into_iter().map(|b| b.label).collect()
}

fn lines(c: &Client) -> Vec<String> {
    let shown = c.frame().draws.into_iter();
    let texts = shown.filter_map(|d| match d {
        Draw::Text { text, .. } if text.starts_with("Line ") => Some(text),
        _ => None,
    });
    texts.collect()
}

/// Closes what is told, until something is asked or the map is free.
fn on(c: &mut Client) {
    for _ in 0..4000 {
        match &c.modal {
            Some(Modal::Script(_)) => return,
            Some(_) => key(c, "Enter"),
            None => {
                let v = c.view().unwrap();
                if v.phase == Phase::Human && v.decision.is_none() {
                    return;
                }
                input(c, Input::Tick);
            }
        }
    }
    panic!("it does not go on: {}", c.status);
}

#[test]
fn a_person_answers_a_script_and_its_keys() {
    let f = Fixture::new();
    let mut c = begun(&f);
    // Asked as the scenario begins, before its opening events, once what was told before is in the list.
    let mut patience = 30;
    while !matches!(c.modal, Some(Modal::Script(_))) {
        key(&mut c, "Enter");
        patience -= 1;
        let v = c.view().unwrap();
        assert!(
            patience > 0,
            "{:?} {:?} {:?} {}",
            v.decision,
            v.phase,
            v.event_texts,
            c.status
        );
    }
    assert!(c
        .notice_log
        .iter()
        .any(|(_, line)| line == "Event: first this"));
    assert!(
        labels(&c).contains(&"● Choice 1".into()),
        "{:?}",
        labels(&c)
    );
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    let texts = c.view().unwrap().event_texts;
    assert!(texts.contains(&"side 20 1".into()), "{texts:?}");
    on(&mut c);
    c.order(Command::EndTurn).unwrap();
    c.advancing = true;
    on(&mut c);
    let all = labels(&c);
    for label in [
        "● Choice 1",
        "○ Choice 3",
        "☑ Tick 1",
        "☐ Tick 2",
        "OK [Enter]",
    ] {
        assert!(all.iter().any(|l| l == label), "{label} of {all:?}");
    }
    let first = lines(&c);
    assert!(first.len() > 8 && first[0] == "Line 1", "{first:?}");
    key(&mut c, "PageDown");
    assert_eq!(lines(&c)[0], format!("Line {}", first.len() + 1));
    (0..9).for_each(|_| key(&mut c, "PageDown"));
    assert_eq!(lines(&c).last().unwrap(), "Line 40");
    // There is no way out but an answer, also after a save in between.
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Script(_))));
    let text = c.checkpoint().unwrap();
    let mut again = f.client();
    let origin = HumanSession::checkpoint_scenario(&text).unwrap();
    again.restore_scenario(&origin, &text).unwrap();
    assert_eq!(again.checkpoint().unwrap(), text);
    key(&mut c, "ArrowDown");
    button(&mut c, "Tick 2");
    button(&mut c, "Tick 1");
    key(&mut c, "Enter");
    let v = c.view().unwrap();
    let (date, texts) = (c.date_label(&v.observation).unwrap(), v.event_texts);
    assert!(date.starts_with("Spring after "), "{date}");
    assert!(texts.contains(&"got 20 false true".into()), "{texts:?}");
    on(&mut c);

    // A key of the scripts': the digit of the upper row moves no unit, and more options than fit are turned over.
    let place = |c: &Client| {
        let v = c.view().unwrap();
        let slot = c.active.unwrap().slot;
        let unit = v
            .observation
            .units
            .iter()
            .find(|u| u.index == slot)
            .unwrap();
        (slot, unit.x, unit.y)
    };
    let before = place(&c);
    key(&mut c, "Digit1");
    assert!(
        labels(&c).contains(&"○ Choice 12".into()) && !labels(&c).contains(&"○ Choice 13".into())
    );
    (0..13).for_each(|_| key(&mut c, "ArrowDown"));
    assert!(
        labels(&c).contains(&"● Choice 14".into()),
        "{:?}",
        labels(&c)
    );
    key(&mut c, "Enter");
    let texts = c.view().unwrap().event_texts;
    assert!(texts.contains(&"one 140".into()), "{texts:?}");
    on(&mut c);
    assert_eq!(place(&c), before);
    // The unit a script takes in hand is the person's too.
    key(&mut c, "k");
    assert_ne!(place(&c).0, before.0);
}

#[test]
fn without_a_script_the_upper_digits_move_units() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start");
    if let Some(Decision::Research { id, available, .. }) = c.view().unwrap().decision {
        let advance = available[0];
        let decision = id;
        c.order(Command::Research { decision, advance }).unwrap();
        c.modal = None;
    }
    c.action(Action::Activate).unwrap();
    let place = |c: &Client| {
        let v = c.view().unwrap();
        let units = v.observation.units.iter();
        let mut own: Vec<_> = units.filter(|u| u.owner == v.observation.civ).collect();
        own.sort_by_key(|u| u.index);
        own.iter().map(|u| (u.x, u.y)).collect::<Vec<_>>()
    };
    let before = place(&c);
    let revision = c.view().unwrap().revision;
    for other in ["Digit5", "q", "Shift+q", "F12"] {
        key(&mut c, other);
    }
    assert_eq!(c.view().unwrap().revision, revision);
    for digit in [1, 2, 3, 4, 6, 7, 8, 9] {
        key(&mut c, &format!("Digit{digit}"));
        if place(&c) != before {
            return;
        }
        while c.modal.is_some() {
            key(&mut c, "Escape");
        }
    }
    panic!(
        "no digit moved a unit: {} {before:?} {:?}",
        c.status,
        c.view().unwrap().decision
    );
}
