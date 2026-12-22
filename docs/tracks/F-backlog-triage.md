# Track F: backlog triage (read-only)

**Goal.** Tell the owner which open issues are still real, so further tracks can be defined. **No code, no issue edits, no comments.**

**Owns.** only `docs/tracks/triage-report.md` (and `docs/tracks/fragments/F.md` if you want text registered).

## Method
1. List open issues (`gh api -X GET 'repos/diegoami/totengine/issues?state=open&per_page=100&page=N'`, page by page; `--paginate` can stop early) and open milestones with their issues.
2. For every `MUST-FIX` and `follow-up` review issue, decide from the code at `main` (read it, reproduce cheaply when a test or `/state` call suffices): **still reproduces**, **fixed already** (cite the commit), **obsolete**, or **needs the owner**.
   The oldest ones (#375, #428-#431, #448-#453) were filed against v0.19-v0.23; check them first.
3. Group the real ones into candidate tracks (independent file sets, size in slices, dependencies, baseline-pinned files touched), and list the milestone stories (science/rates/government, save and scenario entry, diplomacy, reports,
   experiments, observer, recording, queues, rally points, author tools) with what is missing for each.
4. Write `docs/tracks/triage-report.md`: a table per issue (number, title, verdict, evidence), then the proposed new tracks in the same format as the other briefs (goal, owns, method, done-when), at most six.

## Done when
The report is committed to your branch; report sent with the count of still-real MUST-FIXes and your recommended next two tracks.
