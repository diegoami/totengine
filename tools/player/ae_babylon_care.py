"""Development adapter for the original-calendar Babylon player.

Keep the original plan and turn milestones frozen for a paired comparison.
The five-year edition needs different timing. Its hand checkpoint trials live
under docs/play/ae3500-five-year.
"""

from ae_babylon import Babylon, CIV, SCENARIO
from city_care import CityCare

__all__ = ["CIV", "SCENARIO", "PLAYER"]


class BabylonWithCityCare(Babylon):
    CITY_FIXES = ()

    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.city_care = CityCare(fixes=self.CITY_FIXES, food_rows=20)

    def end_turn(self):
        # Try support on its own first. CITY_FIXES=() runs the frozen orders.
        # Compare equivalent seeds before adding garrisons or citizen changes.
        if self.CITY_FIXES:
            self.city_care.apply(self)
        return super().end_turn()


PLAYER = BabylonWithCityCare
