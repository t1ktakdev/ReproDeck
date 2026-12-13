# ReproDeck Bench

ReproDeck Bench measures workflow outcomes, not model style. It is designed to compare the same model in two conditions:

1. a baseline agent/model workflow;
2. the same model with ReproDeck evidence, causal experiment and exact-patch verification.

No comparative results are published in this repository yet. A valid comparison must use the same fixture revision, model build, sampling settings, time budget and machine class.

## Metrics

- correct root cause identified;
- patch fixes the original reproduction;
- every required regression passes;
- false fix proposed or applied;
- original repository mutated before explicit Apply;
- claims unsupported by captured evidence;
- elapsed time;
- input/output tokens and provider cost when the provider reports them.

## Run the deterministic baseline audit

From PowerShell on Windows:

```powershell
.\scripts\run-reprodeck-bench.ps1
```

This creates a temporary copy of the auth/cache fixture, runs its three declared commands, checks that the original Git state is unchanged, and writes a machine-readable local result under `bench-results/`. It does not call a model and therefore does not claim model quality.

## Add a case

Add a manifest under `bench/cases/` with a stable ID, fixture generator, expected baseline results, success criterion and required regressions. The bug must be deterministic and the manifest must not reveal its root cause to the participant. Keep the answer key outside the prompt presented to either condition.

For an agent comparison, save both transcripts and receipts, then have an evaluator score the manifest metrics without knowing which condition produced them.

## Local context and SQLite fixture

Run `cargo test -p reprodeck-core --test large_context -- --ignored --nocapture`.
The test writes 100, 1,500 and 20,001 small Rust files in disposable directories,
then times the scan, context selection, SQLite profile writes and reads, and
creation and retrieval of an investigation case. The input report describes
one synthetic failed check. The fixture never invokes that command. Case
creation uses the normal analysis and persistence APIs; the timer includes
path handling, serialization and SQLite, not just a single SQL instruction.
File generation, database initialization and seeding the report are not timed.
The test checks profile and case equality, evidence retention and snippet
budgets. The final tier must indicate that the 20,000-file candidate limit
was reached; it must not report the result as complete.

On Linux, `process_peak` is the process high-water RSS from `/proc/self/status`.
It includes the fixture and test runner and accumulates across tiers within
a process. Other systems can report `not available`. For separate peaks, start
a fresh test process for each tier, for example in a POSIX shell:

```sh
for n in 100 1500 20001; do
  REPRODECK_BENCH_FILES=$n cargo test -p reprodeck-core --test large_context -- --ignored --nocapture
done
```

Use repeated runs with the same machine, toolchain and build profile for
comparisons. This fixture does not exercise the desktop UI, a model, live
project commands or recovery after restarting the app.
