//! The files around a game that a scenario's author means to be used, and has a program copy into place: events and Rules
//! for a side, a level or one of several starts ([`AuthorSet`]); and, for the start box, what ToTEngine does not do yet:
//! Rules and events exchanged during the game, and events files that the original draws by lot. Names and numbers only; a
//! scenario is known by files that stand in its folder.
use super::{child, contained, edition, fingerprint, read, Resources, ScenarioFiles, Source};
use engine::file_sets::{End, Part};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What the author's menu exchanges during the game, in how many parts, and a file by which the folder is known.
struct Parts {
    known_by: &'static str,
    what: &'static str,
    parts: u8,
}

const fn parts(known_by: &'static str, what: &'static str, parts: u8) -> Parts {
    Parts {
        known_by,
        what,
        parts,
    }
}

const RULES: &str = "rules";
const EVENTS: &str = "events";
const BOTH: &str = "rules and events";

const DURING_THE_GAME: [Parts; 11] = [
    parts("Part2/events2_base.txt", EVENTS, 5),
    parts("DICTATOR7.BAT", BOTH, 11),
    parts("AHD1861.bat", RULES, 9),
    parts("Germanicus.bat", RULES, 5),
    parts("BoF1944.bat", RULES, 4),
    parts("Korea.bat", RULES, 7),
    parts("FORTRESS.BAT", RULES, 9),
    parts("Burma.bat", RULES, 2),
    parts("Napoleon_ONE.bat", RULES, 4),
    parts("Nam65.bat", RULES, 4),
    parts("k.bat", BOTH, 14),
];

/// A start whose set is the last of all, so that nothing is left to change.
const LAST_PART: &str = "kbrink.scn";

/// What the author's program puts in the place of `Events.txt` and `Rules.txt` before the game: for the start file
/// `start`, the civ (0 for everybody) and the level (none, if empty). No Rules, if that is empty.
struct Copied {
    start: &'static str,
    civ: u8,
    level: &'static str,
    events: &'static str,
    rules: &'static str,
}

const fn copied(
    start: &'static str,
    civ: u8,
    level: &'static str,
    events: &'static str,
    rules: &'static str,
) -> Copied {
    Copied {
        start,
        civ,
        level,
        events,
        rules,
    }
}

const BEFORE_THE_GAME: [Copied; 45] = [
    // "Including the starting turn": the Rules in place are an older version of the summer's.
    copied("Korea.scn", 0, "", "Events.txt", "sRules.txt"),
    // It is delivered with the ordinary game's Rules in place.
    copied("Dictator7.scn", 0, "", "Events/Events1.txt", "rules1.txt"),
    copied(
        "Hannibal.scn",
        0,
        "Base",
        "Part1/events1_base.txt",
        "Part1/Rules_Base.txt",
    ),
    copied(
        "Hannibal.scn",
        0,
        "Advanced",
        "Part1/events1_advanced.txt",
        "Part1/Rules_Advanced.txt",
    ),
    copied(
        "TotalWar_BR.scn",
        0,
        "",
        "Events/Events_BR.txt",
        "Events/Rules_BR.txt",
    ),
    copied(
        "TotalWar_US.scn",
        0,
        "",
        "Events/Events_US.txt",
        "Events/Rules_US.txt",
    ),
    // The same files in the wiki's other archives.
    copied("TotalWar_BR.scn", 0, "", "Events_BR.txt", "Rules_BR.txt"),
    copied("TotalWar_US.scn", 0, "", "Events_US.txt", "Rules_US.txt"),
    copied("BOIJ45_T2.scn", 0, "", "Events2/Events_2.txt", ""),
    copied("BOIJ45_T3.scn", 0, "", "Events2/Events_3.txt", ""),
    copied("COMPLETE.SCN", 0, "", "SOUND/EventsComplete.txt", ""),
    copied(LAST_PART, 0, "", "e14.txt", "r14.txt"),
    copied(
        "EW.scn",
        1,
        "",
        "Events/Events_Italian.txt",
        "Rules_Italian.txt",
    ),
    copied(
        "EW.scn",
        2,
        "",
        "Events/Events_Japanese.txt",
        "Rules_Japanese.txt",
    ),
    copied(
        "EW.scn",
        3,
        "",
        "Events/Events_German.txt",
        "Rules_German.txt",
    ),
    copied(
        "EW.scn",
        5,
        "",
        "Events/Events_Chinese.txt",
        "Rules_Chinese.txt",
    ),
    copied(
        "EW.scn",
        6,
        "",
        "Events/Events_Allied.txt",
        "Rules_Allied.txt",
    ),
    copied(
        "EW.scn",
        7,
        "",
        "Events/Events_Soviet.txt",
        "Rules_Soviet.txt",
    ),
    copied("BF5.SCN", 1, "", "Events/Events_Khaarov.txt", ""),
    copied("BF5.SCN", 2, "", "Events/Events_Vorak.txt", ""),
    copied("BF5.SCN", 3, "", "Events/Events_Kaneg.txt", ""),
    copied("BF5.SCN", 4, "", "Events/Events_Skeer.txt", ""),
    copied("BF5.SCN", 5, "", "Events/Events_Stavark.txt", ""),
    copied("BF5.SCN", 6, "", "Events/Events_Zatarn.txt", ""),
    copied(
        "ANCIENT STEEL.SCN",
        1,
        "King",
        "SOUND/EventsMauritanians1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        1,
        "Imperator",
        "SOUND/EventsMauritanians2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        1,
        "Despot",
        "SOUND/EventsMauritanians3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        2,
        "King",
        "SOUND/EventsIberians1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        2,
        "Imperator",
        "SOUND/EventsIberians2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        2,
        "Despot",
        "SOUND/EventsIberians3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        3,
        "King",
        "SOUND/EventsNumidians1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        3,
        "Imperator",
        "SOUND/EventsNumidians2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        3,
        "Despot",
        "SOUND/EventsNumidians3.txt",
        "",
    ),
    copied("ANCIENT STEEL.SCN", 4, "King", "SOUND/EventsCelts1.txt", ""),
    copied(
        "ANCIENT STEEL.SCN",
        4,
        "Imperator",
        "SOUND/EventsCelts2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        4,
        "Despot",
        "SOUND/EventsCelts3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        5,
        "King",
        "SOUND/EventsGreeks1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        5,
        "Imperator",
        "SOUND/EventsGreeks2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        5,
        "Despot",
        "SOUND/EventsGreeks3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        6,
        "King",
        "SOUND/EventsCarthaginians1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        6,
        "Imperator",
        "SOUND/EventsCarthaginians2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        6,
        "Despot",
        "SOUND/EventsCarthaginians3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        7,
        "King",
        "SOUND/EventsRomans1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        7,
        "Imperator",
        "SOUND/EventsRomans2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        7,
        "Despot",
        "SOUND/EventsRomans3.txt",
        "",
    ),
];

