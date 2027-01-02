"""What the fixes for an empty land share: the searches and steps of `skills.Player`, for any seat. It is no fix itself."""
from skills import Player

KINDS = {}


def player(seat):
    """The seat with what a `Player` can do besides. One that is a Player is taken as it is; for any other the two share all they know."""
    if isinstance(seat, Player):
        return seat
    kind = KINDS.setdefault(type(seat), type(type(seat).__name__, (type(seat), Player), {"log": None}))
    both = object.__new__(kind)
    seat.__dict__.setdefault("blocked", set())
    both.__dict__ = seat.__dict__
    return both


def number(row, key):
    """A figure of a town, 0 where the game does not say it."""
    return row.get(key) or 0
