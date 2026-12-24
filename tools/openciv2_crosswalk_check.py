#!/usr/bin/env python3
"""Check docs/evidence/openciv2-crosswalk.json (issue #777, C1).

The crosswalk maps the 65 OpenCiv2 Cleanroom specifications to ToTEngine code,
tests and open gaps. This check needs only the Python standard library.

    python3 tools/openciv2_crosswalk_check.py [--reference DIR] [--json]

`--reference DIR` is the Cleanroom checkout. Without it the check reads
$OPENCIV2_CLEANROOM_REFERENCE, then ../openciv2-cleanroom beside the
repository. With no checkout the expected ID list embedded below is used and
the upstream paths are not checked; the result then says "skipped".

Checked: the schema string; the row count against specification_count; the
ID set against the checkout's docs/algorithms/*.md (or the embedded list),
with no duplicate, missing or unexpected ID; each ID in its upstream_path
filename; every ToTEngine path on disk (a README.md#heading anchor needs a
line starting with '## ' or '### ' followed by that text); every upstream path
in the checkout; the pinned revision; every field in its vocabulary; a
non-empty basis and difference_note (and the other text fields) in each row;
integer issue numbers; no percentage anywhere; ranks 1..n without gaps, 8 to
12 entries, each ID a row; and the consistency of the classification (an
unwired row is reached only by probes, a missing or excluded row by nothing,
a verified row has a probe, a test or a replay behind it).

Every failed check prints one line "FAIL <what>". Exit status is 0 when all
checks pass, 1 otherwise. With --json the result is printed as one JSON object.
"""

import argparse
import json
import os
import re
import subprocess
import sys

SCHEMA = "totengine-openciv2-crosswalk/1"
CROSSWALK = "docs/evidence/openciv2-crosswalk.json"
EVIDENCE_DIR = "docs/evidence/"
EVIDENCE_README = "docs/evidence/README.md"
UPSTREAM_REPOSITORY = "https://github.com/PeterJohnson/openciv2-cleanroom"
UPSTREAM_REVISION = "b7b57c01760528cb86d5df0bd1068bd4d31333c6"
UPSTREAM_CATALOGUE = "docs/algorithms/README.md"
DEFAULT_REFERENCE_NAME = "openciv2-cleanroom"
REFERENCE_ENV = "OPENCIV2_CLEANROOM_REFERENCE"

# The 65 IDs of docs/algorithms/<ID>-*.md at the pinned revision. Used when no
# checkout is available, so the check also works offline.
EXPECTED_IDS = [
    "A01", "A02", "A03", "A04", "A05", "A06", "A07", "A08",
    "C01", "C02", "C03", "C04", "C05", "C06", "C07", "C08", "C09",
    "F01", "F02", "F03", "F04", "F05", "F06",
    "N01", "N02", "N03", "N04", "N05",
    "P01", "P02", "P03", "P04", "P05", "P06", "P07", "P08", "P09", "P10",
    "S01", "S02", "S03", "S04",
    "U01", "U02", "U03", "U04", "U05", "U06", "U07",
    "V01", "V02", "V03", "V04", "V05", "V06", "V07", "V08",
    "W01", "W02", "W03", "W04", "W05", "W06",
    "X01", "X02",
]
FAMILIES = tuple(sorted({spec[:1] for spec in EXPECTED_IDS}))
ID_PATTERN = re.compile(r"^[A-Z]\d\d$")
SPEC_FILE_PATTERN = re.compile(r"^([A-Z]\d\d)-[^/]+\.md$")

IMPLEMENTATIONS = ("verified", "implemented-unverified", "partial", "missing", "unwired",
                   "not-applicable")
EVIDENCE_QUALITIES = ("native-probe", "install-backed-test", "staged-replay", "static-reading",
                      "none")
TOT_DIFFERENCES = ("likely-shared", "known-divergent", "tot-specific", "mge-specific", "unknown")
REUSE_POTENTIALS = ("high", "medium", "low")
REACH = ("desktop", "browser", "headless", "probe", "none")
UPSTREAM_STATUSES = ("implemented", "partial", "unknown")
COSTS = ("low", "medium", "high")
# The ranked list has 8 to 12 entries.
MIN_RANKED, MAX_RANKED = 8, 12

TOP_KEYS = ("schema", "upstream", "target", "note", "specifications", "excluded_families",
            "ranked_opportunities")
UPSTREAM_KEYS = ("repository", "revision", "catalogue", "specification_count")
SPEC_KEYS = ("id", "title", "upstream_path", "subject", "family", "upstream_implementation",
             "totengine")
