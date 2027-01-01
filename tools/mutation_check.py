#!/usr/bin/env python3
"""Mutation check for a native replay test: break the port one way at a time, run the test,
and require every break to fail it (the project rule: at least ten per ported routine).

usage: python3 tools/mutation_check.py FILE.rs TEST_FILTER MUTATIONS.json [CARGO ARGUMENT ...]
MUTATIONS.json is a list of [name, old_text, new_text]; every old_text must occur exactly once.
Runs `cargo test -p engine --lib -- TEST_FILTER` per mutation and always restores the file; further
arguments replace `-p engine --lib` (`-p tot-kit -p totctl`).
KILLED names the tests that failed. A test that has not come to an end after MUTATION_SECONDS (900; the build
does not count) is stopped and the mutation is TIMED-OUT: that is no kill, for a slow machine looks the same.
Nor is a mutation that does not compile, one whose text is not found, or one that no test has run against.
Do not edit the file or run other cargo commands in the workspace meanwhile.
"""
import json
import os
import re
import subprocess
import sys

path, test, mutations = sys.argv[1], sys.argv[2], json.load(open(sys.argv[3]))
target = sys.argv[4:] or ["-p", "engine", "--lib"]
# `timeout` ends the test program together with cargo, and says so with 124, or 137 if it had to be forced.
seconds = os.environ.get("MUTATION_SECONDS", "900")
limit = ["timeout", "--kill-after=5", seconds]
original = open(path).read()
survivors = []


def judged():
    """What became of the mutation that stands in the file, and what shows it."""
    build = subprocess.run(["cargo", "test", *target, "--no-run"], capture_output=True, text=True)
    if build.returncode:
        return "COMPILE-ERR", next(iter(re.findall(r"^error.*", build.stderr, re.M)), "")
    r = subprocess.run([*limit, "cargo", "test", *target, "--", test], capture_output=True, text=True)
    failed = re.findall(r"^test (\S+) \.\.\. FAILED", r.stdout, re.M)
    if failed:
        return "KILLED", ", ".join(f.split("::")[-1] for f in failed)
    if r.returncode in (124, 137):
        return "TIMED-OUT", f"no end after {seconds} s"
    if r.returncode:  # a test program that fell over without a word
        return "KILLED", f"the test program ended with {r.returncode}"
    if not re.search(r"^test result: ok\. [1-9]", r.stdout, re.M):
        return "NO-TEST", f"nothing is called {test}"
    return "SURVIVED", ""


try:
    for name, old, new in mutations:
        if original.count(old) != 1:
            print("NOMATCH", name, original.count(old), flush=True)
            survivors.append(name)
            continue
        open(path, "w").write(original.replace(old, new))
        word, shown = judged()
        print(word, name, *(["|", shown] if shown else []), flush=True)
        if word != "KILLED":
            survivors.append(name)
finally:
    open(path, "w").write(original)
print("not killed:", survivors)
sys.exit(1 if survivors else 0)
