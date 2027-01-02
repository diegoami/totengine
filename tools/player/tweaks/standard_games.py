"""A new game on a generated world: the standard AI leads the soldiers, and the common fixes the towns, the settlers, research and the government."""
from standard import *

SCENARIO, CIV = "new:original:normal:5", 1

PLAYER = led([Peace()], sees="seat", use=["grow_cities", "work_land", "build_up", "learn_govern", "fly_home"])
