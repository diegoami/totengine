"""The Rise of Rome as the Carthaginians, the Seleucids or the Romans, one program for all three: the standard AI, and three common fixes that it lacks.
Judged: docs/play/rise-of-rome/judged-carthage-seleucids.md, judged-romans.md. The Ptolemies have a program of their own (rise_of_rome.py)."""
from standard import *

# The side is the caller's; this one is for who names none.
SCENARIO, CIV = "Scenario/ROME/ROME.SCN", 2

PLAYER = led(use=["guard_objectives", "calm_cities", "finish_wonders"], governs=False)  # judged without