UPSTREAM_IMPL_KEYS = ("paths", "status", "basis")
TOTENGINE_KEYS = ("modules", "probes_and_tests", "evidence", "issues", "reach", "implementation",
                  "evidence_quality", "tot_difference", "difference_note", "reuse_potential",
                  "required_verification", "basis")
EXCLUDED_KEYS = ("family", "reason")
RANKED_KEYS = ("rank", "ids", "benefit", "cost", "owner_issues", "why")


class Result:
    """What one run found: failed checks, skipped parts and the check count."""

    def __init__(self):
        self.failures = []
        self.skipped = []
        self.checks = 0
        self.specifications = 0

    def ok(self, condition, message):
        """Count one check; record `message` when it fails."""
        self.checks += 1
        if not condition:
            self.failures.append(message)
        return bool(condition)

    @property
    def passed(self):
        return not self.failures

    def summary(self):
        if self.failures:
            return ("FAILED %d specifications, %d checks, %d failures"
                    % (self.specifications, self.checks, len(self.failures)))
        return "ok %d specifications, %d checks" % (self.specifications, self.checks)


def load_crosswalk(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def _string_list(value):
    return isinstance(value, list) and all(isinstance(item, str) for item in value)


def _is_issue(value):
    return isinstance(value, int) and not isinstance(value, bool) and value > 0


def _keys(result, obj, keys, where):
    """Check that `obj` is a mapping with exactly `keys`; return it or {}."""
    if not result.ok(isinstance(obj, dict), "%s: must be an object" % where):
        return {}
    for key in keys:
        result.ok(key in obj, "%s: key %r is missing" % (where, key))
    for key in sorted(obj):
        result.ok(key in keys, "%s: key %r is not in the schema" % (where, key))
    return obj


def _text(result, obj, key, where, allow_empty=False):
    value = obj.get(key)
    if not result.ok(isinstance(value, str), "%s: %s must be a string" % (where, key)):
        return ""
    if not allow_empty:
        result.ok(bool(value.strip()), "%s: %s is empty" % (where, key))
    return value


def _list(result, obj, key, where):
    value = obj.get(key)
    if not result.ok(_string_list(value), "%s: %s must be a list of strings" % (where, key)):
        return []
    return value


def _enum(result, value, allowed, what):
    return result.ok(value in allowed, "%s: %r is not one of %s" % (what, value, ", ".join(allowed)))


def _strings(value):
    """Every string in a JSON value, in document order."""
    if isinstance(value, str):
        yield value
    elif isinstance(value, list):
        for item in value:
            yield from _strings(item)
    elif isinstance(value, dict):
        for item in value.values():
            yield from _strings(item)


# ------------------------------------------------------------- local side
def readme_headings(repo):
    """Heading texts of the lines that start with '## ' or '### '."""
    headings = set()
    try:
        with open(os.path.join(repo, EVIDENCE_README), encoding="utf-8") as handle:
            for line in handle:
                if line.startswith("## ") or line.startswith("### "):
                    headings.add(line[3:].rstrip("\r\n").strip())
    except OSError:
        pass
    return headings


def local_path_problem(repo, path, headings):
    """Why `path` does not exist, or None when it does."""
    if not path.strip():
        return "is empty"
    if path.startswith("/") or os.path.isabs(path) or ".." in path.split("/"):
        return "must be a relative path inside the repository"
    if "#" in path:
        file_part, _, heading = path.partition("#")
        if file_part != EVIDENCE_README:
            return "a '#' anchor is allowed only after %s" % EVIDENCE_README
        if heading not in headings:
            return "no line in %s starts with '## ' or '### ' followed by %r" % (EVIDENCE_README, heading)
        return None
    if not os.path.lexists(os.path.join(repo, path)):
        return "does not exist"
    return None


def reference_ids(reference):
    """The spec IDs of docs/algorithms/<ID>-*.md in a checkout, sorted."""
    names = []
    try:
        names = os.listdir(os.path.join(reference, "docs", "algorithms"))
    except OSError:
        pass
    ids = set()
    for name in names:
        match = SPEC_FILE_PATTERN.match(name)
        if match:
            ids.add(match.group(1))
    return sorted(ids)


def checkout_revision(reference):
    """HEAD of the checkout, or None when it cannot be read without git."""
    if not os.path.exists(os.path.join(reference, ".git")):
        return None
    try:
        done = subprocess.run(
            ["git", "--no-optional-locks", "-C", reference, "rev-parse", "HEAD"],
            capture_output=True, text=True, timeout=30, check=False)
    except (OSError, subprocess.SubprocessError):
        return None
    if done.returncode != 0:
        return None
    return done.stdout.strip() or None


# -------------------------------------------------------------- the check
def check_document(doc, repo, reference=None):
    """Check one parsed crosswalk. `reference` is a checkout path or None."""
    result = Result()
    # One rule of the crosswalk: it states coverage, never a completion percentage.
    with_percent = [text for text in _strings(doc) if "%" in text]
    result.checks += 1
    for text in with_percent:
        result.failures.append("no percentage is allowed anywhere; found one in %r" % text[:80])

    doc = _keys(result, doc, TOP_KEYS, "document")
    result.ok(doc.get("schema") == SCHEMA, "schema: %r is not %r" % (doc.get("schema"), SCHEMA))
    for key in ("target", "note"):
        _text(result, doc, key, "document")

    upstream = _keys(result, doc.get("upstream"), UPSTREAM_KEYS, "upstream")
    result.ok(upstream.get("repository") == UPSTREAM_REPOSITORY, "upstream repository: %r is not %r"
              % (upstream.get("repository"), UPSTREAM_REPOSITORY))
    result.ok(upstream.get("revision") == UPSTREAM_REVISION, "upstream revision: %r is not the pin %r"
              % (upstream.get("revision"), UPSTREAM_REVISION))
    result.ok(upstream.get("catalogue") == UPSTREAM_CATALOGUE, "upstream catalogue: %r is not %r"
              % (upstream.get("catalogue"), UPSTREAM_CATALOGUE))

    rows = doc.get("specifications")
    if not result.ok(isinstance(rows, list), "specifications: must be a list"):
        rows = []
    result.specifications = len(rows)
    count = upstream.get("specification_count")
    if result.ok(isinstance(count, int) and not isinstance(count, bool),
                 "upstream specification_count: must be an integer"):
        result.ok(count == len(rows), "upstream specification_count: %d is not the %d rows"
                  % (count, len(rows)))

    excluded = doc.get("excluded_families")
    if not result.ok(isinstance(excluded, list), "excluded_families: must be a list"):
        excluded = []
    excluded_families = set()
    for index, raw in enumerate(excluded):
        where = "excluded_families[%d]" % index
        entry = _keys(result, raw, EXCLUDED_KEYS, where)
        family = _text(result, entry, "family", where)
        _text(result, entry, "reason", where)
        if family:
            if result.ok(family in FAMILIES,
                         "%s: family %r is not a catalogue family" % (where, family)):
                excluded_families.add(family)

    # The ID set: from the checkout when there is one, else from the constant.
    use_reference = reference is not None
    wanted = reference_ids(reference) if use_reference else list(EXPECTED_IDS)
    where_from = "docs/algorithms/*.md in the reference" if use_reference else "the embedded list"

    headings = readme_headings(repo)
    result.ok(bool(headings), "%s: no '## ' or '### ' heading can be read" % EVIDENCE_README)

    ids = []
    for index, raw in enumerate(rows):
        where = "specifications[%d]" % index
        spec = _keys(result, raw, SPEC_KEYS, where)
        spec_id = _text(result, spec, "id", where)
        if not spec_id:
            continue
        ids.append(spec_id)
        where = spec_id
        result.ok(bool(ID_PATTERN.match(spec_id)), "%s: id %r is not a letter and two digits"
                  % (where, spec_id))
        _text(result, spec, "title", where)
        _text(result, spec, "subject", where)

        family = _text(result, spec, "family", where)
        result.ok(family == spec_id[:1], "%s: family %r is not the first letter of the id" % (where, family))

        path = _text(result, spec, "upstream_path", where)
        name = path.rsplit("/", 1)[-1]
        result.ok(path.startswith("docs/algorithms/") and name.startswith(spec_id + "-")
                  and name.endswith(".md"),
                  "%s: id is not in its upstream_path filename %r" % (where, path))

        impl = _keys(result, spec.get("upstream_implementation"), UPSTREAM_IMPL_KEYS,
                     where + ".upstream_implementation")
        upstream_paths = _list(result, impl, "paths", where + ".upstream_implementation")
        status = impl.get("status")
        _enum(result, status, UPSTREAM_STATUSES, where + ": upstream status")
        _text(result, impl, "basis", where + ".upstream_implementation")
        for path in upstream_paths:
            result.ok(not path.startswith("/") and ".." not in path.split("/"),
                      "%s: upstream path %r must be relative to the checkout" % (where, path))
            if use_reference:
                result.ok(os.path.lexists(os.path.join(reference, path)),
                          "%s: upstream path does not exist in the reference: %s" % (where, path))

        tot = _keys(result, spec.get("totengine"), TOTENGINE_KEYS, where + ".totengine")
        for key in ("modules", "probes_and_tests", "evidence"):
            for path in _list(result, tot, key, where + ".totengine"):
                problem = local_path_problem(repo, path, headings)
                result.ok(problem is None, "%s: totengine %s path %s: %s" % (where, key, path, problem))
                if key == "evidence" and problem is None:
                    result.ok(path.startswith(EVIDENCE_DIR) and (path.endswith(".json") or "#" in path),
                              "%s: evidence %r must be a .json file under %s or a %s heading"
                              % (where, path, EVIDENCE_DIR, EVIDENCE_README))

        issues = tot.get("issues")
        if result.ok(isinstance(issues, list), "%s: issues must be a list" % where):
            for issue in issues:
                result.ok(_is_issue(issue), "%s: issue %r is not a positive integer" % (where, issue))

        reach = tot.get("reach")
        if result.ok(_string_list(reach), "%s: reach must be a list of strings" % where):
            result.ok(bool(reach), "%s: reach is empty (use \"none\")" % where)
            for place in reach:
                _enum(result, place, REACH, where + ": reach")
            result.ok(len(set(reach)) == len(reach), "%s: reach repeats a value" % where)

        implementation = tot.get("implementation")
        _enum(result, implementation, IMPLEMENTATIONS, where + ": implementation")
        _enum(result, tot.get("evidence_quality"), EVIDENCE_QUALITIES, where + ": evidence_quality")
        _enum(result, tot.get("tot_difference"), TOT_DIFFERENCES, where + ": tot_difference")
        _enum(result, tot.get("reuse_potential"), REUSE_POTENTIALS, where + ": reuse_potential")
        for key in ("difference_note", "required_verification", "basis"):
            _text(result, tot, key, where + ".totengine")
        if implementation == "not-applicable":
            result.ok(family in excluded_families,
                      "%s: not-applicable but family %r is not under excluded_families" % (where, family))
        elif family in excluded_families:
            result.ok(False, "%s: family %r is excluded, so the row must be not-applicable"
                      % (where, family))
        # Rules of the classification: what exists and how well it is checked.
        if implementation == "unwired":
            result.ok(reach == ["probe"],
                      "%s: unwired kernels are reached only by their probes, so reach must be [\"probe\"]"
                      % where)
        if implementation in ("missing", "not-applicable"):
            result.ok(reach == ["none"], "%s: a %s row cannot be reached, so reach must be [\"none\"]"
                      % (where, implementation))
        if implementation == "verified":
            result.ok(tot.get("evidence_quality") in ("native-probe", "install-backed-test",
                                                       "staged-replay"),
                      "%s: verified needs a native probe, an install-backed test or a staged replay"
                      % where)

    for spec_id in sorted(set(ids)):
        result.ok(ids.count(spec_id) == 1, "%s: duplicate id (%d rows)" % (spec_id, ids.count(spec_id)))
    for spec_id in wanted:
        result.ok(spec_id in ids, "%s: missing id (expected from %s)" % (spec_id, where_from))
    for spec_id in sorted(set(ids)):
        result.ok(spec_id in wanted, "%s: unexpected id (not in %s)" % (spec_id, where_from))

    ranked = doc.get("ranked_opportunities")
    if not result.ok(isinstance(ranked, list), "ranked_opportunities: must be a list"):
        ranked = []
    ranks = []
    for index, raw in enumerate(ranked):
        where = "ranked_opportunities[%d]" % index
        entry = _keys(result, raw, RANKED_KEYS, where)
        rank = entry.get("rank")
        if result.ok(_is_issue(rank), "%s: rank %r is not a positive integer" % (where, rank)):
            ranks.append(rank)
        _text(result, entry, "benefit", where)
        _enum(result, entry.get("cost"), COSTS, where + ": cost")
        _text(result, entry, "why", where)
        for key in ("ids", "owner_issues"):
            value = entry.get(key)
            if result.ok(isinstance(value, list), "%s: %s must be a list" % (where, key)):
                result.ok(bool(value), "%s: %s is empty" % (where, key))
                result.ok(len(set(map(str, value))) == len(value), "%s: %s repeats a value" % (where, key))
        for spec_id in entry.get("ids") if isinstance(entry.get("ids"), list) else []:
            result.ok(spec_id in ids, "%s: id %r is not a specification row" % (where, spec_id))
        for issue in entry.get("owner_issues") if isinstance(entry.get("owner_issues"), list) else []:
            result.ok(_is_issue(issue), "%s: owner issue %r is not a positive integer" % (where, issue))
    result.ok(sorted(ranks) == list(range(1, len(ranks) + 1)),
              "ranked_opportunities: ranks are not 1..%d without gaps (found %s)"
              % (len(ranks), sorted(ranks)))
    result.ok(MIN_RANKED <= len(ranked) <= MAX_RANKED,
              "ranked_opportunities: %d entries, expected %d to %d" % (len(ranked), MIN_RANKED, MAX_RANKED))

    # The checkout itself.
    if use_reference:
        result.ok(os.path.isfile(os.path.join(reference, UPSTREAM_CATALOGUE)),
                  "reference: %s does not exist in %s" % (UPSTREAM_CATALOGUE, reference))
        result.ok(bool(wanted), "reference: docs/algorithms holds no <ID>-*.md file in %s" % reference)
        head = checkout_revision(reference)
        if head is not None:
            result.ok(head == UPSTREAM_REVISION,
                      "reference: the checkout is at %s, the pin is %s" % (head, UPSTREAM_REVISION))
    return result


# -------------------------------------------------------------- the tool
def resolve_reference(repo, explicit=None, environ=None):
    """(path, source) of the checkout to use; source is explicit, env, default or None."""
    environ = os.environ if environ is None else environ
    if explicit:
        return explicit, "explicit"
    if environ.get(REFERENCE_ENV):
        return environ[REFERENCE_ENV], "env"
    default = os.path.join(os.path.dirname(os.path.abspath(repo)), DEFAULT_REFERENCE_NAME)
    if os.path.isdir(default):
        return default, "default"
    return None, None


def run(repo, explicit_reference=None, environ=None):
    """Check the repository's crosswalk. Returns (Result, path of the JSON file)."""
    path = os.path.join(repo, CROSSWALK)
    result = Result()
    try:
        doc = load_crosswalk(path)
    except (OSError, ValueError) as error:
        result.ok(False, "%s: cannot be read: %s" % (CROSSWALK, error))
        return result, path
    candidate, source = resolve_reference(repo, explicit_reference, environ)
    reference = None
    if candidate is not None:
        if os.path.isfile(os.path.join(candidate, UPSTREAM_CATALOGUE)):
            reference = candidate
        elif source in ("explicit", "env"):
            result.ok(False, "reference: %s is not a Cleanroom checkout (%s is missing)"
                      % (candidate, UPSTREAM_CATALOGUE))
    if reference is None:
        result.skipped.append("upstream path checks: no Cleanroom checkout (pass --reference DIR or "
                              "set %s)" % REFERENCE_ENV)
    try:
        found = check_document(doc, repo, reference)
    except (TypeError, AttributeError, KeyError, IndexError) as error:
        result.ok(False, "the document is malformed: %s: %s" % (type(error).__name__, error))
        return result, path
    result.checks += found.checks
    result.specifications = found.specifications
    result.failures.extend(found.failures)
    return result, path


def main(argv=None):
    parser = argparse.ArgumentParser(description="Check the OpenCiv2 Cleanroom crosswalk.")
    parser.add_argument("--reference", metavar="DIR", help="the Cleanroom checkout to check against")
    parser.add_argument("--json", action="store_true", help="print the result as one JSON object")
    args = parser.parse_args(argv)
    repo = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    try:
        result, _path = run(repo, args.reference)
    except (TypeError, AttributeError, KeyError, IndexError) as error:
        if args.json:
            print(json.dumps({"ok": False, "failures": ["the document is malformed: %s" % error],
                              "checks": 0, "specifications": 0, "skipped": [], "summary": "FAILED"},
                             sort_keys=True))
        else:
            print("FAIL the document is malformed: %s" % error)
        return 1
    report = {
        "ok": result.passed,
        "crosswalk": CROSSWALK,
        "specifications": result.specifications,
        "checks": result.checks,
        "failures": result.failures,
        "skipped": result.skipped,
        "summary": result.summary(),
    }
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        for failure in result.failures:
            print("FAIL " + failure)
        for line in result.skipped:
            print("skipped " + line)
        print(result.summary())
    return 0 if result.passed else 1


if __name__ == "__main__":
    sys.exit(main())
