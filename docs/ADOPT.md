# Adopting it

In this order. Each step pays for itself before the next begins, and each is one issue a worker can take.

## Step 0: measure

Read the last hundred bug issues and sort them into the groups in [DESIGN.md](DESIGN.md) § The
problem. The biggest groups decide which lints (step 2) and which use cases (step 4) come first.
Half an hour, and it stops the work being guessed.

## Step 1: the gate and the tiers

> **Issue: one check command with three tiers, and nothing merges without it**
>
> - Add `tiers.toml` from `tiers.example.toml`. Sort today's check steps into quick, full and deep.
>   Time each; quick must come in under 5 minutes on the usual machine.
> - Add the path rules for what always needs full (TIERS.md).
> - Add a smoke spec for the screen to quick: sign in, open every route, fail on a console error.
> - Wire the gate: hosted CI on every PR, or a checker session that runs `bin/check --clean` on the
>   PR's head and answers `green <sha>` / `red <sha>`.
> - Add the `spike` label and the harden issue (TIERS.md § A spike).
> - Add a guard test that the test runner picks up every test file on disk.
>
> Done when: a PR with a formatting error cannot merge; a PR touching the roles code is refused at
> `--quick` with the rule named; a merged spike has a harden issue.

## Step 2: lints

> **Issue: a linter for the screen, and a ban list for the server**
>
> - Add ESLint with `templates/eslint.config.js`. Turn on, as errors with an allow-list of today's
>   hits: raw date formatting, raw `fetch`, role checks outside the one hook, buttons without a handler.
> - Add `clippy.toml` from `templates/clippy.toml`.
> - Put both in quick.
>
> Done when: each rule has a test that it fires, the allow-list check fails on a stale entry, and
> one issue per rule tracks emptying its list.

> **Issue: generate the screen's client from the server's operations**
>
> - The server exports its operations (name, arguments, answer) as data.
> - A tool writes the TypeScript client. The gate regenerates and fails on a diff.
> - Lint bans calling an operation by string outside the generated file.
>
> Done when: renaming an operation on the server breaks the screen's type check.

> **Issue: one answer to "what may this user do here"**
>
> - The server answers capabilities for the signed-in user on a record or a page.
> - The screen has one hook that reads it; every button's visibility comes from that hook.
>
> Done when: lint finds no role name read in a view, and the walk's step 4 finds no mismatch.

## Step 3: a stateful test for records

> **Issue: a model-based test of add, rename, edit, delete, duplicate and undo, as each role**
>
> From `templates/records_state_machine.rs`. Invariants as in STATEFUL.md.
>
> Done when: a deliberately planted bug (delete does not check the role) is found and shrunk to
> three steps or fewer, in a checkout nobody else can commit to; then the plant is removed.

## Step 4: use cases

> **Issue: the first five use cases, with API runners**
>
> The first hour; the main job; one per role. Format in USE-CASES.md. Add the guard test that a use
> case's `status` matches the runners that exist. Put the API runners in full.

> **Issue: screen runners for the same five**

## Step 5: the walk

> **Issue: a nightly walk that files findings**
>
> - A script that starts a private instance with the seed and prints its address and the users.
> - The walker's brief (`templates/walk-brief.md`) with this product's route table and roles filled in.
> - Scheduled nightly on the tip of the main branch; a summary comment on one tracking issue.
> - The finding template and the label.
>
> Done when: a planted fault (a button with no handler on a throwaway branch) is reported with
> steps that reproduce it.

> **Issue: findings to workers**
>
> A supervisor that starts a worker per `ready` finding and a checker per PR.
>
> Done when: one finding goes from filed to merged with no person typing, and the PR added a check.

## After that

Every week, look at three numbers:

- **Bugs a person found first.** The one that matters; it should fall.
- **Where each fix's check landed** (lint, type, stateful, use case). More in the cheap layers is better.
- **Open harden issues, and the oldest.** Spikes are fine; old spikes are not.
