from fixes import Fix
from fixes.land import player

PROPOSAL, KNOWLEDGE = "Line(7)", "Line(1)"     # of DIPLOMACYMENU and of FAVORMENU


class TradeKnowledge(Fix):
    name = "trade_knowledge"
    symptom = "the others exchange advances among themselves and we learn each one alone"
    does = ("Asks every `every` turns each side that will talk for an exchange of advances, as often as it goes on in the same talk, says yes when one of them offers it, and buys an advance "
            "for at most `price` gold.")
    numbers = {"every": 4, "price": 400, "until": 999}
    costs = "What we know: each exchange gives the other side an advance too, and its liking for us wears off a little."
    harm = "A neighbour who will use what he learns against us; a race that the others could win with it."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.asks, self.asked, self.got = None, False, 0

    def apply(self, seat):
        seat = player(seat)
        turn = seat.state["turn"]
        if turn > self.until:
            return
        for o in list(seat.state["others"]):
            if o["relation"] == "War" or (turn + o["civ"]) % self.every or seat.over:
                continue
            self.asked = False
            self.asks, known = o["civ"], len(seat.state["civ"].get("advances") or [])
            with seat.because(f"{o['name']} may know what we do not."):
                done = seat.act("audience", civ=o["civ"])
            self.asks = None
            if done.get("ok") and not seat.over:
                seat.look()
                self.got += max(0, len(seat.state["civ"].get("advances") or []) - known)

    def answer(self, seat, q):
        if q["ask"] == "emissary":
            key = q.get("section") or ""
            if key.startswith(("EXCHANGE", "LEARN")):
                return {"answer": int(not seat.state or seat.state["turn"] <= self.until)}
            if key.startswith("SELLTECH"):
                return {"answer": int(0 < q["gold"] <= self.price)}
        if q["ask"] == "audience" and self.asks == q["civ"]:
            wanted = KNOWLEDGE if q["section"] == "FAVORMENU" else None
            if q["section"] == "DIPLOMACYMENU" and not self.asked:     # once: after the exchanges it is asked again, and then we go
                wanted, self.asked = PROPOSAL, True
            return {"answer": next((o["id"] for o in q["options"] if o["role"] == wanted), 0)}
        return None


FIX = TradeKnowledge
