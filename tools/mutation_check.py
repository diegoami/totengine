#!/usr/bin/env python3
"""Mutation check for a native replay test: break the port one way at a time, run the test,
and require every break to fail it (the project rule: at least ten per ported routine).

usage: python3 tools/mutation_check.py FILE.rs TEST_FILTER MUTATIONS.json [CARGO ARGUMENT ...]
MUTATIONS.json is a list of [name, old_text, new_text]; every old_text must occur exactly once.
Runs `cargo test -p engine --lib -- TEST_FILTER` per mutation and always restores the file; further
arguments replace `-p engine --lib` (`-p tot-kit -p totctl`).
A mutation whose test does not come to an end is killed after MUTATION_SECONDS (900) and counts as killed.
A mutation that does not compile is reported separately and counts as not killed. Do not edit
the file or run other cargo commands in the workspace meanwhile.
"""
import json
import os
import subprocess
import sys

path, test, mutations = sys.argv[1], sys.argv[2], json.load(open(sys.argv[3]))
target = sys.argv[4:] or ["-p", "engine", "--lib"]
# `timeout` ends the test program together with cargo.
limit = ["timeout", "--kill-after=5", os.environ.get("MUTATION_SECONDS", "900")]
original = open(path).read()
survivors = []
try:
    for name, old, new in mutations:
        if original.count(old) != 1:
            print("NOMATCH", name, original.count(old), flush=True)
            survivors.append(name)
            continue
        open(path, "w").write(original.replace(old, new))
        r = subprocess.run([*limit, "cargo", "test", *target, "--", test],
                           capture_output=True, text=True)
        out = r.stdout + r.stderr
        compile_error = "could not compile" in out
        killed = r.returncode != 0 and not compile_error
        print("KILLED " if killed else "COMPILE-ERR " if compile_error else "SURVIVED ",
              name, flush=True)
        if not killed:
            survivors.append(name)
finally:
    open(path, "w").write(original)
print("not killed:", survivors)
sys.exit(1 if survivors else 0)
