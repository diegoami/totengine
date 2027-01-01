from city_care import rehome_stationed
from fixes import Fix


class Rehome(Fix):
    name = "rehome"
    symptom = "units are disbanded because their home town has too few shields, or are lost with the home town"
    does = ("A unit that stands in another town of ours than its home gets that town as its home, if the old one has a shield deficit and "
            "the new one can pay. With `frail` it also does so when the home is in danger of falling.")
    numbers = {"spare": 1, "at_zero": False, "frail": True}
    costs = "No gold. The new home builds more slowly by a shield for each unit."
    harm = "A town that builds what the war needs pays for somebody else's soldier; `at_zero` lost the Babylonian program a game."

    def apply(self, seat):
        from fixes.common import board
        from city_care import approached, infantry
        from tactics import at
        rehome_stationed(seat, self.spare, at_zero=self.at_zero)
        if not self.frail:
            return
        view = board(seat)
        weak = {c["index"] for p, c in view.home.items() if c["support"] and len(infantry(view, p)) < 2 and approached(view, p)}
        for u in sorted(view.units, key=lambda u: u["index"]):
            if u.get("home_city") not in weak or view.kind(u)["role"] >= 5:
                continue
            here = next((c for c in seat.state["cities"] if at(c) == at(u)), None)
            if not here or here["index"] in weak or (here["shields"] or 0) < self.spare + 1 or here["disorder"]:
                continue
            with seat.because(f"Its home may fall; {here['name']} pays for it from now on."):
                if seat.act("home_city", unit=u["index"]).get("ok"):
                    seat.look()


FIX = Rehome
