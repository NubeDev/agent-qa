# Tiers: quick, full, deep

Three levels of checking, so an idea can be proved fast and hardened later without anyone having to
remember which is which.

| | quick | full | deep |
|---|---|---|---|
| Runs | every PR, before it is opened and again by the checker | before a merge that touches a risky path; before a milestone | nightly; at a milestone |
| Budget | under 5 minutes | under 30 minutes | hours |
| Question it answers | Did I break anyone else? | Does the feature work? | Is anything rotting? |
| Typical steps | format, lints, type check, unit tests of the packages touched, one smoke walk of the screen | the whole test suite, the whole screen suite, every use case | long stateful runs, scale and soak, compatibility replays, the agent walk |

The budgets are targets. A tier that outgrows its budget has steps moved up a tier, never dropped.

Each tier includes the ones below it: **full** runs quick's steps first.

## Who picks the tier

The changed paths do. `tiers.toml` holds rules:

```toml
[[rules]]
paths = ["crates/auth/*", "crates/roles/*"]
min = "full"
why = "sign-in and roles"
```

`bin/check` reads the paths that differ from the base branch, takes the highest `min` of the rules
that match, and that is the **minimum tier**. With no flag it runs the minimum. Asked for more, it
runs more. Asked for less, it refuses and says which path and which rule.

So the agent's choice is only ever "the minimum, or higher".

## What always needs full

Whatever the label says:

- sign-in, sessions, roles, grants, approvals;
- the code every write goes through (commit, undo, the audit record);
- anything that changes a format another build or another machine reads: the wire, files on disk,
  the database schema;
- the check tooling itself (`tiers.toml`, the lint configs, the test harness).

A change inside one screen, a doc, or a new feature behind a flag can stay **quick**.

## A spike

For proving an idea.

1. Label the PR `spike`. Run `bin/check` (quick, or whatever the paths demand).
2. The PR body carries the runner's last line and its **Not run** list:

   ```
   check: quick green on 3f9c2ab (minimum quick; not run: full, deep)
   ```

3. On merge, a *harden* issue is filed from `bin/check --harden-body` (template:
   [`templates/issue-harden.md`](../templates/issue-harden.md)). It lists the steps not run, and what
   the layers ask of a finished feature: a use case, a stateful operation for any new write, no new
   allow-list entries.
4. A harden issue is closed by a PR on which **full** is green.
5. A milestone is not signed off while a harden issue is open.

A spike never lowers the minimum tier. A spike that touches a "what always needs full" path runs
full. If that is too slow for the idea, put the idea behind a flag that is off by default, so the
risky path is not changed until the idea is kept.

## The gate

A green counts only if all of these hold:

1. it ran on the commit being merged, with a clean tree (`bin/check --clean`);
2. it was run by something other than the author: hosted CI, or a checker session;
3. the tier was at least the minimum for that commit's paths;
4. the output shows each step ran, not just an exit code. A step that could not run is a failure,
   not a skip.

Where there is no hosted CI, the checker is a second agent session with its own checkout of the
PR's head. It runs `bin/check --clean`, reads the diff, and answers `green <sha>` or
`red <sha>: <what>`. Whoever merges does so only on `green` for that sha.

## Keeping quick quick

- Run tests only for the packages that changed (`{packages}` in a step's command).
- One smoke spec for the screen: sign in, open every page, fail on a console error. Not the full suite.
- No Docker build, no database from nothing. If a step needs one, it belongs in **full**.
- Flaky tests are fixed or moved out the day they flake. A quick tier that fails at random gets ignored.
