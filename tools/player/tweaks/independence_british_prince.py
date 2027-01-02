"""Keep two defenders in new British conquests."""

from standard import led


SCENARIO, CIV = "Scenario/INDEPEND/independ.scn", 6
PLAYER = led(use=[{"hold_conquered": {"turns": 45}}])