/// A file and its mark.
type Marked = (&'static str, u64);

/// One part: what it is, its events and its Rules if it brings any, the number of the event that ends it and leads to the
/// next one, and the words of a script that lead to it.
struct PartFiles {
    name: &'static str,
    events: Option<Marked>,
    rules: Option<Marked>,
    ends: Option<usize>,
    /// More events that end it, where its author has one for each way it went.
    or: &'static [usize],
    told: &'static str,
    /// The turns on which its author has the player put it in place, where no event says so.
    turns: &'static [i16],
}

/// Rules that the author's text has the player put in place on these turns.
const fn on_turns(
    name: &'static str,
    path: &'static str,
    mark: u64,
    turns: &'static [i16],
) -> PartFiles {
    PartFiles {
        turns,
        ..rules(name, path, mark)
    }
}

const fn events(
    name: &'static str,
    path: &'static str,
    mark: u64,
    ends: Option<usize>,
) -> PartFiles {
    let events = Some((path, mark));
    PartFiles {
        name,
        events,
        rules: None,
        ends,
        or: &[],
        told: "",
        turns: &[],
    }
}

const fn rules(name: &'static str, path: &'static str, mark: u64) -> PartFiles {
    let rules = Some((path, mark));
    PartFiles {
        name,
        events: None,
        rules,
        ends: None,
        or: &[],
        told: "",
        turns: &[],
    }
}

const fn both(name: &'static str, events: Marked, rules: Marked, ends: Option<usize>) -> PartFiles {
    let (events, rules) = (Some(events), Some(rules));
    PartFiles {
        name,
        events,
        rules,
        ends,
        or: &[],
        told: "",
        turns: &[],
    }
}

/// Rules that a script tells the player to put in place, by these words.
const fn told(name: &'static str, path: &'static str, mark: u64, words: &'static str) -> PartFiles {
    PartFiles {
        told: words,
        ..rules(name, path, mark)
    }
}

/// [`both`], ended by the first of these events or by any of the others.
const fn ends_so(
    name: &'static str,
    events: Marked,
    rules: Marked,
    first: usize,
    or: &'static [usize],
) -> PartFiles {
    PartFiles {
        or,
        ..both(name, events, rules, Some(first))
    }
}

/// An event with the author's message, the part it leads to, and, if not empty, the events of which one must have happened.
type EndOf = (usize, usize, &'static [usize]);

/// The parts of a scenario at one level; the game begins with the first, which tells the levels apart. The marks keep
/// another version of the scenario from being changed at the wrong place: it is played as far as its first part goes, and
/// the start box says so. Where only the Rules are exchanged, `events` is the one file of events, and `ends` holds in every
/// part. The numbers are those of the file as the original reads it.
struct Exchanged {
    start: &'static str,
    events: Option<Marked>,
    files: &'static [PartFiles],
    ends: &'static [EndOf],
}

/// Its five files of events, of which a new game has one by lot ([`Lot`]), go by the same two.
const BURMA: &[PartFiles] = &[
    rules("Dry season", "RulesDry.txt", 0xf4bc_8a59_bd58_a916),
    rules("Monsoon", "RulesWet.txt", 0x9617_6ad0_9f37_55e2),
];

const EXCHANGED: [Exchanged; 18] = [
    Exchanged {
        // Four months to a part. The first five end by what the player has done, a lost one ends the game; then by the turn.
        start: "kjitsu.SCN",
        events: None,
        files: &[
            both(
                "Yamato Damashii",
                ("e1.txt", 0x7163_e8d3_7d94_9f8e),
                ("r1.txt", 0x6ca4_1050_8cef_8d34),
                Some(179),
            ),
            ends_so(
                "Winter Campaign",
                ("e2.txt", 0x3daa_9d95_ac43_1089),
                ("r2.txt", 0xeccd_f04e_b6eb_8b52),
                205,
                &[206, 207],
            ),
            ends_so(
                "Yellow River",
                ("e3.txt", 0x16ff_961d_1a93_466c),
                ("r3.txt", 0x8f85_1192_3fd9_1e40),
                148,
                &[149, 150],
            ),
            ends_so(
                "Holding the Line",
                ("e4.txt", 0x47f8_0700_8a37_5492),
                ("r4.txt", 0x7be2_12cc_0d92_cbd8),
                132,
                &[133, 134],
            ),
            ends_so(
                "Holding the Line II",
                ("e5.txt", 0x2354_8537_2443_bc45),
                ("r5.txt", 0x463e_fc38_000a_7a37),
                146,
                &[147, 148],
            ),
            both(
                "Quagmire",
                ("e6.txt", 0x097d_f6e6_4e76_97c6),
                ("r6.txt", 0xc999_46b3_a4f0_599a),
                Some(172),
            ),
            both(
                "Nomonhan Incident",
                ("e7.txt", 0x6b4d_de7a_5dc9_ed49),
                ("r7.txt", 0x6f60_0b44_7756_a112),
                Some(188),
            ),
            both(
                "Asama Maru",
                ("e8.txt", 0xf99c_0f6b_4b84_5098),
                ("r8.txt", 0x4dc8_5031_b0c0_2541),
                Some(169),
            ),
            both(
                "Europe in Flames",
                ("e9.txt", 0xd09a_4de5_38d8_8ade),
                ("r9.txt", 0xcdde_9753_388e_618e),
                Some(160),
            ),
            both(
                "100 Regiments Campaign",
                ("e10.txt", 0x49de_65b3_98b0_ff20),
                ("r10.txt", 0x5de5_87eb_b40b_624b),
                Some(187),
            ),
            both(
                "Thailand into the Fold",
                ("e11.txt", 0x08e3_d1ef_0d26_4469),
                ("r11.txt", 0xe2a0_34c6_2c13_0efd),
                Some(163),
            ),
            both(
                "Calm before the Storm",
                ("e12.txt", 0xe05f_3ed4_fa9b_3500),
                ("r12.txt", 0xfcad_f3bb_8806_f5fd),
                Some(181),
            ),
            both(
                "Negotiations Breakdown",
                ("e13.txt", 0xa0b9_be60_0c86_7bdf),
                ("r13.txt", 0xcf51_32ab_dd3d_f83c),
                Some(219),
            ),
            both(
                "The Outbreak of War",
                ("e14.txt", 0x61f3_f327_b788_0710),
                ("r14.txt", 0xf8dd_bef2_0fcd_64e9),
                None,
            ),
        ],
        ends: &[],
    },
    Exchanged {
        // Its Readme.txt: "In each June turn of each game year ... For each December turn". It begins in June 1950, a turn is a
        // month, and it is played to June 1953.
        start: "Korea.scn",
        events: Some(("Events.txt", 0x4b04_609c_bcc9_9512)),
        files: &[
            on_turns("Summer", "sRules.txt", 0x7263_3598_94e4_5290, &[13, 25, 37]),
            on_turns("Winter", "wRules.txt", 0x1422_90b6_2373_4926, &[7, 19, 31]),
        ],
        ends: &[],
    },
    Exchanged {
        // Base: Placentia, Hadria, Croton and Lilybaeum fall.
        start: "Hannibal.scn",
        events: None,
        files: &[
            events(
                "",
                "Part1/events1_base.txt",
                0x82e0_c0b2_f77f_1b2d,
                Some(70),
            ),
            events(
                "",
                "Part2/events2_base.txt",
                0x7ca6_59a1_fc43_ae4c,
                Some(73),
            ),
            events(
                "",
                "Part3/events3_base.txt",
                0xd7d2_6fb6_2f3e_d9ad,
                Some(64),
            ),
            events(
                "",
                "Part4/events4_base.txt",
                0x394c_bf92_8e82_122c,
                Some(53),
            ),
            events("", "Part5/events5_base.txt", 0x6220_685d_6d02_1fac, None),
        ],
        ends: &[],
    },
    Exchanged {
        // Advanced: Placentia, Hadria, Croton and Lilybaeum fall.
        start: "Hannibal.scn",
        events: None,
        files: &[
            events(
                "",
                "Part1/events1_advanced.txt",
                0x3aba_e1ed_e64d_750a,
                Some(71),
            ),
            events(
                "",
                "Part2/events2_advanced.txt",
                0xc4ba_0494_720a_e68a,
                Some(74),
            ),
            events(
                "",
                "Part3/events3_advanced.txt",
                0x8131_e964_4ac8_deb3,
                Some(65),
            ),
            events(
                "",
                "Part4/events4_advanced.txt",
                0x57e1_2668_6ce1_7dc4,
                Some(51),
            ),
            events(
                "",
                "Part5/events5_advanced.txt",
                0x8a85_4cdd_33f8_c75a,
                None,
            ),
        ],
        ends: &[],
    },
    Exchanged {
        start: "Dictator7.scn",
        events: None,
        files: &[
            both(
                "Summer 1941",
                ("Events/Events1.txt", 0xece8_e25e_e56d_df97),
                ("rules1.txt", 0x4ee7_6763_1f57_66b7),
                Some(93),
            ),
            both(
                "Winter 1941",
                ("Events/Events2.txt", 0x55d1_c112_2c1d_1174),
                ("rules2.txt", 0xdbc2_e140_87a3_86f8),
                Some(89),
            ),
            both(
                "Summer 1942",
                ("Events/Events3.txt", 0x8888_2515_8963_6872),
                ("rules3.txt", 0xa944_1931_4027_77d8),
                Some(124),
            ),
            both(
                "Winter 1942",
                ("Events/Events4.txt", 0x485a_c8db_424f_903e),
                ("rules4.txt", 0x88b6_dc0f_d927_5c9a),
                Some(115),
            ),
            both(
                "Summer 1943",
                ("Events/Events5.txt", 0xd3e1_d507_b822_294d),
                ("rules5.txt", 0xdee3_a78d_7b33_4130),
                Some(115),
            ),
            both(
                "Winter 1943",
                ("Events/Events6.txt", 0x73ef_c5c5_2851_554f),
                ("rules6.txt", 0x5ec3_d2b6_1479_16a2),
                Some(111),
            ),
            both(
                "Summer 1944",
                ("Events/Events7.txt", 0x714a_8053_8aaf_1f97),
                ("rules7.txt", 0x25d6_f6d7_e085_2e04),
                Some(117),
            ),
            both(
                "Winter 1944",
                ("Events/Events8.txt", 0x3948_f4e2_7c53_4fb5),
                ("rules8.txt", 0x7015_6aec_3ef5_f35d),
                Some(117),
            ),
            both(
                "Summer 1945",
                ("Events/Events9.txt", 0x3c57_efb1_f793_08ee),
                ("rules9.txt", 0x2d7d_63da_415a_917a),
                Some(103),
            ),
            both(
                "Winter 1945",
                ("Events/Events10.txt", 0xe5fa_3e68_8004_6079),
                ("rules10.txt", 0x369d_e405_804f_7abf),
                Some(103),
            ),
            both(
                "Summer 1946",
                ("Events/Events11.txt", 0xc3a2_597c_262e_c94d),
                ("rules11.txt", 0xb1d4_d50d_9ae4_ce55),
                None,
            ),
        ],
        ends: &[],
    },
    Exchanged {
        start: "AHD1861.scn",
        events: Some(("Events.txt", 0x7d74_f444_8d5c_c00a)),
        files: &[
            rules("Summer", "Summer/rules.txt", 0x7f21_bdc6_5fd6_7b32),
            rules("Winter", "Winter/rules.txt", 0xa0c5_3c57_9ab1_655b),
        ],
        ends: &[
            (184, 1, &[]),
            (185, 0, &[]),
            (186, 1, &[]),
            (187, 0, &[]),
            (188, 1, &[]),
            (189, 0, &[]),
            (190, 1, &[]),
            (191, 0, &[]),
        ],
    },
    Exchanged {
        start: "BoF1944.scn",
        events: Some(("Events.txt", 0xb68c_6a92_4032_1b26)),
        files: &[
            rules("June 1944", "rules1.txt", 0x1fb9_13fd_886b_082c),
            rules("September 1944", "rules2.txt", 0xfd0d_7a10_a0e1_02af),
            rules("November 1944", "rules3.txt", 0x6924_22cd_14ff_6137),
            rules("March 1945", "rules4.txt", 0x29a1_68b2_9b8d_8d64),
        ],
        ends: &[(1, 1, &[]), (2, 2, &[]), (3, 3, &[])],
    },
    Exchanged {
        start: "Burma Campaign.SCN",
        events: Some(("Events.txt", 0x1399_f84c_978f_3d54)),
        files: BURMA,
        ends: &[(720, 1, &[]), (722, 0, &[])],
    },
    Exchanged {
        start: "Burma Campaign.SCN",
        events: Some(("Events2.txt", 0xcb44_54d6_0a8d_2f61)),
        files: BURMA,
        ends: &[(713, 1, &[]), (715, 0, &[])],
    },
    Exchanged {
        start: "Burma Campaign.SCN",
        events: Some(("Events3.txt", 0x2e07_c360_8d20_d3c6)),
        files: BURMA,
        ends: &[(713, 1, &[]), (715, 0, &[])],
    },
    Exchanged {
        start: "Burma Campaign.SCN",
        events: Some(("Events4.txt", 0x653b_bef3_3f72_31c7)),
        files: BURMA,
        ends: &[(705, 1, &[]), (707, 0, &[])],
    },
    Exchanged {
        start: "Burma Campaign.SCN",
        events: Some(("Events5.txt", 0x2b08_3cd9_01c5_bfaa)),
        files: BURMA,
        ends: &[(693, 1, &[]), (695, 0, &[])],
    },
    Exchanged {
        // "Now load part 2": the war, the years between, and the war of 1973 in two parts.
        start: "1967.scn",
        events: None,
        files: &[
            both(
                "",
                ("events1.txt", 0xeaf0_b901_9f95_52bb),
                ("rules1.txt", 0x9dd9_9c49_4000_50b7),
                Some(15),
            ),
            both(
                "",
                ("events2.txt", 0x3b06_2ec1_045d_8df8),
                ("rules2.txt", 0x1a1c_da59_51f0_f161),
                Some(67),
            ),
            both(
                "",
                ("events3.txt", 0x14a1_6985_508d_f52c),
                ("rules3.txt", 0x1243_54c8_d55b_b7de),
                Some(86),
            ),
            both(
                "",
                ("events4.txt", 0x3a54_266e_b55d_1c2c),
                ("rules3.txt", 0x1243_54c8_d55b_b7de),
                None,
            ),
        ],
        ends: &[],
    },
    Exchanged {
        // The message for November 1943 comes on turn 19, not 49; the file is followed.
        start: "FORTRESSv1-3BETA.scn",
        events: Some(("Events.txt", 0x086f_dd96_bfdc_ffe5)),
        files: &[
            rules("Winter", "RULESWINTER.txt", 0x30c2_8145_672b_dfe5),
            rules("Summer", "RULESSUMMER.txt", 0xa2e4_29fd_e45d_9892),
        ],
        ends: &[
            (155, 1, &[]),
            (163, 0, &[]),
            (167, 1, &[]),
            (175, 0, &[]),
            (179, 1, &[]),
            (187, 0, &[]),
            (191, 1, &[]),
        ],
    },
    Exchanged {
        start: "Germanicus.scn",
        events: Some(("Events.txt", 0xe602_3be2_d509_b4d8)),
        files: &[
            rules("Summer", "rules1.txt", 0x4ceb_8877_eca3_6bee),
            rules("Winter", "rules2.txt", 0x76dc_079a_f12f_f198),
            rules("Summer", "rules3.txt", 0xcdca_acad_1c42_a341),
        ],
        ends: &[(103, 1, &[]), (104, 2, &[]), (105, 1, &[]), (106, 2, &[])],
    },
    Exchanged {
        start: "KOREAN WAR ToTPP v1.scn",
        events: Some(("Events.txt", 0x1ea9_9ec9_ced8_5521)),
        files: &[
            rules("Summer", "srules.txt", 0xc3d9_a5e0_3ad3_01a4),
            rules("Winter", "wrules.txt", 0xe411_d01a_84e2_c55a),
        ],
        ends: &[
            (9, 1, &[]),
            (10, 0, &[]),
            (11, 1, &[]),
            (12, 0, &[]),
            (13, 1, &[]),
            (14, 0, &[]),
        ],
    },
    Exchanged {
        // Its events are scripts, which know the month and how tired the French are: from the hundredth unit they lose on,
        // the second Rules of each season.
        start: "Napoleon.scn",
        events: None,
        files: &[
            told(
                "Summer",
                "Rules/rules_summer_1.txt",
                0x93d1_2b65_c0cc_2db6,
                "SUMMER FILE CHANGES (use bat file ONE)",
            ),
            told(
                "Winter",
                "Rules/rules_winter_1.txt",
                0x3f65_3ba2_9213_ab43,
                "WINTER FILE CHANGES (use bat file ONE)",
            ),
            told(
                "Summer",
                "Rules/rules_summer_2.txt",
                0xb8f4_8021_37b2_21b1,
                "SUMMER FILE CHANGES (use bat file TWO)",
            ),
            told(
                "Winter",
                "Rules/rules_winter_2.txt",
                0xa041_a7ae_5009_ed08,
                "WINTER FILE CHANGES (use bat file TWO)",
            ),
        ],
        ends: &[],
    },
    Exchanged {
        // The Easter Offensive hangs on whether anybody has gone into Cambodia.
        start: "Nam65.scn",
        events: Some(("Events.txt", 0xaf76_c5eb_64ac_e990)),
        files: &[
            rules("March 1965", "Rules1.txt", 0x4eae_590d_6098_eae1),
            rules("Full operations", "Rules2.txt", 0x858c_1811_2dd6_d107),
            rules("Easter Offensive", "Rules3.txt", 0xf3e9_658f_cf45_8a15),
            rules("Easter Offensive", "Rules4.txt", 0xe717_1ace_83a2_e515),
        ],
        ends: &[
            (257, 1, &[]),
            (285, 1, &[]),
            (365, 1, &[]),
            (396, 1, &[]),
            (959, 3, &[285, 365]),
            (959, 2, &[]),
        ],
    },
];

/// When pictures are in place: with a part, or since the event with the author's message was the last to lead on.
enum When {
    Part(usize),
    /// The part, if this event has led on before.
    PartAfter(usize, usize),
    Event(usize),
}

/// Pictures by their key among the resources.
type Pictures = &'static [(&'static str, &'static str)];

const fn after(start: &'static str, when: When, files: Pictures) -> (&'static str, When, Pictures) {
    (start, when, files)
}

const fn kyokujitsu(part: usize, files: Pictures) -> (&'static str, When, Pictures) {
    after("kjitsu.SCN", When::Part(part), files)
}

/// The pictures that the author's menu puts in place with each choice. They are for the screen alone and no part of a saved
/// game's identity. The first that fits holds.
const PICTURES: [(&str, When, Pictures); 56] = [
    // It is the last of the parts from its start on.
    after(
        LAST_PART,
        When::Part(0),
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("terrain3", "wTerrain3.bmp"),
            ("terrain5", "wTerrain5.bmp"),
            ("terrain7", "wTerrain7.bmp"),
            ("cities", "wCities.bmp"),
            ("units", "u14.bmp"),
        ],
    ),
    kyokujitsu(
        0,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u1.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        1,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u2.bmp"),
            ("terrain3", "wTerrain3.bmp"),
            ("terrain5", "wTerrain5.bmp"),
            ("terrain7", "wTerrain7.bmp"),
            ("cities", "wCities.bmp"),
        ],
    ),
    kyokujitsu(
        2,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u3.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        3,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u4.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        4,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u5.bmp"),
            ("terrain3", "wTerrain3.bmp"),
            ("terrain5", "wTerrain5.bmp"),
            ("terrain7", "wTerrain7.bmp"),
            ("cities", "wCities.bmp"),
        ],
    ),
    kyokujitsu(
        5,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u6.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        6,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u7.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        7,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u8.bmp"),
            ("terrain3", "wTerrain3.bmp"),
            ("terrain5", "wTerrain5.bmp"),
            ("terrain7", "wTerrain7.bmp"),
            ("cities", "wCities.bmp"),
        ],
    ),
    kyokujitsu(
        8,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u9.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        9,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u10.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        10,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u11.bmp"),
            ("terrain3", "wTerrain3.bmp"),
            ("terrain5", "wTerrain5.bmp"),
            ("terrain7", "wTerrain7.bmp"),
            ("cities", "wCities.bmp"),
        ],
    ),
    kyokujitsu(
        11,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u12.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        12,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u13.bmp"),
            ("terrain3", "sTerrain3.bmp"),
            ("terrain5", "sTerrain5.bmp"),
            ("terrain7", "sTerrain7.bmp"),
            ("cities", "sCities.bmp"),
        ],
    ),
    kyokujitsu(
        13,
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("units", "u14.bmp"),
            ("terrain3", "wTerrain3.bmp"),
            ("terrain5", "wTerrain5.bmp"),
            ("terrain7", "wTerrain7.bmp"),
            ("cities", "wCities.bmp"),
        ],
    ),
    after(
        "Korea.scn",
        When::Part(0),
        &[("terrain1", "sTerrain1.bmp"), ("terrain2", "sTerrain2.bmp")],
    ),
    after(
        "Korea.scn",
        When::Part(1),
        &[("terrain1", "wTerrain1.bmp"), ("terrain2", "wTerrain2.bmp")],
    ),
    after(
        "Dictator7.scn",
        When::Part(0),
        &[
            ("terrain1", "STerrain1.bmp"),
            ("terrain2", "STerrain2.bmp"),
            ("cities", "SCities.bmp"),
            ("units", "Units1.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(1),
        &[
            ("terrain1", "WTerrain1.bmp"),
            ("terrain2", "WTerrain2.bmp"),
            ("cities", "WCities.bmp"),
            ("units", "Units2.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(2),
        &[
            ("terrain1", "STerrain1.bmp"),
            ("terrain2", "STerrain2.bmp"),
            ("cities", "SCities.bmp"),
            ("units", "Units3.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(3),
        &[
            ("terrain1", "WTerrain1.bmp"),
            ("terrain2", "WTerrain2.bmp"),
            ("cities", "WCities.bmp"),
            ("units", "Units4.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(4),
        &[
            ("terrain1", "STerrain1.bmp"),
            ("terrain2", "STerrain2.bmp"),
            ("cities", "SCities.bmp"),
            ("units", "Units5.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(5),
        &[
            ("terrain1", "WTerrain1.bmp"),
            ("terrain2", "WTerrain2.bmp"),
            ("cities", "WCities.bmp"),
            ("units", "Units6.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(6),
        &[
            ("terrain1", "STerrain1.bmp"),
            ("terrain2", "STerrain2.bmp"),
            ("cities", "SCities.bmp"),
            ("units", "Units7.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(7),
        &[
            ("terrain1", "WTerrain1.bmp"),
            ("terrain2", "WTerrain2.bmp"),
            ("cities", "WCities.bmp"),
            ("units", "Units8.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(8),
        &[
            ("terrain1", "STerrain1.bmp"),
            ("terrain2", "STerrain2.bmp"),
            ("cities", "SCities.bmp"),
            ("units", "Units9.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(9),
        &[
            ("terrain1", "WTerrain1.bmp"),
            ("terrain2", "WTerrain2.bmp"),
            ("cities", "WCities.bmp"),
            ("units", "Units10.bmp"),
        ],
    ),
    after(
        "Dictator7.scn",
        When::Part(10),
        &[
            ("terrain1", "STerrain1.bmp"),
            ("terrain2", "STerrain2.bmp"),
            ("cities", "SCities.bmp"),
            ("units", "Units11.bmp"),
        ],
    ),
    after(
        "AHD1861.scn",
        When::Part(0),
        &[
            ("terrain1", "Summer/Terrain1.bmp"),
            ("terrain2", "Summer/Terrain2.bmp"),
            ("units", "Summer/Units.bmp"),
        ],
    ),
    after(
        "AHD1861.scn",
        When::Part(1),
        &[
            ("terrain1", "Winter/Terrain1.bmp"),
            ("terrain2", "Winter/Terrain2.bmp"),
            ("units", "Winter/Units.bmp"),
        ],
    ),
    after(
        "BoF1944.scn",
        When::Part(0),
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("terrain2", "sTerrain2.bmp"),
            ("units", "Units1.bmp"),
        ],
    ),
    after(
        "BoF1944.scn",
        When::Part(1),
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("terrain2", "sTerrain2.bmp"),
            ("units", "Units2.bmp"),
        ],
    ),
    after(
        "BoF1944.scn",
        When::Part(2),
        &[
            ("terrain1", "wTerrain1.bmp"),
            ("terrain2", "wTerrain2.bmp"),
            ("units", "Units3.bmp"),
        ],
    ),
    after(
        "BoF1944.scn",
        When::Part(3),
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("terrain2", "sTerrain2.bmp"),
            ("units", "Units4.bmp"),
        ],
    ),
    after(
        "Burma Campaign.SCN",
        When::Part(0),
        &[
            ("terrain1", "Terrain1Dry.bmp"),
            ("terrain2", "Terrain2Dry.bmp"),
            ("cities", "CitiesDry.bmp"),
        ],
    ),
    after(
        "Burma Campaign.SCN",
        When::Part(1),
        &[
            ("terrain1", "Terrain1Wet.bmp"),
            ("terrain2", "Terrain2Wet.bmp"),
            ("cities", "CitiesWet.bmp"),
        ],
    ),
    after(
        "FORTRESSv1-3BETA.scn",
        When::Event(155),
        &[
            ("terrain1", "TERRAIN1SUMMER.bmp"),
            ("terrain2", "TERRAIN2SUMMER.bmp"),
            ("units", "UNITS42SUMMER.bmp"),
        ],
    ),
    after(
        "FORTRESSv1-3BETA.scn",
        When::Event(163),
        &[
            ("terrain1", "TERRAIN1WINTER.bmp"),
            ("terrain2", "TERRAIN2WINTER.bmp"),
            ("units", "UNITS42WINTER.bmp"),
        ],
    ),
    after(
        "FORTRESSv1-3BETA.scn",
        When::Event(167),
        &[
            ("terrain1", "TERRAIN1SUMMER.bmp"),
            ("terrain2", "TERRAIN2SUMMER.bmp"),
            ("units", "UNITS43SUMMER.bmp"),
        ],
    ),
    after(
        "FORTRESSv1-3BETA.scn",
        When::Event(175),
        &[
            ("terrain1", "TERRAIN1WINTER.bmp"),
            ("terrain2", "TERRAIN2WINTER.bmp"),
            ("units", "UNITS43WINTER.bmp"),
        ],
    ),
    after(
        "FORTRESSv1-3BETA.scn",
        When::Event(179),
        &[
            ("terrain1", "TERRAIN1SUMMER.bmp"),
            ("terrain2", "TERRAIN2SUMMER.bmp"),
            ("units", "UNITS44SUMMER.bmp"),
        ],
    ),
    after(
        "FORTRESSv1-3BETA.scn",
        When::Event(187),
        &[
            ("terrain1", "TERRAIN1WINTER.bmp"),
            ("terrain2", "TERRAIN2WINTER.bmp"),
            ("units", "UNITS44WINTER.bmp"),
        ],
    ),
    after(
        "FORTRESSv1-3BETA.scn",
        When::Event(191),
        &[
            ("terrain1", "TERRAIN1SUMMER.bmp"),
            ("terrain2", "TERRAIN2SUMMER.bmp"),
            ("units", "UNITS45SUMMER.bmp"),
        ],
    ),
    after(
        "Germanicus.scn",
        When::Event(103),
        &[
            ("terrain1", "wTerrain1.bmp"),
            ("terrain2", "wTerrain2.bmp"),
            ("units", "units2.bmp"),
        ],
    ),
    after(
        "Germanicus.scn",
        When::Event(104),
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("terrain2", "sTerrain2.bmp"),
            ("units", "units3.bmp"),
        ],
    ),
    after(
        "Germanicus.scn",
        When::Event(105),
        &[
            ("terrain1", "wTerrain1.bmp"),
            ("terrain2", "wTerrain2.bmp"),
            ("units", "units4.bmp"),
        ],
    ),
    after(
        "Germanicus.scn",
        When::Event(106),
        &[
            ("terrain1", "sTerrain1.bmp"),
            ("terrain2", "sTerrain2.bmp"),
            ("units", "units5.bmp"),
        ],
    ),
    after(
        "KOREAN WAR ToTPP v1.scn",
        When::Part(0),
        &[("terrain1", "sTerrain1.bmp"), ("terrain2", "sTerrain2.bmp")],
    ),
    after(
        "KOREAN WAR ToTPP v1.scn",
        When::Part(1),
        &[("terrain1", "wTerrain1.bmp"), ("terrain2", "wTerrain2.bmp")],
    ),
    after("Nam65.scn", When::Part(2), &[("units", "Units1.bmp")]),
    after(
        "Nam65.scn",
        When::PartAfter(3, 365),
        &[("units", "Units3.bmp")],
    ),
    after("Nam65.scn", When::Part(3), &[("units", "Units2.bmp")]),
    after("Nam65.scn", When::Event(396), &[("units", "Units3.bmp")]),
    after("Nam65.scn", When::Event(257), &[("units", "Units2.bmp")]),
    after("Nam65.scn", When::Event(285), &[("units", "Units2.bmp")]),
    after("Nam65.scn", When::Event(365), &[("units", "Units2.bmp")]),
];

/// The pictures of a game that has come so far, if its author exchanges them. At the start they stand in the folder, but for
/// Kyokujitsu, whose author has the player put the first ones there as well.
pub(crate) fn pictures_on(start: &str, way: &engine::file_sets::Way) -> Option<Pictures> {
    let last = way.events.last();
    let start = start_name(start);
    let fits = |when: &When| match when {
        When::Part(part) => *part == way.part,
        When::PartAfter(part, event) => *part == way.part && way.events.contains(event),
        When::Event(event) => Some(event) == last,
    };
    let mut all = PICTURES.iter();
    all.find(|(of, when, _)| of.eq_ignore_ascii_case(&start) && fits(when))
        .map(|p| p.2)
}

impl Resources {
    /// The scenario's pictures `files`, from its folder.
    pub(crate) fn exchanged_pictures(
        &self,
        home: &Path,
        files: Pictures,
    ) -> Result<Vec<(&'static str, image::RgbaImage)>, String> {
        let scenario = self.sources.get("scenario").ok_or("no scenario")?;
        let root = home.canonicalize().map_err(|e| e.to_string())?;
        let file = root.join(&scenario.relative);
        let dir = contained(&root, file.parent().ok_or("no folder")?.to_path_buf())?;
        let load = |&(key, path): &(&'static str, &str)| {
            let file = at(&dir, path).ok_or_else(|| format!("{path} is missing"))?;
            let data = read(&contained(&root, file)?)?;
            super::decode(&data).map(|sheet| (key, sheet))
        };
        files.iter().map(load).collect()
    }
}

/// What a player has to know of the way through the parts, by the start file. Hannibal's author: "You have to go this certain
/// path, or you can't win." Kyokujitsu's texts say that Shanghai must fall, but not by when.
const WAY_THROUGH: [(&str, &str); 2] = [
    (
        "Hannibal.scn",
        "Take the cities in the order its events name; the parts follow it",
    ),
    (
        "kjitsu.SCN",
        "Each of the first five parts has an aim, and one that is missed ends the game. The first: Shanghai has to be taken before turn 5",
    ),
];

/// All parts of a scenario at one level, read.
pub(super) struct AllParts {
    /// The mark of the events the game begins with, if it has a file of them, and one of all files.
    first: Option<u64>,
    mark: u64,
    parts: Arc<[Part]>,
}

/// The parts of the start file `start`, where every file is there and is the one we know. `standard` are today's Rules, from
/// which those of an older edition's scenario take what they lack.
pub(super) fn all_parts(
    dir: &Path,
    start: &str,
    standard: Option<&tot_kit::Rules>,
) -> Vec<AllParts> {
    let rules_of = |text: &str| {
        let own = tot_kit::parse_rules(text);
        standard.map_or(own.clone(), |s| tot_kit::old_save::modern_rules(&own, s))
    };
    let read_all = |all: &Exchanged| {
        let mut marks = Vec::new();
        let mut known = |(path, mark): Marked| {
            let data = read(&at(dir, path)?).ok()?;
            marks.extend(mark.to_le_bytes());
            (fingerprint(&data) == mark).then(|| tot_kit::latin1(&data))
        };
        if let Some(events) = all.events {
            known(events)?;
        }
        let everywhere = all.ends.iter().map(|&(after, to, if_any)| End {
            after,
            to,
            if_any: if_any.to_vec(),
        });
        let mut parts = Vec::new();
        for (k, part) in all.files.iter().enumerate() {
            let events = part
                .events
                .map(&mut known)
                .map(|text| text.and_then(|text| tot_kit::parse_events_as_original(&text).ok()));
            let rules = part.rules.map(&mut known);
            parts.push(Part {
                events: match events {
                    Some(read) => Some(read?),
                    None => None,
                },
                rules: match rules {
                    Some(text) => Some(Arc::new(rules_of(&text?))),
                    None => None,
                },
                ends: (part.ends.iter().chain(part.or))
                    .map(|&event| End::new(event, k + 1))
                    .chain(everywhere.clone())
                    .collect(),
                told: part.told.into(),
                turns: part.turns.to_vec(),
                name: part.name.into(),
            });
        }
        let first = all.events.or(all.files[0].events).map(|e| e.1);
        let mark = fingerprint(&marks);
        let parts = parts.into();
        Some(AllParts { first, mark, parts })
    };
    let own = (EXCHANGED.iter()).filter(|e| e.start.eq_ignore_ascii_case(start));
    own.filter_map(read_all).collect()
}

/// A file of the author's, read.
pub(super) struct Read<T> {
    pub source: Source,
    pub it: T,
}

/// An events file in the readings that games of ours have had.
#[derive(Clone, Default, PartialEq)]
pub struct Events {
    /// As the oldest saved games hold it.
    pub first: Option<tot_kit::EventFile>,
    /// With two events apart that a misspelt `@ENDIF` runs together, if that is otherwise.
    pub apart: Option<tot_kit::EventFile>,
    /// As the original reads it and every new game, if that is otherwise than both.
    pub original: Option<tot_kit::EventFile>,
    pub unreadable: bool,
}

impl Events {
    pub fn of_a_new_game(&self) -> Option<&tot_kit::EventFile> {
        let read = self.original.as_ref().or(self.apart.as_ref());
        read.or(self.first.as_ref())
    }
}

/// The events of a file, and those of an older edition's scenario, which were always read with events apart.
pub(super) fn events_of(data: &[u8], old: bool) -> Events {
    let text = tot_kit::latin1(data);
    let apart = tot_kit::parse_events_apart(&text).ok();
    let (first, apart) = if old {
        (apart, None)
    } else {
        let first = tot_kit::parse_events(&text).ok();
        let apart = apart.filter(|a| first.as_ref().is_some_and(|e| e != a));
        (first, apart)
    };
    let without = apart.as_ref().or(first.as_ref());
    let original = tot_kit::parse_events_as_original(&text).ok();
    let original = original.filter(|o| without.is_some_and(|e| e != o));
    Events {
        unreadable: first.is_none(),
        first,
        apart,
        original,
    }
}

/// The files the author made for a game as one civ (or everybody, `None`), at one level.
pub struct AuthorSet {
    pub civ: Option<u8>,
    pub level: &'static str,
    /// The events file's name.
    pub name: String,
    /// It is one of several for everybody, of which a new game has one by lot, and for no civ of its own.
    pub by_lot: bool,
    pub(super) events: Read<Events>,
    pub(super) rules: Option<Read<tot_kit::Rules>>,
}

impl AuthorSet {
    pub fn events(&self) -> Option<&tot_kit::EventFile> {
        self.events.it.of_a_new_game()
    }

    pub fn rules(&self) -> Option<&tot_kit::Rules> {
        self.rules.as_ref().map(|r| &r.it)
    }
}

/// What a set has taken the place of.
pub(super) struct Before {
    events: Events,
    events_source: Option<Source>,
    rules: tot_kit::Rules,
    rules_source: Option<Source>,
}

/// The file at a path of names below `dir`, in any case.
fn at(dir: &Path, path: &str) -> Option<PathBuf> {
    let mut at = Some(dir.to_path_buf());
    for name in path.split('/') {
        at = at.and_then(|dir| child(&dir, name).ok().flatten());
    }
    at.filter(|p| p.is_file())
}

/// The author's sets for the start file `start` whose files are all there, and the levels they are for. A set that stands
/// in its place already is none; the last answer says that one does.
pub(super) fn before_the_game(
    root: &Path,
    dir: &Path,
    start: &str,
) -> Result<(Vec<AuthorSet>, Vec<&'static str>, bool), String> {
    let within = |p: &Path| {
        let p = p.strip_prefix(root).unwrap_or(p);
        p.to_string_lossy().replace('\\', "/")
    };
    let load = |p: PathBuf| -> Result<(Vec<u8>, Source), String> {
        let data = read(&contained(root, p.clone())?)?;
        let source = Source {
            relative: within(&p),
            bytes: data.len(),
            fingerprint: fingerprint(&data),
            content: Some(edition::of_text(&data)),
        };
        Ok((data, source))
    };
    let there = |name: &str| at(dir, name).and_then(|p| read(&p).ok());
    let (mut in_place, mut stands) = (None, false);
    let (mut sets, mut levels) = (Vec::new(), Vec::new());
    for row in &BEFORE_THE_GAME {
        if !row.start.eq_ignore_ascii_case(start) {
            continue;
        }
        let Some(events) = at(dir, row.events) else {
            continue;
        };
        let rules = at(dir, row.rules).filter(|_| !row.rules.is_empty());
        if rules.is_none() && !row.rules.is_empty() {
            continue;
        }
        if !row.level.is_empty() && !levels.contains(&row.level) {
            levels.push(row.level);
        }
        let name = within(&events);
        let name = name.rsplit('/').next().unwrap_or(&name).to_string();
        let events = load(events)?;
        let rules = rules.map(load).transpose()?;
        let (events_there, rules_there) =
            in_place.get_or_insert_with(|| (there("Events.txt"), there("Rules.txt")));
        if events_there.as_ref() == Some(&events.0)
            && (rules.as_ref()).is_none_or(|r| rules_there.as_ref() == Some(&r.0))
        {
            stands = true;
            continue;
        }
        sets.push(AuthorSet {
            civ: (row.civ != 0).then_some(row.civ),
            level: row.level,
            name,
            by_lot: false,
            events: Read {
                it: events_of(&events.0, false),
                source: events.1,
            },
            rules: rules.map(|(data, source)| Read {
                it: tot_kit::parse_rules(&tot_kit::latin1(&data)),
                source,
            }),
        });
    }
    Ok((sets, levels, stands))
}

impl ScenarioFiles {
    /// The parts of the game that begins with the events taken, and whom the scenario is about.
    pub(crate) fn parts_in_force(&self) -> Option<(Arc<[Part]>, u8)> {
        let all = self.all_parts.get(self.parts?)?;
        Some((all.parts.clone(), self.about))
    }

    /// The author's set for a game as `civ` at the level chosen, if there is one.
    pub fn set_of(&self, civ: u8) -> Option<&AuthorSet> {
        let level = self.levels.get(self.level).copied().unwrap_or("");
        let mut sets = self.sets.iter().filter(|s| !s.by_lot);
        sets.find(|s| s.civ.is_none_or(|c| c == civ) && (s.level.is_empty() || s.level == level))
    }

    /// What the start box says of the way through the parts ([`WAY_THROUGH`]).
    pub fn path_said(&self) -> Option<&'static str> {
        self.parts_in_force()?;
        let start = self.path.rsplit('/').next()?;
        let mut all = WAY_THROUGH.iter();
        all.find(|w| w.0.eq_ignore_ascii_case(start)).map(|w| w.1)
    }

    /// How many files the events of a new game are drawn from by lot; 0 where there is nothing to draw.
    pub(crate) fn lot(&self) -> usize {
        let others = self.sets.iter().filter(|s| s.by_lot).count();
        others + usize::from(others > 0)
    }

    /// What the start box says of the lot.
    pub fn lot_said(&self) -> Option<String> {
        let files = Some(self.lot()).filter(|&n| n > 0)?;
        Some(format!(
            "The events of a new game are drawn by lot from {files} files, as in the original"
        ))
    }

    /// What the start box says of them.
    pub fn sets_said(&self) -> Option<&'static str> {
        let for_civs = self.sets.iter().any(|s| s.civ.is_some());
        match (for_civs, self.levels.is_empty()) {
            (true, true) => Some("Its author made an Events file for each civilization and a program to copy one. ToTEngine takes the one of the civilization chosen above, whether you play or watch"),
            (true, false) => Some("Its author made an Events file for each civilization and level and a program to copy one. ToTEngine takes the one of the civilization and the level chosen above, whether you play or watch"),
            _ => None,
        }
    }
}

impl Resources {
    /// Takes the events and Rules that the author made for a game as `civ`, or what stands in the folder if there are none;
    /// they join the resource identity.
    pub fn use_events_of(&mut self, files: &mut ScenarioFiles, civ: u8) {
        let index = files
            .set_of(civ)
            .and_then(|set| files.sets.iter().position(|s| std::ptr::eq(s, set)));
        self.use_set(files, index);
    }

    /// Draws the events of a new game, where the original does (`0x567d2b`: `rand() % n` over `EVENTS*.TXT`), and names the
    /// file. The same seed draws the same. What was drawn joins the resource identity, by which a saved game knows it.
    /// `by_hand` is a file that the person has chosen instead.
    pub fn draw_events(
        &mut self,
        files: &mut ScenarioFiles,
        seed: u64,
        by_hand: Option<usize>,
    ) -> Option<String> {
        let lot = Some(files.lot()).filter(|&n| n > 0)?;
        let drawn = by_hand.unwrap_or((mixed(seed) % lot as u64) as usize) % lot;
        // What stands in the folder comes first, the others after it by their names; `sets` holds nothing else then.
        self.use_set(files, drawn.checked_sub(1));
        let source = self.sources.get("events")?;
        Some(source.relative.rsplit('/').next()?.to_string())
    }

    fn put(&mut self, key: &str, source: Option<Source>) {
        match source {
            Some(source) => self.sources.insert(key.into(), source),
            None => self.sources.remove(key),
        };
    }

    /// Takes one of `files.sets`, or what was there before any.
    pub(crate) fn use_set(&mut self, files: &mut ScenarioFiles, index: Option<usize>) {
        let set = index.and_then(|i| files.sets.get(i));
        if set.is_none() && files.before.is_none() {
            return;
        }
        let before = files.before.get_or_insert_with(|| Before {
            events: files.events.clone(),
            events_source: self.sources.get("events").cloned(),
            rules: self.rules.clone(),
            rules_source: self.sources.get("rules").cloned(),
        });
        files.events = set.map_or(&before.events, |s| &s.events.it).clone();
        let source = set.map_or(before.events_source.clone(), |s| {
            Some(s.events.source.clone())
        });
        let own = set.and_then(|s| s.rules.as_ref());
        self.rules = own.map_or(&before.rules, |r| &r.it).clone();
        let rules_source = own.map_or(before.rules_source.clone(), |r| Some(r.source.clone()));
        self.put("events", source);
        self.put("rules", rules_source);
        self.look_for_parts(files);
    }

    /// The parts that begin with the events taken now join the resource identity.
    pub(super) fn look_for_parts(&mut self, files: &mut ScenarioFiles) {
        let events = self.sources.get("events").map(|s| s.fingerprint);
        let begins = |p: &AllParts| {
            // The Rules in place are those of the first part.
            let rules = p.parts[0].rules.as_ref();
            p.first == events && rules.is_none_or(|r| r.sections == self.rules.sections)
        };
        let found = files.all_parts.iter().position(begins);
        files.parts = found;
        self.parts = found.map(|i| {
            let all = &files.all_parts[i];
            (all.parts.len(), all.mark)
        });
    }

    /// For a saved game that began before the files were exchanged: it goes on with the first.
    pub(crate) fn leave_parts(&mut self, files: &mut ScenarioFiles) {
        files.all_parts.clear();
        self.look_for_parts(files);
    }

    /// Which set the saved game `text` was begun with, if one of them and not what stands in the folder.
    pub(crate) fn set_bound_to(
        &mut self,
        files: &mut ScenarioFiles,
        identity: impl Fn(&Self) -> String,
        text: &str,
    ) -> Option<usize> {
        let found = (0..files.sets.len()).find(|&i| {
            self.use_set(files, Some(i));
            engine::human::HumanSession::checkpoint_is_bound_to(text, &identity(self))
        });
        self.use_set(files, None);
        found
    }
}

/// A seed's bits, mixed (SplitMix64), so that neighbouring seeds draw apart and the game's own dice stay as they are.
fn mixed(seed: u64) -> u64 {
    let z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The files a new game of the scenario at `path` may begin from: its own first, then the `*.ALT` beside it by their names.
/// The original takes one of them, each as likely (`0x463cdf..0x463e5a`).
pub(crate) fn starts(home: &Path, path: &str) -> Vec<String> {
    let mut all = vec![path.to_string()];
    let (Some((folder, file)), Ok(root)) = (path.rsplit_once('/'), home.canonicalize()) else {
        return all;
    };
    let ends = |name: &str, with: &str| name.to_ascii_lowercase().ends_with(with);
    let Ok(dir) = contained(&root, root.join(folder)) else {
        return all;
    };
    if ends(file, ".scn") {
        let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
        let mut others: Vec<String> = entries
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| ends(name, ".alt"))
            .collect();
        others.sort_by_key(|name| name.to_ascii_lowercase());
        all.extend(others.iter().map(|name| format!("{folder}/{name}")));
    }
    all
}

/// The start of a new game by its seed, or the one of [`starts`] that the person has chosen. A copy of the scenario's own
/// file is that file.
pub(crate) fn draw_start(home: &Path, path: &str, seed: u64, by_hand: Option<usize>) -> String {
    let mut all = starts(home, path);
    let count = all.len();
    // Mixed twice, so that it goes its own way beside the lot of the events.
    let drawn = by_hand.unwrap_or((mixed(mixed(seed)) % count as u64) as usize) % count;
    let data = |path: &str| read(&home.join(path)).ok();
    let same = data(&all[drawn]).is_none_or(|d| data(path) == Some(d));
    all.swap_remove(if same { 0 } else { drawn })
}

/// The scenario's own name for a start file of it: `Germanicus3.alt` is `Germanicus.scn` to the tables here.
pub(crate) fn start_name(file: &str) -> String {
    let lower = file.to_ascii_lowercase();
    match lower.strip_suffix(".alt") {
        Some(stem) => format!(
            "{}.scn",
            stem.trim_end_matches(|c: char| c.is_ascii_digit())
        ),
        None => file.into(),
    }
}

/// The files `EVENTS*.TXT` in `dir`, by their names, `Events.txt` first.
fn events_files(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let name = |p: &PathBuf| {
        let name = p.file_name().map(|n| n.to_string_lossy());
        name.unwrap_or_default().to_ascii_lowercase()
    };
    let mut files: Vec<_> = entries
        .map(|e| e.path())
        .filter(|p| name(p).starts_with("events") && name(p).ends_with(".txt"))
        .collect();
    files.sort_by_key(|p| (name(p) != "events.txt", name(p)));
    files
}

/// The files that a new game's events may be instead of `Events.txt`, by lot.
pub(super) fn by_lot(root: &Path, dir: &Path) -> Result<Vec<AuthorSet>, String> {
    let files = events_files(dir);
    if files.len() < 2 || at(dir, "Events.txt").is_none() {
        return Ok(Vec::new());
    }
    let read_one = |p: PathBuf| {
        let data = read(&contained(root, p.clone())?)?;
        let relative = p.strip_prefix(root).unwrap_or(&p).to_string_lossy();
        Ok(AuthorSet {
            civ: None,
            level: "",
            name: p.file_name().unwrap_or_default().to_string_lossy().into(),
            by_lot: true,
            events: Read {
                it: events_of(&data, false),
                source: Source {
                    relative: relative.replace('\\', "/"),
                    bytes: data.len(),
                    fingerprint: fingerprint(&data),
                    content: Some(edition::of_text(&data)),
                },
            },
            rules: None,
        })
    };
    files.into_iter().skip(1).map(read_one).collect()
}

/// The lines for the start file `start` in `dir`, whose Rules and events come from `lender` if there is one.
/// `one_only` is whether it is an older edition's and has no file for each civ, `parts_follow` whether the game goes on to the next part by itself.
pub(super) fn not_done_yet(
    dir: &Path,
    lender: Option<&PathBuf>,
    start: &str,
    one_only: bool,
    parts_follow: bool,
) -> Vec<String> {
    let dir = lender.map_or(dir, PathBuf::as_path);
    let mut lines: Vec<String> = DURING_THE_GAME
        .iter()
        .filter(|_| !parts_follow && !start.eq_ignore_ascii_case(LAST_PART))
        .find(|p| at(dir, p.known_by).is_some())
        .map(|p| {
            format!(
                "The author changes its {} during the game, in {} parts. Only the first is played yet",
                p.what, p.parts
            )
        })
        .into_iter()
        .collect();
    let files = events_files(dir).len();
    // The older editions know no lot, so their scenarios mean something else by several files.
    if one_only && !parts_follow && files > 1 && at(dir, "Events.txt").is_some() {
        lines.push(format!(
            "Its folder has {files} events files, of which only Events.txt is played. Read its author's text on the others"
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[&str]) -> Self {
            let id = std::process::id();
            let dir = std::env::temp_dir().join(format!("totengine-sets-{id}-{name}"));
            let _ = std::fs::remove_dir_all(&dir);
            for file in files {
                let path = dir.join(file);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, file).unwrap();
            }
            Folder(dir)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_start_box_says_which_files_are_not_used_yet() {
        let said = |f: &Folder, start: &str| not_done_yet(&f.0, None, start, false, false);
        let plain = Folder::new("plain", &["Events.txt", "a.scn"]);
        assert!(said(&plain, "a.scn").is_empty());

        let parts = Folder::new("parts", &["EVENTS.TXT", "part2/Events2_Base.TXT"]);
        let first = "The author changes its events during the game, in 5 parts. Only the first is played yet";
        assert_eq!(said(&parts, "a.scn"), [first]);
        // A start in a folder below, to which this one lends.
        let below = parts.0.join("part2");
        let lent = not_done_yet(&below, Some(&parts.0), "a.scn", false, false);
        assert_eq!(lent, [first]);
        // The start of the last part has nothing more to come.
        let last = Folder::new("last", &["Events.txt", "k.bat"]);
        assert_eq!(said(&last, "kjitsu.SCN").len(), 1);
        assert!(said(&last, "kbrink.scn").is_empty());

        let lot = Folder::new("lot", &["events.txt", "Events2.txt", "EVENTS3.TXT"]);
        assert!(said(&lot, "a.scn").is_empty());
        let line = "Its folder has 3 events files, of which only Events.txt is played. Read its author's text on the others";
        assert_eq!(not_done_yet(&lot.0, None, "a.scn", true, false), [line]);
        assert!(not_done_yet(&lot.0, None, "a.scn", true, true).is_empty());
        // The lot itself: what stands there first, the others by their names in any case.
        let root = lot.0.canonicalize().unwrap();
        let names = |dir: &Path| -> Vec<String> {
            let sets = by_lot(dir, dir).unwrap();
            assert!(sets.iter().all(|s| s.by_lot && s.civ.is_none()));
            sets.into_iter().map(|s| s.name).collect()
        };
        assert_eq!(names(&root), ["Events2.txt", "EVENTS3.TXT"]);
        assert_eq!(start_name("Germanicus12.ALT"), "germanicus.scn");
        assert_eq!(start_name("BoF1944.scn"), "BoF1944.scn");
        assert!(names(&plain.0.canonicalize().unwrap()).is_empty());
    }

    #[test]
    fn a_set_is_taken_where_its_files_are_and_not_in_place() {
        let sets = |f: &Folder, start: &str| {
            let root = f.0.canonicalize().unwrap();
            let (sets, levels, _) = before_the_game(&root, &root, start).unwrap();
            let sets: Vec<_> = (sets.iter())
                .map(|s| (s.civ, s.level, s.name.clone(), s.rules.is_some()))
                .collect();
            (sets, levels)
        };
        let british = ["Events.txt", "Rules.txt", "events/events_br.txt"];
        let f = Folder::new("half", &british);
        // Its Rules are missing.
        assert!(sets(&f, "TotalWar_BR.scn").0.is_empty());
        std::fs::write(f.0.join("events/Rules_BR.txt"), "").unwrap();
        let (own, levels) = sets(&f, "totalwar_br.SCN");
        assert_eq!(own, [(None, "", "events_br.txt".to_string(), true)]);
        assert!(levels.is_empty() && sets(&f, "TotalWar.scn").0.is_empty());
        // Only the events are in place, then both.
        std::fs::write(f.0.join("Events.txt"), "events/events_br.txt").unwrap();
        assert_eq!(sets(&f, "TotalWar_BR.scn").0.len(), 1);
        std::fs::write(f.0.join("Rules.txt"), "").unwrap();
        assert!(sets(&f, "TotalWar_BR.scn").0.is_empty());

        let steel = ["Sound/EventsRomans1.txt", "Sound/EventsRomans3.txt"];
        let (own, levels) = sets(&Folder::new("steel", &steel), "Ancient Steel.scn");
        assert_eq!(levels, ["King", "Despot"]);
        assert_eq!(
            own[1],
            (Some(7), "Despot", "EventsRomans3.txt".into(), false)
        );
    }

    #[test]
    fn installed_hannibal_has_all_its_parts() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
            return;
        };
        for (path, parts) in [
            ("Scenario/Hannibal/Hannibal.scn", 5),
            ("Scenario/Hannibal/Part1/Hannibal.scn", 5),
            ("FallRome/ROMFALL.scn", 0),
        ] {
            if !home.join(path).is_file() {
                continue;
            }
            let (mut resources, mut files) = Resources::load_scenario(&home, path).unwrap();
            let count = |f: &ScenarioFiles| f.parts_in_force().map_or(0, |(p, _)| p.len());
            assert!(files.not_done_yet.is_empty(), "{path}");
            for level in 0..files.levels.len().max(1) {
                files.level = level;
                resources.use_events_of(&mut files, 6);
                assert_eq!(count(&files), parts, "{path} {level}");
                let line = resources.scenario_identity().contains("\nparts 5 ");
                assert_eq!(line, parts > 0, "{path} {level}");
                // Each part but the last ends with the fall of a city.
                let all = files.parts_in_force().map(|p| p.0);
                for part in all.iter().flat_map(|p| p.iter()) {
                    let events = part.events.as_ref().unwrap();
                    for end in &part.ends {
                        assert_eq!(events.events[end.after].trigger.keyword, "CITYTAKEN");
                    }
                }
            }
            resources.leave_parts(&mut files);
            assert_eq!(count(&files), 0);
            assert!(!resources.scenario_identity().contains("\nparts "));
        }
    }

    /// Every number of the table is that of an event with the author's message, by the scenarios that are installed. The
    /// turns are those of `Events.txt`; a part that brings events ends once.
    #[test]
    fn installed_sets_end_with_their_authors_messages() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
            return;
        };
        let league = |path: &str| match path.split_once('/') {
            Some(("Six_Days_and_Six_Hours", _)) => format!("Scenario/Older/{path}"),
            _ => format!("Scenario/League/{path}"),
        };
        for (path, parts, turns) in [
            ("Dictator_VII_v2/Dictator7.scn", 11, vec![7]),
            (
                "A_House_Divided_1861_1865/AHD1861.scn",
                2,
                vec![8, 13, 20, 25, 32, 37, 44, 49],
            ),
            ("Battle_of_France_1944/BoF1944.scn", 4, vec![14, 25, 41]),
            ("Burma_Campaign/Burma Campaign.SCN", 2, vec![]),
            ("Six_Days_and_Six_Hours/1967.scn", 4, vec![4, 39, 47]),
            (
                "Fortress_Europe/FORTRESSv1-3BETA.scn",
                2,
                vec![9, 25, 33, 19, 57, 73, 81],
            ),
            (
                "Germanicus_on_the_Rhine/Germanicus.scn",
                3,
                vec![5, 13, 29, 37],
            ),
            (
                "The_Korean_War_Redux/KOREAN WAR ToTPP v1.scn",
                2,
                vec![7, 10, 19, 22, 31, 34],
            ),
            ("Vietnam_1965_1975/Nam65.scn", 4, vec![85, 85]),
        ] {
            let path = league(path);
            if !home.join(&path).is_file() {
                continue;
            }
            let (mut resources, mut files) = Resources::load_scenario(&home, &path).unwrap();
            resources.use_events_of(&mut files, 1);
            let changes = |l: &String| l.contains("during the game");
            assert!(!files.not_done_yet.iter().any(changes), "{path}");
            let (all, _) = files.parts_in_force().unwrap_or_else(|| panic!("{path}"));
            assert_eq!(all.len(), parts, "{path}");
            let in_force = files.events_of_a_new_game().unwrap();
            let mut seen = Vec::new();
            for part in all.iter() {
                assert!(part.rules.is_some(), "{path}");
                let events = part.events.as_ref().unwrap_or(in_force);
                for end in &part.ends {
                    let event = &events.events[end.after];
                    let words = format!("{:?}", event.actions).to_lowercase();
                    let asks = [
                        ".bat",
                        "bat. file",
                        "batch file",
                        "please install",
                        "load part",
                    ];
                    assert!(
                        asks.iter().any(|w| words.contains(w)),
                        "{path} {}",
                        end.after
                    );
                    seen.extend(event.trigger.param("turn").and_then(|t| t.number()));
                }
                let of_first = part.ends == all[0].ends;
                assert!(of_first || part.events.is_some(), "{path}");
            }
            seen.truncate(turns.len());
            assert_eq!(seen, turns, "{path}");
        }
    }

    /// Every file is drawn by some seed, the same by the same, and a game begun with it is known by its resource line. In
    /// Burma each has the two seasons.
    #[test]
    fn installed_lots_draw_every_file() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
            return;
        };
        for (path, count, parts) in [
            ("Burma_Campaign/Burma Campaign.SCN", 5, 2),
            ("Operation_Market_Garden/Market-Garden.scn", 9, 0),
            ("Battle_of_France_1944/BoF1944.scn", 0, 4),
        ] {
            let path = format!("Scenario/League/{path}");
            if !home.join(&path).is_file() {
                continue;
            }
            let (mut resources, mut files) = Resources::load_scenario(&home, &path).unwrap();
            assert_eq!(files.lot(), count, "{path}");
            assert!((1..8).all(|civ| files.set_of(civ).is_none()), "{path}");
            assert_eq!(files.lot_said().is_some(), count > 0, "{path}");
            let sav = tot_kit::parse_sav(&files.bytes).unwrap();
            let mut identities = std::collections::BTreeMap::new();
            let mut seasons = Vec::new();
            for seed in 0..100 {
                let name = resources.draw_events(&mut files, seed, None);
                assert_eq!(name.is_some(), count > 0, "{path}");
                let all = files.parts_in_force().map(|p| p.0);
                assert_eq!(
                    all.as_ref().map_or(0, |p| p.len()),
                    parts,
                    "{path} {name:?}"
                );
                let Some(name) = name else { continue };
                let identity = resources.scenario_identity();
                assert_eq!(
                    identities.entry(name).or_insert(identity.clone()),
                    &identity
                );
                let events = files.events_of_a_new_game().unwrap();
                let blocked = engine::native_ai::seat_blocker(
                    &sav,
                    &resources.rules,
                    events.into(),
                    1,
                    false,
                );
                assert_eq!(blocked, None, "{path}");
                for end in all.iter().flat_map(|p| p[0].ends.clone()) {
                    let event = &events.events[end.after];
                    seasons.push(format!("{} {:?}", end.to, event));
                }
            }
            assert_eq!(identities.len(), count, "{path}");
            let marks: std::collections::BTreeSet<_> = identities.values().collect();
            assert_eq!(marks.len(), count, "{path}");
            seasons.sort();
            seasons.dedup();
            assert_eq!(seasons.len(), if count > 0 { parts } else { 0 }, "{path}");
        }
    }

    /// Napoleon has no file of events: its scripts say by these words which Rules the player shall put in place, and each
    /// of the four is said by one of their texts.
    #[test]
    fn installed_napoleon_changes_by_the_words_of_its_scripts() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
            return;
        };
        for path in [
            "Scenario/Napoleon/Napoleon.scn",
            "Scenario/League/Napoleon/Napoleon.scn",
        ] {
            if !home.join(path).is_file() {
                continue;
            }
            let (mut resources, mut files) = Resources::load_scenario(&home, path).unwrap();
            assert!(files.not_done_yet.is_empty() && files.events.first.is_none());
            let (all, _) = files.parts_in_force().unwrap();
            let names: Vec<_> = all.iter().map(|p| p.name.as_str()).collect();
            assert_eq!(names, ["Summer", "Winter", "Summer", "Winter"]);
            let lua = files.scripts.as_ref().unwrap();
            let lua: String = (lua.iter()).map(|(_, b)| tot_kit::latin1(b)).collect();
            for part in all.iter() {
                assert!(part.rules.is_some() && lua.matches(&part.told).count() == 1);
            }
            assert!(resources.scenario_identity().contains("\nparts 4 "));
            resources.leave_parts(&mut files);
            assert!(files.parts_in_force().is_none());
        }
    }
}
