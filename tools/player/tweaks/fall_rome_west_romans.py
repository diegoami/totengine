"""Keep enough defenders at the West Roman objectives on the Vandal front."""

from standard import Garrison, led


SCENARIO, CIV = "FallRome/SCN/ROMFALL_VAN.scn", 1
AFRICAN_OBJECTIVES = ((38, 96), (35, 97), (28, 98), (51, 113))
SPANISH_OBJECTIVES = ("Tarraco", "Valentia", "Caesaraugusta", "Carteia")
PLAYER = led([Garrison(4, AFRICAN_OBJECTIVES + SPANISH_OBJECTIVES)])
