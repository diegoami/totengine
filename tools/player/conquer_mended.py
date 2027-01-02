"""`conquer.py` with the two faults mended that keep OpenCiv2's bot at home (docs/play/conqueror.md): what its plan is worth when its ships do sail.

- Who stands in the port is no cargo of a ship there, so a ship without a target goes exploring; the soldiers that our game puts aboard as it leaves are sent ashore first.
- The port stays the port as long as it is ours: the bot takes the biggest city each turn anew, and two of one size change places and never finish a ship.
"""
from conquer import Conquer


class Mended(Conquer):
    def greeted(self):
        super().greeted()
        bot, cargo, choose = self.bot, self.bot.cargo, self.bot.choose_port
        kept = [None]

        def aboard(T, ship):
            return [] if (ship["x"], ship["y"]) in T.my_cities else cargo(T, ship)

        def port(T):
            new = choose(T)
            far = bool(bot.overseas_targets(T))
            if kept[0] and kept[0][0] in T.my_cities and kept[0][1] == far:
                return kept[0][0]
            kept[0] = (new, far) if new else None
            return new

        bot.cargo, bot.choose_port = aboard, port

    def obey(self, action):
        # A ship that goes exploring leaves the sentries of its port behind.
        if action["action"] == "goto":
            ship = self.unit(action["unit"])
            if ship and self.kinds[ship["type"]]["domain"] == 2 and any((c["x"], c["y"]) == (ship["x"], ship["y"]) for c in self.state["cities"]) and self.bot.missions.get(ship["id"], {}).get("phase") == "explore":
                for u in [u for u in self.state["units"] if (u["x"], u["y"]) == (ship["x"], ship["y"]) and u["orders"] == 3 and self.kinds[u["type"]]["domain"] == 0]:
                    self.act("wake", unit=u["index"])
        return super().obey(action)


PLAYER = Mended
