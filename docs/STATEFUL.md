# Stateful tests

Example tests cover the orders the author imagined. A stateful test covers the ones nobody did.

## The idea

1. List the operations a user can do: add, rename, edit, delete, duplicate, undo, redo, each as a
   given role.
2. Write a **model**: the simplest thing that could be right. Usually a map from id to record, plus
   who may do what. No database, no network.
3. The test library generates a random sequence of operations, runs each on the real code and on
   the model, and compares after every step.
4. When they differ, the library shrinks the sequence to the shortest one that still differs. That
   sequence is the bug report.

## What to compare after each step

- **The answer.** The real code accepted or refused exactly when the model says it should.
- **The state.** Reading everything back gives what the model holds.
- **Invariants** that hold whatever happened:
  - a refused operation changed nothing;
  - a role never reads or changes what its grants do not cover, by any route;
  - no role's rights grow from an operation that role itself performed;
  - undo after any accepted write restores the state before it, and redo restores the state after;
  - rename keeps every reference pointing at the record;
  - delete leaves no reference to the deleted record;
  - export, then import into an empty instance, gives the same state.

## Where it runs

Against the real code with the cheapest real backing there is: in memory if the code has an
in-memory store, otherwise one database for the whole test and a fresh project per case.

| Tier | Cases | Steps per case |
|---|---|---|
| quick | none, or 16 with a fixed seed | 10 |
| full | 256 | 30 |
| deep | as many as fit the night, new seed each run | 100 |

A failing seed is saved to the regressions file and committed, so the failure is replayed on every
run from then on.

## Growing it

- A new write operation is not finished until it is an operation in this test. That is one line in
  a harden issue.
- A bug found any other way that is about ordering or permissions is added here as an invariant,
  not as one more example test.

## Template

[`templates/records_state_machine.rs`](../templates/records_state_machine.rs) is a complete,
compiling example with `proptest-state-machine`: a small record store with roles, a model, and four
invariants. Replace the store with your own and keep the shape.
