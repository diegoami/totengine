"""Ancient Empires 1200 BC, one program for the Egyptians, Babylonians, Assyrians, Sea Peoples and Greeks: the standard AI, and four common fixes that it lacks.
Not judged yet; what was judged of an older version is in docs/play/ae1200/judged.md. Hittites and Minor Powers are no better off with it."""
from standard import *

# The side is the caller's; this one is for who names none.
SCENARIO, CIV = "Scenario/ToT_AE-1200BC/ae-1200b.scn", 5

PLAYER = led(use=["press_on", "sortie", "guard_objectives", {"muster": {"shy": 4}}])
