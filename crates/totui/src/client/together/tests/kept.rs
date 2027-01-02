//! A game that is won by spaceship and played on: its record goes on after the end.
use super::*;

#[test]
fn a_won_game_that_goes_on_is_recorded_on() {
    if home().is_none() {
        return;
    }
    // A judged game of the partner for standard games, with the two orders of a person who keeps playing.
    let won = include_str!("../../../../../../docs/play/standard-games/program-seed66010.orders");
    let mut game: Value = serde_json::from_str(won).unwrap();
    let end = hex(&game["board"]);
    let orders = game["orders"].as_array_mut().unwrap();
    orders.push(json!({"action": "keep_playing"}));
    orders.push(json!({"action": "end_turn"}));
    let mut again = Recorded::parse(&game.to_string()).unwrap();
    let config = again.world.unwrap().config;
    let files = seat::world::load(Path::new(&home().unwrap()), &config).unwrap();
    let mut s = again.begin_world(&files).unwrap();
    let mut ended = false;
    while again.step(&mut s).unwrap() {
        ended |= s.phase() == Phase::GameOver && s.board() == end;
    }
    assert!(ended, "on the judged board");
    assert!(!again.unfinished());
    assert_eq!(s.phase(), Phase::Human, "the turn after the end");
    assert_ne!(s.board(), end);
}
