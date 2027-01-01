"""Run with python3 -m unittest discover -s tools/player -p 'test_beside.py'.

The program beside a person without any game: a client of paper says what the engine would.
"""
import copy
import importlib
import inspect
import json
import os
import re
import sys
import unittest

from beside import MOST_IN_VAIN, beside
from seat import Over, Seat

HELLO = {"type": "hello", "move_fragments": 3, "unit_types": [{"id": 0, "name": "Legion", "hold": 0, "flags": 0}], "improvements": [],
         "map": {"width": 20, "height": 20, "flat": True}, "scenario": {"objectives": []}}


def board(turn=1):
    return {"type": "turn", "turn": turn, "messages": [{"section": "CITY", "text": f"dawn {turn}"}], "squares": [], "civ": {"gold": 100},
            "units": [{"index": i, "id": 10 + i, "type": 0, "x": i, "y": 0, "moves_left": 3, "orders": -1} for i in (1, 2)],
            "cities": [{"index": 5, "id": 50, "x": 3, "y": 1, "price": 40, "can_build": {"units": [0], "improvements": [1]}}],
            "seen_units": [], "seen_cities": [], "others": []}


class Paper:
    """A client that says to each order what `words` have next: yes, no (the person's), never (the game's), or a word of
    `again`; after the last of them it goes away."""

    def __init__(self, *words):
        self.words, self.turn, self.stdout, self.stdin = list(words), 1, self, self
        self.asked, self.lines = [], [HELLO, board()]

    def write(self, line):
        order = json.loads(line)
        if order["action"] in ("state", "begun"):
            if order["action"] == "state":
                self.lines.append({**board(self.turn), "type": "state", "messages": []})
            return
        self.asked.append(order["action"] + str(order.get("unit", "")))
        word = self.words.pop(0) if self.words else None
        result = {"type": "result", "action": order["action"], "ok": word == "yes", "messages": []}
        if word == "yes":
            here = board(self.turn)
            result["unit"] = next((u for u in here["units"] if u["index"] == order.get("unit")), None)
            result["city"] = here["cities"][0] if "city" in order else None
            self.lines.append(result)
            if order["action"] == "end_turn":
                self.turn += 1
                self.lines.append(board(self.turn))
        elif word in ("no", "never"):
            self.lines.append({**result, "error": word, **({"refused": True} if word == "no" else {})})
        elif word:
            self.turn = word["turn"]
            self.lines += [{"type": "again", "count": 1, "paid": word["paid"], "draft": word.get("draft", False)}, board(self.turn)]

    def readline(self):
        return json.dumps(self.lines.pop(0)) + "\n" if self.lines else ""


def again(turn=1, paid=()):
    return {"turn": turn, "paid": list(paid)}


class Walker(Seat):
    """Each day both units take a step and the city buys; it counts its days in its head."""

    def __init__(self, *a, **k):
        self.days, self.half = 0, None
        super().__init__(*a, **k)

    def play(self):
        while not self.over:
            self.days += 1
            self.half = "a plan"
            self.on_question = lambda q: {"answer": 7}
            for u in list(self.state["units"]):
                if u["moves_left"] > 0:
                    self.act("move", unit=u["index"], to=[0, 0])
            if self.state["cities"][0]["price"]:
                self.act("buy", city=5)
            self.half = None
            del self.on_question
            self.end_turn()


def play(player, *words, **k):
    """The program with a client that says these words; and what it asked for."""
    paper = Paper(*words)
    p = beside(player)("a.scn", 1, 1, program=paper, **k)
    try:
        p.through()
    except Over:
        pass
    return p, paper.asked


