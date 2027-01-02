"""The American Civil War as the Confederates: the standard AI, and three common fixes that it lacks. Judged: docs/play/civil-war-south/judged.md."""
from standard import *

SCENARIO, CIV = "Scenario/CIVILWAR/civilwar.SCN", 6

PLAYER = led(use=["guard_objectives", "spend_gold", "calm_cities"], governs=False)  # judged without
