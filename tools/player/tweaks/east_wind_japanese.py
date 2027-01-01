"""Keep two defenders in Japanese conquests through the deadline."""

from standard import led


SCENARIO, CIV = "Scenario/EASTWIND/EASTWIND.SCN", 2
PLAYER = led(use=[{"hold_conquered": {"turns": 45}}])
