# The standard AI's results in every scenario

**CHANGELOG, Added**: How the standard AI fares in every installed scenario, in the computer's seat and in a person's (docs/play/standard.md).

**CHANGELOG, Fixed**: A game took no more than 100,000 orders, so that one in which a program leads a side broke off late in a large scenario. It takes a million now, as many as a recorded game may hold.

**Makefile**: `tools/standard_results.py` and `tools/test_standard_results.py` belong in the lists of Python files that are compiled and tested.

**Pinned files changed**: `crates/engine/src/human.rs` (`MOST_REQUESTS`; `whole_board`, hidden, for the example that counts). Nothing in a save, a checkpoint or a recording is different.

**How to repeat it**: `cargo build --release -p totui --example results`, then `tools/standard_results.py play HOME GAMES`, `sides`, `sides --idle`, `judge` and `table`. The games stay outside the repository.

**For later, not begun**: Warring States takes 2 to 4 seconds a turn, 87 % of it in its author's own script, which goes over all cities and for some of them over all units again. Worth measuring in our Lua host: lists of cities and units
that are kept until something changes.
