"""Prince practice policy for Ancient Empires 1200 BC, with the original AI as its base."""

import os

from standard import Build, Garrison, Led, Only, Rates, Targets, Tweak

SCENARIO = 'Scenario/ToT_AE-1200BC/ae-1200b.scn'
CIV = int(os.environ.get('BRONZE_AGE_CIV', '5'))

EGYPTIAN_DEPOTS = (
    'Memphis', 'Thebes', 'Bubastis', 'Tanis', 'Heliopolis', 'Meidum', 'Amarna',
)
EGYPTIAN_OBJECTIVES = (
    'Gaza', 'Askelon', 'Byblos', 'Kadesh', 'Sidon', 'Tyre', 'Jerusalem', 'Damascus',
    'Hamath', 'Aleppo', 'Carchemish', 'Melitene', 'Kanesh', 'Hattusas', 'Wassugani',
)


class ChariotResearch(Tweak):
    """Use the seat's research goal and follow its legal choice to that goal."""

    reason = 'research Chariot Tactics for the Egyptian reserve'
    advance = 'Chariot Tactics'

    def morning(self, p):
        advance = next((tech['id'] for tech in p.hello['advances'] if tech['name'] == self.advance), None)
        if advance is None or advance in p.state['civ']['advances'] or p.known.get('chariot_goal'):
            return
        p.known['chariot_goal'] = p.act('research_goal', advance=advance)['ok']

    def question(self, p, q):
        if q.get('ask') != 'research':
            return None
        if p.known.get('chariot_goal'):
            return {'answer': q['default']}
        if any(option['id'] == q['default'] and option['text'] == self.advance for option in q['options']):
            return {'answer': q['default']}
        return None


class BronzeAge(Led):
    """Play the selected civilization with seat-visible information."""

    SEES = 'seat'

    def __init__(self, scenario, civ, seed, **kwargs):
        if civ == 5:
            self.TWEAKS = (
                Only(Garrison(7, ('Canopus',)), first=1, last=14),
                ChariotResearch(),
                Only(Rates(4, 5), first=1, last=15),
                Only(Rates(7, 0), first=16, last=150),
                Only(Build(('Chariot IV',), EGYPTIAN_DEPOTS), first=12),
                Targets(EGYPTIAN_OBJECTIVES, start=12, at_once=2, reach=14, leave=2, force=1.0),
            )
            self.USE = ('use_idle',)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = BronzeAge
