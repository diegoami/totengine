//! Whom the authors mean to be played, as their ReadMes and introductions say it: a scenario's file often names another
//! civilization, that of its author's last test, and a side that lives by events alone is no game for a person. The best
//! comes first. Where a text calls all sides playable, or says nothing, there is no entry; where the rules say it
//! (`PlayableTribes` of ToTPP) they are asked instead.

const EMPIRES: &[&str] = &[
    "Achaeans",
    "Assyrians",
    "Mitanni",
    "Arzawa",
    "Egyptians",
    "Hittites",
];
const AMERICANS: &[&str] = &["Americans"];
const JAPAN: &[&str] = &["IJA", "IJN"];

const MEANT: &[(&str, &[&str])] = &[
    ("Hannibal.scn", &["Carthaginians"]),
    ("Const.scn", &["Romans"]),
    // League
    ("AHD1861.scn", &["Union"]),
    (
        "American Civil War.scn",
        &["United States", "Confederate States"],
    ),
    ("BoF1944.scn", &["Allies"]),
    ("BOIJ45.scn", AMERICANS),
    ("BOIJ45_T2.scn", AMERICANS),
    ("BOIJ45_T3.scn", AMERICANS),
    (
        "DA.SCN",
        &[
            "Skeer Empire",
            "Daargan Empire",
            "Stavark Empire",
            "Khaarov Empire",
        ],
    ),
    ("Burma Campaign.SCN", &["British"]),
    ("Caesar.scn", &["Romans"]),
    ("COMPLETE.SCN", EMPIRES),
    ("HEARTLAND.SCN", EMPIRES),
    ("1915dec.scn", &["Entente Allies"]),
    (
        "Escape-From-Sol.SCN",
        &[
            "Neo-Soviets",
            "United-Africans",
            "Euro-Consortium",
            "Arab-Alliance",
            "Pan-Americans",
            "3rd World Alliance",
        ],
    ),
    ("FORTRESSv1-3BETA.scn", &["Allies"]),
    ("Germanicus.scn", &["Rhine Legions"]),
    ("congo[C].scn", &["Congolese", "Angolans", "Zimbabweans"]),
    ("congo[R].SCN", &["Rwandans", "Ugandans"]),
    ("kjitsu.SCN", JAPAN),
    ("kbrink.scn", JAPAN),
    ("Lost Legions.SCN", &["Gauls"]),
    (
        "Mongols.scn",
        &["Mongols", "Khwarizmians", "Sung Chinese", "Indians"],
    ),
    ("necrociv.SCN", &["Muetarians", "Immerites", "Rombians"]),
    ("Market-Garden.scn", &["Allies"]),
    ("SeaLion v2.0.SCN", &["Germans"]),
    ("RedOct.SCN", &["Bolsheviks"]),
    ("Dracula.SCN", &["English", "Undead"]),
    (
        "EW.scn",
        &[
            "German Reich",
            "Italian Empire",
            "Japanese Empire",
            "Western Allies",
            "Soviet Union",
            "Chinese Republic",
        ],
    ),
    ("Korea.scn", &["United Nations"]),
    ("riverwar.scn", &["British and Egyptians"]),
    ("SPANISH CIVIL WAR v2 ToTPP.scn", &["Republican Spanish"]),
    (
        "Time.SCN",
        &[
            "West Alliance",
            "Russian Bloc",
            "Asians",
            "Islamic League",
            "Neutrals",
        ],
    ),
    (
        "yugoslav.scn",
        &["Serbs", "Bosnians", "Kosovars", "N.A.T.O."],
    ),
    ("TotalWar.scn", AMERICANS),
    ("TotalWar_US.scn", AMERICANS),
    ("TotalWar_BR.scn", &["British"]),
    ("Nam65.scn", &["South Vietnam"]),
    (
        "XARTHAGE.SCN",
        &[
            "Numixians",
            "Xeltix",
            "Maxedonians",
            "Zomans",
            "Xerxians",
            "Xarthaginians",
        ],
    ),
    // Of the Multiplayer Gold Edition
    ("Alexandr.scn", &["Macedonian Greeks", "Persians"]),
    (
        "apocalyp.scn",
        &["New Beetles", "Kamikazes", "Serene Lights"],
    ),
    (
        "ATLANTIS.SCN",
        &["Atlanteans", "Egyptians", "Sumerians", "Greeks"],
    ),
    ("civilwar.SCN", &["Federals", "Confederates"]),
    (
        "crusades.scn",
        &[
            "Italians and Normans",
            "French and Burgundians",
            "Germans",
            "English Normans",
        ],
    ),
    (
        "DISCOVER.SCN",
        &["English", "French", "Spanish", "Dutch", "Portuguese"],
    ),
    ("independ.scn", &["British", "Americans"]),
    ("jihad.SCN", &["Arabs", "Byzantines"]),
    ("mongol.SCN", &["Mongols", "Turks", "Franks"]),
    (
        "napoleon.SCN",
        &["French", "British", "Russians", "Austrians"],
    ),
    (
        "NEWWORLD.SCN",
        &["Chinook", "Iroquois", "Adena", "Anasazi", "Maya", "Aztecs"],
    ),
    (
        "SAMURAI.SCN",
        &["Hojo clan", "Taira clan", "Shimaru clan", "Minamoto clan"],
    ),
    (
        "VERNE.SCN",
        &[
            "Anglo Alliance",
            "Continental Alliance",
            "Muslims",
            "Asians",
            "Secret Evil Society",
        ],
    ),
    (
        "WW1.SCN",
        &["Central Powers", "British", "French", "Russians"],
    ),
    (
        "WW79.SCN",
        &[
            "Soviet Bloc",
            "Chinese",
            "North American",
            "West European",
            "Indians",
            "Middle East",
        ],
    ),
    ("X-COM.SCN", &["X-COM Squad"]),
    // Older than Test of Time
    (
        "blood&iron201.scn",
        &[
            "Prussians",
            "English",
            "French",
            "Austrians",
            "Italians",
            "Russians",
        ],
    ),
    ("HundredYrs.scn", &["England", "France"]),
    (
        "Reconq.scn",
        &[
            "Mauren",
            "Kastilier",
            "Aragonier",
            "Leoner",
            "Portugiesen",
            "Navarra",
        ],
    ),
    ("1967.scn", &["Israelies"]),
    (
        "The Age of Napoleon.scn",
        &[
            "Russian Empire",
            "Kingdom of Prussia",
            "Empire of France",
            "Austrian Empire",
            "United States",
            "British Empire",
        ],
    ),
    (
        "BoerWar.scn",
        &["Boers", "British Empire", "Portuguese", "Germans"],
    ),
    ("1642-49.scn", &["Royalists", "Parliamentary English"]),
    ("grtgame.scn", &["Russians", "English"]),
    (
        "habsburg.scn",
        &[
            "Habsburgs",
            "English",
            "French",
            "Netherlands",
            "Ottoman Turks",
            "Protestant Cities",
        ],
    ),
    (
        "Italy.scn",
        &[
            "French",
            "Venetians",
            "Milanese",
            "Medicis",
            "Papacy",
            "Aragonese",
        ],
    ),
    ("armada.scn", &["Spanish", "English"]),
    ("1812.scn", &["British"]),
    ("ROSEWAR.SCN", &["House of Lancaster", "House of York"]),
    (
        "worldwarone.scn",
        &[
            "Russian Empire",
            "Austria-Hungary",
            "German Empire",
            "Ottoman Empire",
            "United States",
            "Entente cordiale",
        ],
    ),
    ("2Players.scn", &["Israelis", "United Arab Republic"]),
    ("October War.scn", &["United Arab Republic"]),
    ("Yom Kipur War.scn", &["Israelis"]),
];