class BesideTest(unittest.TestCase):
    def test_a_program_that_is_let_plays_on(self):
        p, asked = play(Walker, *["yes"] * 7)
        self.assertEqual(asked, ["move1", "move2", "buy", "end_turn"] * 2)
        self.assertEqual(p.days, 2)

    def test_a_no_leaves_the_unit_alone_for_the_day(self):
        _, asked = play(Walker, "no", "yes", "yes", "yes", "yes")
        self.assertEqual(asked, ["move1", "move2", "buy", "end_turn", "move1", "move2"])

    def test_a_no_leaves_the_city_alone_for_the_day(self):
        class Buyer(Seat):
            def play(self):
                self.act("buy", city=5)
                seen.append((self.state["cities"][0]["price"], self.state["cities"][0]["can_build"]["units"]))
                self.act("build", city=5, unit_type=0)
                self.end_turn()
                seen.append(self.state["cities"][0]["price"])
                raise Over

        seen = []
        _, asked = play(Buyer, "no", "yes")
        self.assertEqual(asked, ["buy", "end_turn"])
        self.assertEqual(seen, [(None, []), 40])

    def test_a_refusal_of_the_games_is_no_persons_no(self):
        class Twice(Seat):
            def play(self):
                self.act("move", unit=1, to=[0, 0])
                self.act("move", unit=1, to=[2, 0])
                raise Over

        _, asked = play(Twice, "never", "yes")
        self.assertEqual(asked, ["move1", "move1"])

    def test_the_day_begins_anew_with_the_mornings_memory(self):
        """The plan of the broken day is gone, and what was refused stays refused."""
        p, asked = play(Walker, "no", again(), "yes")
        self.assertEqual(asked, ["move1", "move2", "move2", "buy"])
        self.assertEqual(p.days, 1, "counted once, though it began twice")
        self.assertEqual([m["text"] for m in p.messages], ["dawn 1", "dawn 1"], "the news of the day are all there")

    def test_an_answer_prepared_for_a_broken_talk_is_forgotten(self):
        class Talker(Seat):
            begun = 0

            def play(self):
                Talker.begun += 1
                if Talker.begun == 2:
                    answers.append(self.on_question({"default": 3}))
                    raise Over
                self.on_question = lambda q: {"answer": 7}
                self.act("move", unit=1, to=[0, 0])

        answers = []
        play(Talker, again())
        self.assertEqual(answers, [{"answer": 3}])

    def test_a_question_before_the_first_day_can_be_given_back(self):
        """Some scenarios ask what to learn before the first turn: the person says no, plays, and gives the word back."""
        question = {"type": "question", "ask": "research", "messages": []}
        for draft in (False, True):
            for then in ([question, board()], [board()]):
                paper = Paper("yes")
                anew = {"type": "again", "count": 1, "paid": [5], "draft": draft}
                paper.lines = [HELLO, question, anew, *then]
                answers = []

                class Asked(Walker):
                    def on_question(self, q):
                        return {"action": "answer", "answer": 7}

                write = paper.write
                paper.write = lambda line: answers.append(json.loads(line)) if "answer" in json.loads(line) or "begun" in line else write(line)
                seat = beside(Asked)("x", 1, 1, program=paper)
                self.assertEqual([a["action"] for a in answers], ["answer", "begun"] + ["answer"] * (len(then) - 1))
                self.assertEqual((seat.beside_day, seat.beside_paid, seat.state["cities"][0]["price"]), (1, {5}, None))
                self.assertEqual(seat.beside_real, ([board()["messages"][0]], set()) if draft else None)
                paper.write = write
                with self.assertRaises(Over):
                    seat.through()
                self.assertEqual(paper.asked[:1], ["move1"])

    def test_nothing_is_paid_twice_on_one_day(self):
        _, asked = play(Walker, "yes", "yes", "yes", again(paid=[5]), "yes", "yes", "yes", "yes", "yes", "yes")
        self.assertEqual(asked, ["move1", "move2", "buy", "end_turn", "move1", "move2", "end_turn", "move1", "move2", "buy", "end_turn"])

    def test_a_program_that_sits_down_at_noon_does_not_pay_again_either(self):
        _, asked = play(Walker, *["yes"] * 6, paid=[5])
        self.assertEqual(asked, ["move1", "move2", "end_turn", "move1", "move2", "buy", "end_turn"])

    def test_what_was_paid_before_a_day_begun_by_hand_counts(self):
        """The person has ended the turn, bought something on the next, and gives the word back."""
        _, asked = play(Walker, "no", again(turn=2, paid=[5]), "yes", "yes", "yes", "yes", "yes", "yes")
        self.assertEqual(asked, ["move1", "move2", "move1", "move2", "end_turn", "move1", "move2", "buy", "end_turn"])

    def test_what_is_ordered_for_ever_ends_the_day(self):
        class Stubborn(Seat):
            def play(self):
                while True:
                    self.act("move", unit=1, to=[0, 0])

        _, asked = play(Stubborn, *["never"] * (MOST_IN_VAIN + 1))
        self.assertEqual(asked, ["move1"] * (MOST_IN_VAIN + 1) + ["end_turn"])
        # The same where the person has said no: then nobody is asked at all any more.
        _, asked = play(Stubborn, "no")
        self.assertEqual(asked, ["move1", "end_turn"])

    def test_the_morning_is_a_copy(self):
        class Lists(Seat):
            def __init__(self, *a, **k):
                self.sent = {"envoys": [1]}
                super().__init__(*a, **k)

        p = beside(Lists)("a.scn", 1, 1, program=Paper())
        before = copy.deepcopy(p.beside_morning)
        p.sent["envoys"].append(2)
        self.assertEqual(p.beside_morning, before)


