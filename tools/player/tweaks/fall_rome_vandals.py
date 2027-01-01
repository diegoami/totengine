"""Vandal Prince practice. Muster attackers early and leave two in conquests."""

from standard import led


SCENARIO, CIV = "FallRome/SCN/ROMFALL_VAN.scn", 4
PLAYER = led(use=[{"muster": {"wait": 2, "reach": 10, "least": 5}}])
