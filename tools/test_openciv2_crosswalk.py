#!/usr/bin/env python3
"""Tests of tools/openciv2_crosswalk_check.py (issue #777, C1).

Run from the repository root:

    python3 -m unittest discover -s tools -p 'test_openciv2_crosswalk.py'

The committed crosswalk is checked in offline mode (no Cleanroom checkout),
and every rule of the checker is exercised by a negative case built in memory
or in a temporary directory. Only the Python standard library is used, and git
is only asked, read-only, for this repository's own HEAD.
"""

import copy
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import openciv2_crosswalk_check as cc  # noqa: E402

REPO = os.path.dirname(HERE)
SCRIPT = os.path.join(HERE, "openciv2_crosswalk_check.py")
PIN = cc.UPSTREAM_REVISION
# A name no machine has beside the repository, to force the offline path.
NO_DEFAULT = "__no_cleanroom_checkout_in_this_test__"


def committed():
    return cc.load_crosswalk(os.path.join(REPO, cc.CROSSWALK))


def failures_of(doc, reference=None, repo=REPO):
    return cc.check_document(doc, repo, reference).failures


def row_of(doc, spec_id):
    for row in doc["specifications"]:
        if row["id"] == spec_id:
            return row
    raise KeyError(spec_id)


def plain_environment():
    """The process environment without the reference variable."""
    env = dict(os.environ)
    env.pop(cc.REFERENCE_ENV, None)
    return env


def make_row(spec_id, title="Title", upstream="src/A.cs"):
    """A valid row whose paths exist in the temporary repository of make_tree()."""
    return {
        "id": spec_id,
        "title": title,
        "upstream_path": "docs/algorithms/%s-subject.md" % spec_id,
        "subject": "one line",
        "family": spec_id[:1],
        "upstream_implementation": {"paths": [upstream], "status": "partial", "basis": "seen"},
        "totengine": {
            "modules": ["crates/engine/src/a.rs"],
            "probes_and_tests": ["tools/a_check.py"],
            "evidence": ["docs/evidence/a.json", "docs/evidence/README.md#Heading one"],
            "issues": [16],
            "reach": ["headless"],
            "implementation": "verified",
            "evidence_quality": "native-probe",
            "tot_difference": "unknown",
            "difference_note": "not compared",
            "reuse_potential": "low",
            "required_verification": "a probe",
            "basis": "looked at the module",
        },
    }


def make_document(rows, excluded=()):
    families = sorted({row["family"] for row in excluded})
    return {
        "schema": cc.SCHEMA,
        "upstream": {
            "repository": cc.UPSTREAM_REPOSITORY,
            "revision": PIN,
            "catalogue": cc.UPSTREAM_CATALOGUE,
            "specification_count": len(rows),
        },
        "target": "a target",
        "note": "what a row claims",
        "specifications": rows,
        "excluded_families": [{"family": family, "reason": "out of scope"} for family in families],
        "ranked_opportunities": [
            {"rank": number, "ids": [rows[0]["id"]], "benefit": "a gain", "cost": "low",
             "owner_issues": [16], "why": "a reason"}
            for number in range(1, cc.MIN_RANKED + 1)
        ],
    }


def write_crosswalk(repo, doc):
    path = os.path.join(repo, cc.CROSSWALK)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(doc, handle)
    return path


def make_tree(root, ids):
    """A small repository and a small checkout with the given spec IDs."""
    repo = os.path.join(root, "repo")
    reference = os.path.join(root, "reference")
    paths = [
        os.path.join(repo, "docs", "evidence", "README.md"),
        os.path.join(repo, "docs", "evidence", "a.json"),
        os.path.join(repo, "crates", "engine", "src", "a.rs"),
        os.path.join(repo, "tools", "a_check.py"),
        os.path.join(reference, "docs", "algorithms", "README.md"),
        os.path.join(reference, "src", "A.cs"),
    ]
    for spec_id in ids:
        paths.append(os.path.join(reference, "docs", "algorithms", "%s-subject.md" % spec_id))
    for path in paths:
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write("## Heading one\n### Heading two\n" if path.endswith("README.md") else "x\n")
    return repo, reference


