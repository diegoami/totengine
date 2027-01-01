//! A scenario of our own whose script asks things and listens to keys, played as a person does it in the window.
use super::emissary::{has_text, small};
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
      if key == 74 then civ.ui.text('held ' .. tostring(civ.getActiveUnit() ~= nil)) end
      if key == 76 then civ.getActiveUnit().moveSpent = 100 end
      if key == 49 then civ.ui.text('one ' .. box('Many', 0, 14, 0)) end
      if key == 75 then
        for unit in civ.iterateUnits() do
          if unit.owner.id == 1 and unit ~= civ.getActiveUnit() then unit:activate() return end
        end
      end
    end)";

fn begun(f: &Fixture) -> Client {
    begun_with(f, SCRIPT)
}

fn begun_with(f: &Fixture, script: &str) -> Client {
    let folder = f.rules_root().join("Scenario/Own");
    fs::create_dir_all(&folder).unwrap();
    let mut save = engine::tests_support::synthetic_save_bytes();
    save[660] = 0x50;
    save.extend([0; 1453 + 60 + 100]);
    fs::write(folder.join("Own.scn"), save).unwrap();
    fs::write(folder.join("events.lua"), script).unwrap();
    let mut c = f.client();
    c.pick_scenario("Scenario/Own/Own.scn").unwrap();
    button(&mut c, "Play alone");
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
    // One without movement is in nobody's hand, though the person looks at it.
    let held = |c: &mut Client| {
        key(c, "j");
        let text = c.view().unwrap().event_texts.last().unwrap().clone();
        on(c);
        text
    };
    let unit = c.active.unwrap();
    assert_eq!(held(&mut c), "held true");
    key(&mut c, "l");
    on(&mut c);
    c.action(Action::Unit(unit)).unwrap();
    assert_eq!(c.active, Some(unit));
    assert_eq!(held(&mut c), "held false");
    let session = &mut c.loaded.as_mut().unwrap().session;
    for action in ["pick", "key"] {
        let order = serde_json::json!({"action": action, "unit": unit.slot, "key": "j"});
        let refused = crate::seat::order(session, &order).unwrap_err();
        assert!(refused.contains("no movement left"), "{refused}");
    }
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

/// A picture of `w` by `h` pixels, of one colour each row, as a BMP of 24 bits.
fn bmp(w: u32, h: u32) -> Vec<u8> {
    let row = (3 * w).next_multiple_of(4);
    let mut bytes = b"BM".to_vec();
    for n in [
        54 + row * h,
        0,
        54,
        40,
        w,
        h,
        1 | 24 << 16,
        0,
        row * h,
        0,
        0,
        0,
        0,
    ] {
        bytes.extend(n.to_le_bytes());
    }
    for y in 0..h {
        bytes.extend(vec![(h - 1 - y) as u8; row as usize]);
    }
    bytes
}

fn sprites(c: &Client) -> Vec<(String, f64, f64)> {
    let shown = c.frame().draws.into_iter();
    let pictures = shown.filter_map(|d| match d {
        Draw::Sprite { sprite, w, h, .. } if sprite.starts_with("told-") => Some((sprite, w, h)),
        _ => None,
    });
    pictures.collect()
}

/// Pictures come from the scenario's own folder, each within its bounds; a box comes without those that are not there.
#[test]
fn boxes_of_scripts_have_their_pictures() {
    let f = Fixture::new();
    let folder = f.rules_root().join("Scenario/Own");
    fs::create_dir_all(folder.join("Pictures")).unwrap();
    let at = |name: &str| folder.join("Pictures").join(name);
    fs::write(at("Good.bmp"), bmp(1200, 100)).unwrap();
    fs::write(at("tall.bmp"), bmp(10, 900)).unwrap();
    fs::write(at("unnamed.bmp"), bmp(5, 5)).unwrap();
    fs::write(at("broken.bmp"), b"BM no picture").unwrap();
    fs::write(at("huge.bmp"), bmp(1601, 2)).unwrap();
    fs::write(f.rules_root().join("Scenario/out.bmp"), bmp(5, 5)).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(f.rules_root().join("Scenario/out.bmp"), at("link.bmp")).unwrap();
    let script = "
        local function box(name, options, x, y, w, h)
          local d = civ.ui.createDialog()
          d:addImage(civ.ui.loadImage(name, x, y, w, h))
          d:addText('Line of ' .. name)
          for i = 1, options do d:addOption('Choice ' .. i, i) end
          d:show()
        end
        civ.scen.onScenarioLoaded(function()
          box('pictures\\\\GOOD.bmp', 0)
          box('Pictures/Good.bmp', 0, 10, 20, 30, 40)
          box('Pictures/Good.bmp', 0, 1190, 0, 30, 40)
          for _, name in ipairs {'broken.bmp', 'huge.bmp', 'link.bmp', 'none.bmp'} do box('Pictures/' .. name, 0) end
          box('../out.bmp', 0)
          box('../out.bmp', 0)
          box('Pictures/tall.bmp', 3)
        end)";
    let mut c = begun_with(&f, script);
    let pictures = &c.loaded.as_ref().unwrap().resources.told_pictures;
    let names: Vec<_> = pictures.keys().map(String::as_str).collect();
    assert_eq!(names, ["pictures/good.bmp", "pictures/tall.bmp"]);
    let mut seen = Vec::new();
    for _ in 0..100 {
        if labels(&c).iter().any(|l| l.contains("Choice 1")) {
            break;
        }
        if let Some(modal) = c.modal.clone() {
            let shown = sprites(&c);
            assert_eq!(matches!(modal, Modal::Script(_)), !shown.is_empty());
            seen.extend(shown);
            key(&mut c, if seen.len() == 1 { "Escape" } else { "Enter" });
        } else {
            input(&mut c, Input::Tick);
        }
    }
    let sizes: Vec<_> = seen.iter().map(|s| (s.1, s.2)).collect();
    assert_eq!(
        sizes,
        [(600., 50.), (30., 40.)],
        "as wide as the box at most"
    );
    let name = |i: usize| seen[i].0.clone();
    let part = c.atlas().unwrap().picture(&name(1)).unwrap().into_owned();
    assert_eq!(
        (part.w, part.h, part.rgba[0], part.rgba[4 * 30]),
        (30, 40, 20, 21)
    );
    // The question keeps room for its words and its three choices.
    let tall = &sprites(&c)[0];
    assert!(tall.2 < 400. && tall.2 > 200., "{tall:?}");
    let y = |d: &Draw| match d {
        Draw::Text { text, y, .. } if text.starts_with("Line of") => Some(*y),
        _ => None,
    };
    let below = c.frame().draws.iter().find_map(y).unwrap();
    assert!(below >= 160. + tall.2);
    let told = |name: &str| {
        let line = format!("A picture of the scenario cannot be shown: {name}");
        c.notice_log.iter().filter(|(_, l)| *l == line).count()
    };
    for name in [
        "Pictures/broken.bmp",
        "Pictures/huge.bmp",
        "Pictures/link.bmp",
        "Pictures/none.bmp",
        "../out.bmp",
    ] {
        assert_eq!(told(name), 1, "{name}");
    }
    key(&mut c, "Enter");
    assert!(!matches!(c.modal, Some(Modal::Script(_))));
}

/// Scripts hear of the unit that waits for its order without any order of the person's, and know a click from the game's
/// own choice.
#[test]
fn scripts_hear_of_the_unit_that_waits() {
    let f = Fixture::new();
    let script = "
        civ.scen.onScenarioLoaded(function()
          for x = 4, 8, 2 do civ.createUnit(civ.getUnitType(2), civ.getTribe(1), civ.getTile(x, 2, 0)) end
        end)
        civ.scen.onActivateUnit(function(unit, source)
          if unit.owner.id == 1 then civ.ui.text('Heard ' .. unit.id .. ' ' .. tostring(source)) end
        end)";
    let mut c = begun_with(&f, script);
    on(&mut c);
    let heard = |c: &Client| -> Vec<String> {
        let texts = c.view().unwrap().event_texts.clone();
        texts
            .into_iter()
            .filter(|t| t.starts_with("Heard"))
            .collect()
    };
    let first = c.active.unwrap();
    assert!(c.moving);
    assert_eq!(heard(&c), [format!("Heard {} false", first.slot)]);
    key(&mut c, "ArrowUp");
    input(&mut c, Input::Tick);
    assert_eq!(heard(&c).len(), 1, "said once");
    let units = c.view().unwrap().units;
    let other = *units.iter().rev().find(|u| **u != first).unwrap();
    c.action(Action::Unit(other)).unwrap();
    input(&mut c, Input::Tick);
    assert_eq!(
        heard(&c).last().unwrap(),
        &format!("Heard {} true", other.slot)
    );
    assert_eq!(heard(&c).len(), 2);
}

/// A script changes the ground with the season: other pictures under another mark. Sheets that are missing change nothing.
#[test]
fn scripts_change_the_ground() {
    let f = Fixture::new();
    let folder = f.rules_root().join("Scenario/Own/Terrain");
    fs::create_dir_all(&folder).unwrap();
    let plain = begun_with(&f, "civ.scen.onTurn(function() end)");
    let sheets = &plain.loaded.as_ref().unwrap().resources.sheets;
    for (key, name) in [("terrain1", "wTerrain1.bmp"), ("terrain2", "wTerrain2.bmp")] {
        let mut sheet = sheets[key].clone();
        // Colder, but not where the sheet leaves something out.
        for p in sheet.pixels_mut().filter(|p| p.0[..3] != [255, 0, 255]) {
            p.0[2] = p.0[2].saturating_add(40);
        }
        let sheet = image::DynamicImage::ImageRgba8(sheet).into_rgb8();
        sheet.save(folder.join(name)).unwrap();
    }
    let script = "
        civ.scen.onKeyPress(function(key)
          if key == 49 then civ.ui.loadTerrain(0, 'Terrain/wTerrain1.bmp', 'Terrain\\\\WTERRAIN2.bmp') end
          if key == 50 then civ.ui.loadTerrain(0, 'Terrain/none.bmp', 'Terrain/wTerrain2.bmp') end
        end)";
    let mut c = begun_with(&f, script);
    on(&mut c);
    let ground = |c: &Client| c.atlas().unwrap().sprites["terrain-1-0"].rgba.clone();
    let (summer, mark) = (ground(&c), c.frame().assets);
    key(&mut c, "Digit3");
    assert!(c.frame().assets == mark && ground(&c) == summer);
    key(&mut c, "Digit1");
    let (winter, cold) = (ground(&c), c.frame().assets);
    assert!(winter != summer && cold != mark);
    key(&mut c, "Digit1");
    assert_eq!(c.frame().assets, cold, "once");
    key(&mut c, "Digit2");
    assert!(c.frame().assets == cold && ground(&c) == winter);
    let told = |l: &&(i16, String)| l.1.contains("cannot be shown: Terrain/none.bmp");
    assert_eq!(c.notice_log.iter().filter(told).count(), 1);
}

/// The end of a round, which a script can make long, is announced before it begins, and only in a scenario with scripts.
#[test]
fn a_script_at_work_is_announced() {
    let f = Fixture::new();
    let words = "The scenario's own script is working …";
    let mut c = begun_with(&f, "civ.scen.onTurn(function() end)");
    on(&mut c);
    let mut plain = small(&f, "13");
    for (c, scripts) in [(&mut c, true), (&mut plain, false)] {
        let turn = |c: &Client| c.view().unwrap().observation.turn;
        let (first, mut told) = (turn(c), 0);
        assert!(!has_text(c, words));
        for _ in 0..400 {
            if turn(c) > first {
                break;
            }
            match &c.modal {
                Some(Modal::Research) => research(c),
                Some(_) => key(c, "Enter"),
                None if c.view().unwrap().phase == Phase::Opponents => {
                    let before = has_text(c, words);
                    input(c, Input::Tick);
                    assert!(!before || turn(c) > first, "said, and then it is done");
                    told += usize::from(before);
                }
                None => key(c, "Ctrl+n"),
            }
        }
        assert_eq!((turn(c), told), (first + 1, usize::from(scripts)));
        assert!(!has_text(c, words));
    }
}
