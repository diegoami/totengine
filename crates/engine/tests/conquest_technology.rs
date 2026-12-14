use engine::newgame::NewGameConfig;

fn rules() -> tot_kit::Rules {
    let mut text = include_str!("fixtures/campaign-rules.txt").to_string();
    text.push_str("\n@ENDWONDER\n");
    text.push_str(&"nil\n".repeat(28));
    text.push_str("@LEADERS\n");
    text.push_str(&"First, Second, 0, 1, 0, Group, Own, 0, 0, -1\n".repeat(21));
    tot_kit::parse_rules(&text)
}

#[test]
fn a_conqueror_takes_an_advance_the_victim_knows() {
    let rules = rules();
    let mut world = engine::newgame::generate(NewGameConfig::default(), &rules).unwrap();
    world.ai_state.scenario_flags = Some(0);
    world.human_mask = 0;
    let (captor, victim) = (1usize, 2usize);
    world.techs[captor] = [0; 13];
    world.techs[victim] = [0; 13];
    world.techs[victim][0] = 0b11; // advances 0 and 1
    let got = world.conquest_technology(&rules, captor as u8, victim as u8);
    let got = got.expect("an advance is taken");
    assert!(got < 2, "{got}");
    assert!(world.techs[captor][0] & (1 << got) != 0);
    assert_eq!(
        world.techs[captor][0].count_ones(),
        1,
        "only one advance is taken"
    );
    // A scenario switch (`0x607640 & 0x80` with `0x5f5e50 & 0x20`) keeps the captor from taking one.
    let mut other = world.clone();
    other.techs[captor] = [0; 13];
    other.research_settings.flags |= 0x80;
    other.ai_state.scenario_flags = Some(0x20);
    assert_eq!(
        other.conquest_technology(&rules, captor as u8, victim as u8),
        None
    );
    // Barbarians neither take nor lose one.
    assert_eq!(world.conquest_technology(&rules, 0, victim as u8), None);
}