/// The civs of `names` that the author of the start `path` means to be played, the best first. Nothing if one of those
/// named is not there: then it is another scenario under the same name.
pub fn meant(path: &str, names: &[&str]) -> Vec<usize> {
    let start = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let entry = MEANT.iter().find(|(s, _)| s.eq_ignore_ascii_case(start));
    let place = |civ: &&str| names.iter().position(|n| n.trim() == *civ);
    let civs = entry.map_or(&[][..], |(_, civs)| civs);
    civs.iter()
        .map(place)
        .collect::<Option<_>>()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_is_named_only_in_the_scenario_it_belongs_to() {
        let names = ["Russians", "Americans ", "British"];
        assert_eq!(meant("League/totalwar_br.SCN", &names), [2]);
        assert_eq!(meant("TotalWar.scn", &names), [1]);
        // MGE's Napoleon and the League's have the same name.
        assert!(meant("Napoleon.scn", &["France", "Russia"]).is_empty());
        assert!(meant("other.scn", &names).is_empty());
    }

    #[test]
    fn no_start_stands_there_twice() {
        let mut starts: Vec<_> = MEANT.iter().map(|m| m.0.to_ascii_lowercase()).collect();
        starts.sort();
        assert!(starts.windows(2).all(|w| w[0] != w[1]));
    }
}
