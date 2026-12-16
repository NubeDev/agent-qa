# agent-qa

A way to set up a repository so that coding agents find the bugs before a user does, and so that
each bug found once can never come back.

It is five layers, cheapest first, and three check tiers that decide how much runs before a merge.

| Layer | What it is | Catches | Page |
|---|---|---|---|
| 1. A gate | One command, run on the commit being merged, by something other than the author | A red main branch; tests that exist but never ran | [docs/TIERS.md](docs/TIERS.md) |
| 2. Lints and types | Rules the build enforces: banned calls, one helper per concern, a client generated from the server | Whole classes of bug, at the moment they are typed | [docs/LINTS.md](docs/LINTS.md) |
| 3. Stateful tests | Random sequences of add, rename, edit, delete, undo, as each role, against a small model | Orderings nobody thought to write a test for; permission holes | [docs/STATEFUL.md](docs/STATEFUL.md) |
| 4. Use cases | One file per real job a user does, run through the API and through the screen | Features that pass their own tests and still cannot do the job | [docs/USE-CASES.md](docs/USE-CASES.md) |
| 5. The walk | An agent uses the product page by page, files what it finds, and a worker fixes it | What no rule or script anticipated | [docs/WALK.md](docs/WALK.md) |

## The one rule

**A bug is not fixed until a check would catch it next time.** The walk (layer 5) is the most
expensive way to find a bug, so every finding must move down: into a use case, a stateful test, a
lint or a type. A fix whose PR adds no check is not done. This is what makes the system get
cheaper over time instead of dearer.

## Fast now, hard later

Three tiers, picked by what a change touches, not by how the author feels:

| Tier | When | Budget | Job |
|---|---|---|---|
| **quick** | every PR | minutes | You did not break anyone else |
| **full** | before a merge that touches risky paths; before a milestone | tens of minutes | The feature works |
| **deep** | nightly and at milestones | hours | Nothing rots |

A PR labelled `spike` merges on **quick** and files a *harden* issue that lists what was not run.
A milestone cannot be signed off while a harden issue is open. See [docs/TIERS.md](docs/TIERS.md).

## What is in this repository

```
bin/check              the tier runner: works out the minimum tier from the changed paths, refuses a lower one
tiers.example.toml     its config, to copy into a repository as tiers.toml
tests/                 the runner's own tests
templates/             lint configs, a stateful test, a use case, the walk's brief, the issue bodies
docs/                  the design and one page per layer
docs/ADOPT.md          the order to adopt it in, with the first issues drafted
```

## Try the runner

```sh
python3 -m unittest discover -s tests -v      # its own tests
cp tiers.example.toml /path/to/repo/tiers.toml
cd /path/to/repo && /path/to/agent-qa/bin/check --dry-run
```

Needs Python 3.11 or newer and git. Nothing to install.

## Status

A design and a working runner. Nothing here has run on a real project yet; the first adoption will
change it. Read [docs/DESIGN.md](docs/DESIGN.md) for why it is shaped this way and what other people do.
