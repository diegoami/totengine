"""A new game on a generated world: the standard AI leads the soldiers, and the common fixes the towns, the settlers, research and the government."""
from standard import *

SCENARIO, CIV = "new:original:normal:5", 1

# Towns two squares apart and up to forty: in practice nearly all games with too few towns by turn 200 were lost. The Republic from turn 180, when they have
# grown.
PLAYER = led([Peace()], sees="seat", use=[{"grow_cities": {"apart": 2, "most": 40}}, {"work_land": {"each": 0.5}}, "build_up", {"learn_govern": {"free": 180}}, "fly_home"])
