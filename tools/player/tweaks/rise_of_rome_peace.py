"""The Rise of Rome as the Macedonians or the Seleucids, one program for both: the standard AI, without changes of government, and four common fixes:
peace with everybody, guards, calm towns, and wonders with the caravans of all towns. Judged: docs/play/rise-of-rome/judged-peace.md."""
from standard import *

# The side is the caller's; this one is for who names none.
SCENARIO, CIV = "Scenario/ROME/ROME.SCN", 3

PLAYER = led(use=[{"keep_peace": {"all": True}}, "guard_objectives", "calm_cities", {"finish_wonders": {"gate": True}}], governs=False)
