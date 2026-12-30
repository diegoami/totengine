"""Observation-only muster and progress tracking for a player's chosen route.

One column per objective. The caller owns recruitment, terrain, combat and orders.
Use unit IDs for history and current slots for commands, as the seat does.
"""
from dataclasses import dataclass


@dataclass(frozen=True)
class Checkpoint:
    at: tuple
    radius: int = 0
    muster: int = 1
    wait: int = 0

    def __post_init__(self):
        if self.radius < 0 or self.muster < 1 or self.wait < 0:
            raise ValueError("invalid muster, wait or radius")


@dataclass
class Progress:
    stage: int
    best: int
    improved: int
    waiting: int | None = None
    stalled: bool = False
    departed: bool = False


class Column:
    """Sample once before issuing orders each turn. No order counts as progress."""

    def __init__(self, checkpoints, stall=3):
        self.route = tuple(checkpoints)
        if not self.route or stall < 1:
            raise ValueError("need a route and a positive stall interval")
        self.stall = stall
        self.members = {}
        self.events = []
        self.turn = None

    def observe(self, turn, units, distance, ready=lambda u: True):
        """Use only the current assigned roster. Missing members may have been reassigned.

        Return a map from current slot to the next destination. Omission means
        wait, or the route has finished. The last checkpoint is the destination.
        """
        if self.turn is not None and turn <= self.turn:
            raise ValueError("observe a column once per turn, in order")
        self.turn = turn
        roster = {u["id"]: u for u in units}
        for uid in list(self.members):
            if uid not in roster:
                record = self.members.pop(uid)
                self.events.append([turn, "left_roster", uid, record.stage])
        groups = {}
        goals = {}
        for uid, u in roster.items():
            pos = (u["x"], u["y"])
            if uid not in self.members:
                self.members[uid] = Progress(0, distance(pos, self.route[0].at), turn)
                self.events.append([turn, "assigned", uid, 0])
            r = self.members[uid]
            if r.stage > 0 and not r.departed:
                previous = self.route[r.stage - 1]
                if distance(pos, previous.at) > previous.radius:
                    self.events.append([turn, "departed", uid, r.stage - 1])
                    r.departed = True
            point = self.route[r.stage]
            gap = distance(pos, point.at)
            if gap <= point.radius:
                if r.waiting is None:
                    self.events.append([turn, "in_radius", uid, r.stage])
                    r.waiting = turn
                r.stalled = False
                if r.stage + 1 < len(self.route) and ready(u):
                    groups.setdefault(r.stage, []).append(uid)
                continue
            if r.waiting is not None or gap < r.best:
                r.waiting, r.best, r.improved, r.stalled = None, gap, turn, False
            if turn - r.improved >= self.stall and not r.stalled:
                r.stalled = True
                self.events.append([turn, "stalled", uid, r.stage])
            goals[u["index"]] = point.at
        for stage, group in groups.items():
            point = self.route[stage]
            waited = turn - min(self.members[i].waiting for i in group)
            if len(group) < point.muster and waited < point.wait:
                continue
            goal = self.route[stage + 1].at
            for uid in group:
                u = roster[uid]
                gap = distance((u["x"], u["y"]), goal)
                self.members[uid] = Progress(stage + 1, gap, turn)
                goals[u["index"]] = goal
                self.events.append([turn, "released", uid, stage])
        return goals


def loss_sites(reports, turn, window=10, minimum=2):
    """Rank repeated losses by square from (turn, position, loss count) observations.

    Count the defender's position or the square an attacker failed to take.
    Neither tells us the current enemy position. Supply each report only once.
    """
    if window < 1 or minimum < 1:
        raise ValueError("window and minimum must be positive")
    sites = {}
    for when, at, count in reports:
        if turn-window < when <= turn and count:
            row = sites.setdefault(tuple(at), dict(at=tuple(at), losses=0, latest=when))
            row["losses"] += count
            row["latest"] = max(row["latest"], when)
    return sorted((row for row in sites.values() if row["losses"] >= minimum),
                  key=lambda row: (-row["losses"], -row["latest"], row["at"]))
