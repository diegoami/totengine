"""Muster attackers and keep a separate garrison in Vandal objectives."""

from standard import led


SCENARIO, CIV = "FallRome/SCN/ROMFALL_VAN.scn", 4
PLAYER = led(use=[
    {"muster": {"wait": 2, "reach": 10, "least": 5}},
    {"guard_objectives": {"spend": 100, "reserve": 60}},
])
