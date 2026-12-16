# Design

## The problem

A project built quickly by agents ends up with many tests and still ships bugs a person finds in
the first minute of use. Looking at where such bugs come from, they fall into a few groups:

| Group | Example | Why the tests missed it |
|---|---|---|
| The main branch is red | A formatting failure, a type error, a test file the runner never picked up | The checks exist but nothing makes a merge wait for them |
| The screen and the server disagree | The screen calls an operation the server renamed, or drops a parameter | Each side is tested alone, against its own idea of the other |
| The screen offers what the server refuses | A button shown to a role that may not use it | The permission rule is written twice |
| Dead controls | A filter that changes the address and nothing else | A test that the control exists, not that it does something |
| The same small mistake, many places | A time shown in the browser's zone, not the site's | Nothing bans the easy wrong call |
| A sequence nobody tried | Rename, then undo, then delete as another role | Example tests cover the orders the author imagined |
| A real job fails | Each part of "write a program and schedule it" passes; the whole does not | No test is shaped like the job |

More tests of the same kind do not fix these. Each group has a cheaper, more permanent answer, and
that is what the five layers are.

## The layers, and why this order

1. **A gate.** Nothing else matters while a red commit can merge. One command, run on the exact
   commit being merged, by hosted CI or by a second agent session that is not the author.
2. **Lints and types.** The cheapest check is the one the compiler or linter makes. A banned call
   costs nothing to keep and catches every future instance. A client generated from the server's
   own list of operations makes "the screen and the server disagree" a type error.
3. **Stateful tests.** A model-based property test generates sequences of operations, runs them
   against the real code and a simple model, and compares. A failure is shrunk to the shortest
   sequence that still fails.
4. **Use cases.** One file per job a real user does, in the user's words, run at the API and at the
   screen. They are the definition of "works" for a feature.
5. **The walk.** An agent with a browser uses the product like a new user and reports what is
   wrong. It finds what nothing above anticipated. It is slow, costs tokens, and is not repeatable,
   so it must feed the layers above rather than replace them.

Skills and prompts sit at layer 5 only. Everything a skill learns is written down as a check in
layers 1 to 4, because a check runs every time and a skill runs when somebody remembers to use it.

## What other people do

**Exploratory testing with a browser tool.** The common pattern is an agent driving a real browser
through the Playwright MCP server or the Playwright command line, exploring, then turning what it
saw into ordinary Playwright test files. The MCP server keeps a live browser and suits exploring;
the command line writes results to disk, uses fewer tokens and suits repeatable runs.
[Playwright MCP](https://github.com/microsoft/playwright-mcp),
[playwright-cli](https://github.com/microsoft/playwright-cli).

**Playwright's own test agents.** Playwright ships three agent definitions: a planner that explores
the app and writes a Markdown test plan, a generator that turns the plan into test files, and a
healer that runs the suite and repairs failing tests. `npx playwright init-agents --loop=claude`
writes them into `.claude/agents/`. People who use them report two cautions that this design keeps:
a person or a second agent reviews the plan before tests are generated, and the healer may change
locators but never assertions. [Playwright test agents](https://playwright.dev/docs/test-agents).

**Explore first, then lock in.** The widely repeated advice is two phases: explore interactively to
find problems, then write permanent tests for what was found so it runs in CI. This design's "one
rule" is the strict form of that.

**Stateful property testing in Rust.** Two libraries build on proptest:
[proptest-state-machine](https://proptest-rs.github.io/proptest/proptest/state-machine.html) (in the
proptest project) and [proptest-stateful](https://github.com/readysettech/proptest-stateful)
(ReadySet). Both define operations, a model, preconditions and postconditions, and shrink a failing
sequence.

**Project rules as lints.** Clippy's `disallowed-methods`, `disallowed-types` and
`disallowed-macros` in `clippy.toml` ban named items with a reason, on stable Rust.
[Clippy configuration](https://doc.rust-lang.org/clippy/lint_configuration.html).
[Dylint](https://github.com/trailofbits/dylint) loads custom lints that can see the syntax tree,
but it needs a nightly toolchain, so it is the second choice. For TypeScript, ESLint's
`no-restricted-syntax`, `no-restricted-imports` and `no-restricted-properties` do the same job with
no plugin. A rule that neither tool can express is written as a small script or a unit test that
reads the source (a "guard test").

## Decisions

| # | Decision | Reason |
|---|---|---|
| 1 | Tiers are picked by changed paths; an agent may go up, never down | An agent under time pressure will always choose the quick one |
| 2 | **quick** is never skipped, even for a spike | Its only job is not breaking other people's work |
| 3 | A spike is allowed, and is tracked as debt that blocks a milestone | Fast proof of an idea is worth having; forgetting to harden it is not |
| 4 | Anything touching sign-in, roles, approvals or the stored format is **full**, spike or not | These bugs cost the most and are the hardest to see in a demo |
| 5 | The author does not grade their own work | With no hosted CI, a green is one a second session saw on the commit being merged |
| 6 | Every bug's fix adds a check, as low in the layers as it can go | Otherwise the walk finds the same bug again next month |
| 7 | An allow-list entry names an issue, and fails when it no longer matches | A list of known faults must shrink, and must not hide new ones |
| 8 | The walk never fixes code | A tester that fixes what it finds stops reporting what it finds |
| 9 | The walk runs against its own instance, with its own data and ports | It deletes things on purpose |
