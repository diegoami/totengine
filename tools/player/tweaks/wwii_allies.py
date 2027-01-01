"""Allied Prince practice. Concentrate the Egyptian force early."""

from standard import Only, Targets, led


SCENARIO, CIV = "Scenario/WWII/WWII.SCN", 6
PLAYER = led([Only(Targets(["Tobruk", "Tripoli"], reach=16, leave=0), first=1, last=14)])
