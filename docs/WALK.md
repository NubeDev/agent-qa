# The walk

An agent uses the product the way a new user would, page by page, and files what is wrong. Another
session fixes it. The walk finds what no rule or script anticipated.

It is the most expensive layer and the only one that is not repeatable, so it has one job: **feed
the layers below it.**

## The loop

```
   walker ──files──▶ issue (finding) ──labelled ready──▶ worker ──PR──▶ checker ──green──▶ merge
      ▲                                                     │
      └──────────── next walk confirms it is gone ◀─────────┘
                                                  the PR adds a check (lint, test or use case)
```

| | The walker | A worker | The checker |
|---|---|---|---|
| Uses the product | yes | to reproduce | no |
| Writes product code | **never** | yes, its issue only | never |
| Files issues | yes | follow-ups only | no |
| Runs `bin/check` | no | yes | yes, on the PR's head |
| Merges | no | no | says `green` or `red` |

The walker never fixes what it finds. A tester that fixes stops reporting, and its fix has no reviewer.

## Setting the walker up

- **Its own instance.** The walk starts its own copy of the product with the seed, on its own ports,
  with its own data folder. It adds, renames and deletes on purpose. It never touches an instance a
  person uses.
- **A browser tool.** The Playwright MCP server while exploring; the Playwright command line for
  the fixed part of the walk, because it writes to disk and costs fewer tokens.
- **A user per role.** It signs in as each seeded role in turn, not only as the admin.
- **The map.** It reads the route table and the list of use cases, so "every page" is a list it can tick.

## What a walk does

Every walk, in this order:

1. **Every page, as every role.** Open it. A console error, a failed request, a page wider than the
   window, or raw text (`undefined`, `[object Object]`, a key instead of words) is a finding.
2. **Every control on the page.** Press it. A control that does nothing, or does something its
   label does not say, is a finding.
3. **The standard set on every kind of record:** add, read it back, rename, edit each field,
   duplicate, delete, undo the delete. After each, read the record through the API as well: the
   screen saying "Saved" is not proof.
4. **Each role's refusals.** What an operator's screen offers, the server must allow; what the
   server refuses, the screen must not offer. A mismatch either way is a finding.
5. **The settings.** Change each one; confirm it took effect somewhere a user would see it; reload;
   confirm it stayed.
6. **Two things at once.** Two browsers on the same record. Does the second see the first's change?
7. **One or two use cases from the files**, given only the job and the steps.
8. **Free time.** Ten minutes of whatever looks fragile.

Steps 1 to 5 are a script that grows; 6 to 8 are judgement.

The brief to hand a walker is [`templates/walk-brief.md`](../templates/walk-brief.md).

## A finding

One issue per fault, from [`templates/issue-walk-finding.md`](../templates/issue-walk-finding.md):

- the commit walked, the role, the address;
- the steps, numbered, from a fresh sign-in;
- what happened and what should have, with a screenshot and the console or network line;
- **which layer should have caught it**: a lint, a type, a stateful invariant, a use case. This line
  is the brief for the fix's check.

Before filing, the walker searches open issues for the same fault and adds a comment instead of a
duplicate. Tokens, passwords and personal data never go in an issue or a screenshot.

## From finding to fix

1. A person, or a planner session, labels the finding `ready`. (Skip this and walkers and workers
   can run unattended; keep it while you are still learning what the walker files.)
2. A supervisor starts a worker session on the issue: its own branch, its own checkout. Any tool
   that can start and watch agent sessions on a machine does this job.
3. The worker reproduces it, writes the check and sees it fail, fixes it, runs `bin/check`, opens a PR.
4. A checker session runs `bin/check --clean` on the PR's head. `green`: merge.
5. The next walk re-walks every finding closed since the last one. Still there: reopen.

**The PR is not done without the check named in the finding.** If the worker thinks no check is
possible, it says why in the PR, and the checker decides.

## How often

- **Nightly**, the whole walk, on the tip of the main branch. Part of **deep**.
- **On a PR that changes a screen**, steps 1 and 2 for the pages changed only. Part of **full**.
- **Before a milestone**, the whole walk plus every use case by the agent runner.

## Keeping it honest

- A walk that files nothing three nights running is not proof the product is clean. Plant a known
  fault in a throwaway branch and confirm the walker reports it.
- Track where findings end up. If most become use cases and few become lints, layer 2 is being
  under-used.
- A finding that comes back means its check was too narrow. Widen the check; do not just fix it again.
