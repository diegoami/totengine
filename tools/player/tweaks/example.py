"""The worked example of docs/play/protocol.md: the Carthaginians of Hannibal, led by the standard AI with three tweaks.

It shows how a file of tweaks is written. It is no player for this scenario: hannibal_road.py is.
"""
from standard import *

SCENARIO, CIV = "Scenario/Hannibal/Hannibal.scn", 6

TWEAKS = [
    Targets(["Saguntum", "Messana"], at_once=2),        # the AI leaves both alone for a long time
    Garrison(2, ["Carthage", "Carthago Nova"]),         # and these two are not to be lost
    Keep(300, but=["City Walls"]),                      # gold for bad days, but walls may be bought
]
PLAYER = led(TWEAKS)
