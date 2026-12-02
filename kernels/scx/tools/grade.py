#!/usr/bin/env python3
"""Quick local grade of the scx runner, without the harness: runs each case the runner has (or
those whose id starts with a prefix given), without OUT.step, and compares the runner's own volume
and area with the case's expected ones (to the case's tolerance, else 1e-6).

    python3 kernels/scx/tools/grade.py [PREFIX ...]

Run from the repository root after `cargo +1.100.0 build --release --manifest-path
kernels/scx/Cargo.toml`. The harness (harness/run.py --kernel scx) is the real grade: it reads
the STEP file instead."""
import json, os, subprocess, sys, tempfile, tomllib

BIN = os.environ.get("SCX_RUNNER", "kernels/scx/target/release/brep-bench-scx")


def expected(case):
    text = open(f"cases/{case}.md").read()
    return tomllib.loads(text.split("+++")[1])


def main():
    prefixes = sys.argv[1:] or [""]
    ids = subprocess.run([BIN, "--list"], capture_output=True, text=True, check=True).stdout.split()
    ids = [i for i in ids if any(i.startswith(p) for p in prefixes)]
    tally = {}
    with tempfile.TemporaryDirectory() as tmp:
        for case in ids:
            exp = expected(case)
            tol = exp.get("tolerance", 1e-6)
            try:
                p = subprocess.run([BIN, case, f"{tmp}/o.stl"], capture_output=True, text=True,
                                   timeout=float(os.environ.get("TIMEOUT", 60)))
                lines = p.stdout.strip().splitlines()
                reply = json.loads(lines[-1]) if p.returncode == 0 and lines else None
            except subprocess.TimeoutExpired:
                reply, p = None, None
            if p is None:
                verdict, why = "timeout", ""
            elif reply is None:
                verdict, why = "crashed", (p.stderr.strip().splitlines() or ["?"])[-1][:200]
            elif reply["status"] == "refused":
                verdict, why = "refused", reply.get("reason", "")[:200]
            else:
                bad = []
                for k in ("volume", "area"):
                    want, got = exp[k]["value"], reply.get(k)
                    if got is None or abs(got - want) > tol * max(abs(want), 1e-12):
                        bad.append(f"{k} {got} != {want}")
                verdict, why = ("pass", "") if not bad else ("wrong", "; ".join(bad))
            tally[verdict] = tally.get(verdict, 0) + 1
            print(f"{verdict:8} {case:60} {why}", flush=True)
    print(tally)


main()