class CommittedCrosswalk(unittest.TestCase):
    """The real file, in offline mode."""

    @classmethod
    def setUpClass(cls):
        cls.doc = committed()

    def test_passes_without_any_checkout(self):
        with mock.patch.object(cc, "DEFAULT_REFERENCE_NAME", NO_DEFAULT):
            result, path = cc.run(REPO, None, {})
        self.assertEqual(result.failures, [])
        self.assertEqual(result.specifications, 65)
        self.assertEqual(len(result.skipped), 1)
        self.assertEqual(path, os.path.join(REPO, cc.CROSSWALK))
        self.assertEqual(result.summary(), "ok 65 specifications, %d checks" % result.checks)

    def test_the_embedded_id_list_is_the_catalogue(self):
        self.assertEqual(len(cc.EXPECTED_IDS), 65)
        self.assertEqual(len(set(cc.EXPECTED_IDS)), 65)
        self.assertEqual(cc.EXPECTED_IDS, sorted(cc.EXPECTED_IDS))
        self.assertTrue(all(cc.ID_PATTERN.match(spec) for spec in cc.EXPECTED_IDS))
        self.assertEqual(sorted(row["id"] for row in self.doc["specifications"]), cc.EXPECTED_IDS)

    def test_every_family_letter_has_rows(self):
        letters = {row["id"][:1] for row in self.doc["specifications"]}
        self.assertEqual(letters, set(cc.FAMILIES))

    def test_command_passes_offline(self):
        done = subprocess.run([sys.executable, SCRIPT], cwd=REPO, env=plain_environment(),
                              capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("ok 65 specifications, ", done.stdout)
        self.assertNotIn("FAIL", done.stdout)
        default = os.path.join(os.path.dirname(REPO), "openciv2-cleanroom")
        self.assertEqual("skipped" in done.stdout, not os.path.isdir(default))

    def test_command_prints_json(self):
        done = subprocess.run([sys.executable, SCRIPT, "--json"], cwd=REPO,
                              env=plain_environment(), capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        report = json.loads(done.stdout)
        self.assertIs(report["ok"], True)
        self.assertEqual(report["specifications"], 65)
        self.assertEqual(report["failures"], [])
        self.assertTrue(report["summary"].startswith("ok 65 specifications, "))


class NegativeCasesInMemory(unittest.TestCase):
    """Each rule of the checker fails for the document that breaks it."""

    def setUp(self):
        self.doc = committed()

    def assertFails(self, *needles):
        failures = failures_of(self.doc)
        for needle in needles:
            self.assertTrue(any(needle in failure for failure in failures),
                            "%r not in %r" % (needle, failures))
        return failures

    def assertOnlyFailure(self, needle):
        failures = self.assertFails(needle)
        self.assertEqual(len(failures), 1, failures)

    def test_duplicate_id(self):
        self.doc["specifications"].append(copy.deepcopy(self.doc["specifications"][0]))
        self.doc["upstream"]["specification_count"] = 66
        self.assertOnlyFailure("duplicate id")

    def test_missing_id(self):
        self.assertEqual(row_of(self.doc, "F02")["id"], "F02")  # in no ranked entry
        self.doc["specifications"] = [row for row in self.doc["specifications"] if row["id"] != "F02"]
        self.doc["upstream"]["specification_count"] = 64
        self.assertOnlyFailure("F02: missing id")

    def test_unexpected_id(self):
        row = row_of(self.doc, "C06")
        row["id"] = "Z99"
        row["upstream_path"] = "docs/algorithms/Z99-other.md"
        self.assertFails("Z99: unexpected id", "C06: missing id")

    def test_count_that_disagrees_with_the_rows(self):
        self.doc["upstream"]["specification_count"] = 64
        self.assertOnlyFailure("specification_count: 64 is not the 65 rows")

    def test_wrong_schema(self):
        self.doc["schema"] = "totengine-openciv2-crosswalk/2"
        self.assertFails("schema: 'totengine-openciv2-crosswalk/2' is not")

    def test_wrong_pin(self):
        self.doc["upstream"]["revision"] = "0" * 40
        self.assertOnlyFailure("upstream revision: '%s' is not the pin" % ("0" * 40))

    def test_id_not_in_its_filename(self):
        row_of(self.doc, "C06")["upstream_path"] = "docs/algorithms/other-city.md"
        self.assertOnlyFailure("C06: id is not in its upstream_path filename")

    def test_nonexistent_local_paths(self):
        tot = row_of(self.doc, "U03")["totengine"]
        tot["modules"].append("crates/engine/src/no_such_file.rs")
        tot["probes_and_tests"].append("tools/no_such_check.py")
        tot["evidence"].append("docs/evidence/no-such-evidence.json")
        failures = self.assertFails("modules path crates/engine/src/no_such_file.rs: does not exist",
                                    "probes_and_tests path tools/no_such_check.py: does not exist",
                                    "evidence path docs/evidence/no-such-evidence.json: does not exist")
        self.assertEqual(len(failures), 3, failures)

    def test_broken_readme_anchor(self):
        row_of(self.doc, "U03")["totengine"]["evidence"].append(
            "docs/evidence/README.md#No Such Heading")
        self.assertOnlyFailure("starts with '## ' or '### ' followed by 'No Such Heading'")

    def test_anchor_on_another_file(self):
        row_of(self.doc, "U03")["totengine"]["evidence"].append("docs/plan.md#Scope")
        self.assertFails("a '#' anchor is allowed only after docs/evidence/README.md")

    def test_path_outside_the_repository(self):
        row_of(self.doc, "U03")["totengine"]["modules"].append("../other/crates/x.rs")
        self.assertFails("must be a relative path inside the repository")

    def test_bad_vocabulary_values(self):
        tot = row_of(self.doc, "C06")["totengine"]
        tot["implementation"] = "complete"
        tot["evidence_quality"] = "great"
        tot["tot_difference"] = "same"
        tot["reuse_potential"] = "huge"
        tot["reach"] = ["phone"]
        row_of(self.doc, "C06")["upstream_implementation"]["status"] = "done"
        self.assertFails("implementation: 'complete' is not one of",
                         "evidence_quality: 'great' is not one of",
                         "tot_difference: 'same' is not one of",
                         "reuse_potential: 'huge' is not one of",
                         "reach: 'phone' is not one of",
                         "upstream status: 'done' is not one of")

    def test_empty_text_fields(self):
        tot = row_of(self.doc, "C06")["totengine"]
        tot["basis"] = "  "
        tot["difference_note"] = ""
        row_of(self.doc, "C06")["upstream_implementation"]["basis"] = ""
        self.assertFails("C06.totengine: basis is empty",
                         "C06.totengine: difference_note is empty",
                         "C06.upstream_implementation: basis is empty")

    def test_issue_that_is_not_an_integer(self):
        tot = row_of(self.doc, "C06")["totengine"]
        tot["issues"] = ["97", True, -3, 0]
        self.assertFails("issue '97' is not a positive integer",
                         "issue True is not a positive integer",
                         "issue -3 is not a positive integer",
                         "issue 0 is not a positive integer")

    def test_a_percentage_anywhere(self):
        self.doc["note"] = "C06 is 42% done"
        self.assertOnlyFailure("no percentage is allowed anywhere; found one in 'C06 is 42% done'")

    def test_broken_rank_sequence(self):
        ranked = self.doc["ranked_opportunities"]
        self.assertEqual([entry["rank"] for entry in ranked], list(range(1, len(ranked) + 1)))
        for entry in ranked[2:]:
            entry["rank"] += 1
        self.assertOnlyFailure("ranks are not 1..%d without gaps" % len(ranked))

    def test_rank_given_twice(self):
        ranked = self.doc["ranked_opportunities"]
        ranked[1]["rank"] = 1
        self.assertFails("ranks are not 1..%d without gaps" % len(ranked))

    def test_too_few_ranked_entries(self):
        # Eight entries are still allowed; seven are not.
        del self.doc["ranked_opportunities"][8:]
        self.assertEqual(failures_of(self.doc), [])
        del self.doc["ranked_opportunities"][7:]
        self.assertOnlyFailure("ranked_opportunities: 7 entries, expected 8 to 12")
        self.doc = committed()
        extra = copy.deepcopy(self.doc["ranked_opportunities"][-1])
        extra["rank"] = 13
        self.doc["ranked_opportunities"].append(extra)
        self.assertOnlyFailure("ranked_opportunities: 13 entries, expected 8 to 12")

    def test_empty_path(self):
        row_of(self.doc, "U03")["totengine"]["modules"].append("")
        self.assertOnlyFailure("modules path : is empty")

    def test_ranked_entry_with_an_unknown_id(self):
        self.doc["ranked_opportunities"][0]["ids"].append("Z99")
        self.assertOnlyFailure("id 'Z99' is not a specification row")

    def test_ranked_entry_with_an_empty_list(self):
        self.doc["ranked_opportunities"][0]["owner_issues"] = []
        self.assertOnlyFailure("owner_issues is empty")

    def test_ranked_cost_vocabulary(self):
        self.doc["ranked_opportunities"][0]["cost"] = "small"
        self.assertOnlyFailure("cost: 'small' is not one of low, medium, high")

    def test_missing_and_unknown_keys(self):
        del row_of(self.doc, "C06")["totengine"]["reach"]
        row_of(self.doc, "C06")["extra"] = 1
        self.assertFails("C06.totengine: key 'reach' is missing",
                         "key 'extra' is not in the schema")

    def test_unknown_top_level_key(self):
        self.doc["matrix"] = {}
        self.assertOnlyFailure("document: key 'matrix' is not in the schema")

    def test_reach_must_follow_the_classification(self):
        row_of(self.doc, "A04")["totengine"]["reach"] = ["desktop", "browser", "headless"]
        row_of(self.doc, "P09")["totengine"]["reach"] = ["headless"]
        row_of(self.doc, "C02")["totengine"]["evidence_quality"] = "static-reading"
        self.assertFails("A04: unwired kernels are reached only by their probes",
                         "P09: a missing row cannot be reached",
                         "C02: verified needs a native probe")

    def test_not_applicable_needs_an_excluded_family(self):
        row_of(self.doc, "C06").update(implementation="not-applicable")
        row_of(self.doc, "C06")["totengine"]["implementation"] = "not-applicable"
        row_of(self.doc, "C06")["totengine"]["reach"] = ["none"]
        self.assertFails("C06: not-applicable but family 'C' is not under excluded_families")
        del self.doc["excluded_families"][0]
        self.assertFails("N01: not-applicable but family 'N' is not under excluded_families")

    def test_malformed_documents_do_not_crash(self):
        for broken in ([], None, "text", {"schema": 1}, {"schema": cc.SCHEMA, "specifications": [1]},
                       {"schema": cc.SCHEMA, "specifications": [{"id": "A01", "totengine": 3}]}):
            with self.subTest(broken=broken):
                result = cc.check_document(broken, REPO, None)
                self.assertTrue(result.failures)
        with mock.patch.object(cc, "DEFAULT_REFERENCE_NAME", NO_DEFAULT):
            result, _ = cc.run(REPO, None, {})
        self.assertTrue(result.passed)


class WithACheckout(unittest.TestCase):
    """The upstream checks, on a small tree in a temporary directory."""

    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="openciv2-crosswalk-test-")
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def document(self, ids, excluded=()):
        return make_document([make_row(spec_id) for spec_id in ids], excluded)

    def test_a_good_document_passes_with_the_checkout(self):
        repo, reference = make_tree(self.tmp, ["A01", "C06"])
        result = cc.check_document(self.document(["A01", "C06"]), repo, reference)
        self.assertEqual(result.failures, [])
        self.assertEqual(result.specifications, 2)

    def test_the_ids_come_from_the_checkout(self):
        repo, reference = make_tree(self.tmp, ["A01", "C06", "W05"])
        doc = self.document(["A01", "C06", "A02"])
        self.assertEqual(failures_of(doc, reference, repo), [
            "W05: missing id (expected from docs/algorithms/*.md in the reference)",
            "A02: unexpected id (not in docs/algorithms/*.md in the reference)",
        ])

    def test_upstream_path_must_exist(self):
        repo, reference = make_tree(self.tmp, ["A01"])
        row = make_row("A01", upstream="src/OpenCiv2.Core/Missing.cs")
        self.assertEqual(failures_of(make_document([row]), reference, repo),
                         ["A01: upstream path does not exist in the reference: "
                          "src/OpenCiv2.Core/Missing.cs"])

    def test_the_checkout_must_be_at_the_pin(self):
        # Only git's own read-only query is used; no repository is created here.
        repo, reference = make_tree(self.tmp, ["A01"])
        doc = self.document(["A01"])
        # A plain directory is not a checkout: nothing to compare, no failure.
        self.assertIsNone(cc.checkout_revision(reference))
        self.assertEqual(cc.checkout_revision(self.tmp), None)
        self.assertEqual(cc.checkout_revision(os.path.join(self.tmp, "no-such-dir")), None)
        self.assertEqual(failures_of(doc, reference, repo), [])
        # A checkout whose HEAD is not the pin is reported with both revisions.
        other = "0" * 40
        with mock.patch.object(cc, "checkout_revision", return_value=other):
            self.assertEqual(failures_of(doc, reference, repo),
                             ["reference: the checkout is at %s, the pin is %s" % (other, PIN)])
        # The checkout is asked without taking Git's optional locks.
        calls = []

        def run(*args, **kwargs):
            calls.append(args[0])
            raise OSError("no git here")

        with mock.patch.object(cc.subprocess, "run", run):
            self.assertIsNone(cc.checkout_revision(reference))
        self.assertEqual(calls, [])
        os.makedirs(os.path.join(reference, ".git"))
        with mock.patch.object(cc.subprocess, "run", run):
            self.assertIsNone(cc.checkout_revision(reference))
        self.assertEqual(calls, [["git", "--no-optional-locks", "-C", reference, "rev-parse", "HEAD"]])
        # This repository is a real checkout at some other revision (read-only query).
        head = cc.checkout_revision(REPO)
        if head is not None:
            self.assertRegex(head, r"^[0-9a-f]{40}$")
            self.assertNotEqual(head, PIN)

    def test_revision_is_checked_against_the_pin_with_a_checkout(self):
        doc = self.document(["A01"])
        # Offline the same rule is exercised by NegativeCasesInMemory.test_wrong_pin.
        repo, reference = make_tree(self.tmp, ["A01"])
        doc["upstream"]["revision"] = "f" * 40
        self.assertEqual(failures_of(doc, reference, repo),
                         ["upstream revision: '%s' is not the pin '%s'" % ("f" * 40, PIN)])

    def test_checkout_without_a_catalogue(self):
        repo, _ = make_tree(self.tmp, cc.EXPECTED_IDS)
        empty = os.path.join(self.tmp, "not-a-checkout")
        os.makedirs(empty)
        write_crosswalk(repo, self.document(cc.EXPECTED_IDS))
        result, _ = cc.run(repo, explicit_reference=empty, environ={})
        self.assertFalse(result.passed)
        self.assertIn("reference: %s is not a Cleanroom checkout (%s is missing)"
                      % (empty, cc.UPSTREAM_CATALOGUE), result.failures)
        # The same directory named by the variable is refused the same way.
        result, _ = cc.run(repo, None, {cc.REFERENCE_ENV: empty})
        self.assertFalse(result.passed)
        self.assertTrue(any("is not a Cleanroom checkout" in failure for failure in result.failures))
        # With no checkout anywhere the same file passes and says so.
        result, _ = cc.run(repo, None, {})
        self.assertEqual(result.failures, [])
        self.assertEqual(len(result.skipped), 1)
        self.assertTrue(result.summary().startswith("ok 65 specifications, "))

    def test_where_the_checkout_comes_from(self):
        self.assertEqual(cc.resolve_reference(REPO, "/x", {cc.REFERENCE_ENV: "/y"}), ("/x", "explicit"))
        self.assertEqual(cc.resolve_reference(REPO, None, {cc.REFERENCE_ENV: "/y"}), ("/y", "env"))
        with mock.patch.object(cc, "DEFAULT_REFERENCE_NAME", NO_DEFAULT):
            self.assertEqual(cc.resolve_reference(REPO, None, {}), (None, None))
            result, _ = cc.run(REPO, None, {})
        self.assertEqual(result.failures, [])
        self.assertEqual(len(result.skipped), 1)
        self.assertIn("upstream path checks", result.skipped[0])
        # A directory of that name without the catalogue is not used, and nothing fails.
        os.makedirs(os.path.join(self.tmp, "openciv2-cleanroom"))
        with mock.patch.object(cc, "DEFAULT_REFERENCE_NAME", "openciv2-cleanroom"), \
                mock.patch.object(cc.os.path, "abspath", lambda path: path), \
                mock.patch.object(cc.os.path, "dirname", lambda path: self.tmp), \
                mock.patch.object(cc.os.path, "isdir", lambda path: True):
            self.assertEqual(cc.resolve_reference(os.path.join(self.tmp, "repo"), None, {}),
                             (os.path.join(self.tmp, "openciv2-cleanroom"), "default"))

    def test_readme_headings_and_anchor_rules(self):
        repo, _ = make_tree(self.tmp, ["A01"])
        self.assertEqual(cc.readme_headings(repo), {"Heading one", "Heading two"})
        self.assertEqual(cc.readme_headings(self.tmp), set())
        good = "docs/evidence/README.md#Heading two"
        self.assertIsNone(cc.local_path_problem(repo, good, cc.readme_headings(repo)))
        problem = cc.local_path_problem(repo, "docs/evidence/README.md#Heading three", {"Heading one"})
        self.assertIn("no line in docs/evidence/README.md starts with", problem)
        self.assertEqual(cc.local_path_problem(repo, "docs/evidence/a.json", set()), None)
        self.assertEqual(cc.local_path_problem(repo, "docs/evidence/b.json", set()), "does not exist")

    def test_crosswalk_that_cannot_be_read(self):
        result, _ = cc.run(self.tmp, None, {})
        self.assertEqual(len(result.failures), 1)
        self.assertIn("cannot be read", result.failures[0])
        self.assertFalse(result.passed)
        self.assertTrue(result.summary().startswith("FAILED 0 specifications"))


if __name__ == "__main__":
    unittest.main()