class Listener(Walker):
    """It knows from the news how far the story has come."""

    story = ()

    def act(self, action, **what):
        r = super().act(action, **what)
        self.hear(r.get("messages") or [])
        return r

    def hear(self, messages):
        self.story += tuple(m["text"] for m in messages if m["section"] == "EVENT")


class News(unittest.TestCase):
    def told(self, turn):
        """The person plays by hand, and an event comes with what he does."""
        client = Paper("yes", again(turn))
        write = client.write

        def with_news(line):
            write(line)
            if client.lines and client.lines[-1]["type"] == "turn" and len(client.asked) == 2 and not with_news.done:
                client.lines[-1]["messages"].append({"section": "EVENT", "text": "Part 2"})
                with_news.done = True

        with_news.done = False
        client.write = with_news
        p = beside(Listener)("s", 1, 1, program=client)
        with self.assertRaises(Over):
            p.through()
        return p.story

    def test_what_the_news_of_the_day_told_is_kept(self):
        self.assertEqual(self.told(1), ("Part 2",))

    def test_also_when_the_person_has_ended_the_turn(self):
        self.assertEqual(self.told(2), ("Part 2",))


if __name__ == "__main__":
    unittest.main()


class Names(unittest.TestCase):
    def test_no_program_of_the_table_has_a_name_that_the_runner_takes(self):
        """What the runner keeps and does stands in the program's own object: the same name twice and one of them is lost."""
        here = os.path.dirname(os.path.abspath(__file__))
        with open(f"{here}/../../docs/play/players.json") as f:
            modules = [p["module"] for p in json.load(f)["programs"]]
        for module in modules:
            player = importlib.import_module(module).PLAYER
            runner = beside(player)
            with open(f"{here}/beside.py") as f:
                kept = set(re.findall(r"self\.(beside_\w+)", f.read()))
            new = {n for n in vars(runner) if not n.startswith("__") and not hasattr(Seat, n)} | kept
            written = "".join(inspect.getsource(sys.modules[c.__module__]) for c in player.__mro__[:-1])
            theirs = set(dir(player)) | set(re.findall(r"self\.(\w+)", written))
            self.assertEqual(new & theirs, set(), module)


class Drafts(unittest.TestCase):
    def test_nothing_of_a_draft_stays(self):
        """On the copy unit 1 is refused; on the real day it is asked for again, and the news of the draft are gone."""
        client = Paper("yes", {**again(), "draft": True}, "no", "yes", again(), "yes", "yes", "yes")
        p = beside(Walker)("s", 1, 1, program=client)
        with self.assertRaises(Over):
            p.through()
        # move1, move2 (broken off) | draft: move1 no, move2, buy (broken off) | the day: move1, move2, buy
        self.assertEqual(client.asked[:8], ["move1", "move2", "move1", "move2", "buy", "move1", "move2", "buy"])

    def test_a_no_before_the_draft_holds_in_it_and_after_it(self):
        client = Paper("no", {**again(), "draft": True}, "yes", again(), "yes", "yes")
        p = beside(Walker)("s", 1, 1, program=client)
        with self.assertRaises(Over):
            p.through()
        self.assertEqual(client.asked[:6], ["move1", "move2", "move2", "buy", "move2", "buy"])
