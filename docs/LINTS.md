# Lints and types

The cheapest check. A rule here costs nothing to keep and catches every future instance.

## How to choose the tool

Pick the first that can express the rule:

1. **A type.** Make the wrong thing impossible to write. Best, because it needs no rule at all.
2. **A linter's built-in restriction.** `clippy.toml` (`disallowed-methods`, `disallowed-types`,
   `disallowed-macros`) on stable Rust; ESLint's `no-restricted-syntax`, `no-restricted-imports`,
   `no-restricted-properties`.
3. **A guard test.** A unit test or small script that reads the source and fails with
   `path:line: what to do instead`. For rules that span files, such as "every route has a row in
   the audit list".
4. **A custom lint** (Dylint for Rust, an ESLint plugin). Only when 1 to 3 cannot say it: Dylint
   needs a nightly toolchain and a plugin is code to maintain.

Every rule's message says what to use instead. A lint that only says "no" gets an `allow`.

## The catalogue

Each row is a bug class and the rule that ends it. Start with the classes you have already been bitten by.

### The screen and the server agree

| Bug | Rule |
|---|---|
| The screen calls an operation the server does not have, or drops a parameter | **Generate the client.** The server exports its list of operations with their arguments and answers; a tool writes the TypeScript client from it. The screen may not call an operation by string: lint bans the raw `call("name")` outside the generated file |
| The generated client is stale | The gate regenerates it and fails on a diff |
| A route the screen has is missing from the list the tests walk | A guard test: the route table and the audit list have the same entries |
| A document names a function or path that no longer exists | A guard test over the docs (inline code that looks like a path or an item must resolve) |

### One place decides who may do what

| Bug | Rule |
|---|---|
| A button is shown to a role the server refuses | The server answers "what may this user do here" (capabilities), and the screen has **one** hook that reads it. Lint bans reading the role name anywhere else in the screen |
| A role gains rights through a side door | Layer 3 (a stateful test over every role), not a lint |

### One helper per concern

Ban the easy wrong call; allow it only inside the helper.

| Bug | Banned | Use instead |
|---|---|---|
| Times in the browser's zone, not the site's | `toLocaleString`, `toLocaleDateString`, `toLocaleTimeString`, `new Intl.DateTimeFormat` | The one site-time formatter |
| Numbers with raw float noise or the wrong unit | `toFixed`, `String(number)` in a view | The one value formatter |
| Requests that skip the session, the error handling or the retry | `fetch`, `XMLHttpRequest` | The generated client |
| Panics in a server | `unwrap`, `expect`, `panic!`, `todo!`, `dbg!` outside tests | An error that says what to do next |
| Blocking a thread in async code; wall-clock time in logic that tests must control | `std::thread::sleep`, `SystemTime::now`, `Instant::now` | The async sleep; the injected clock |
| Writes that skip the audit record | The store's raw write method | The one commit function |

### Controls that do something

| Bug | Rule |
|---|---|
| A button with no handler | Lint: a `<button>` has `onClick` or `type="submit"`; no empty arrow function as a handler |
| A control that changes the address and nothing reads it | A guard test: every query parameter a screen writes is in the list that screen reads |
| A list that shows the values it opened with | Layer 4 or 5 finds it; the fix is a shared data hook, then lint bans the hand-rolled fetch-in-effect |

### The tests really run

| Bug | Rule |
|---|---|
| Test files the runner's pattern does not match | A guard test: the number of test files on disk equals the number the runner reports |
| A skipped or focused test left in | Lint: no `.only`; a `.skip` or `#[ignore]` carries an issue number |
| A test that cannot fail | Review: every new refusal's test is seen red before the code that passes it |

## Allow-lists

A new rule on an old codebase finds hundreds of hits. Do not turn the rule off and do not fix them
all in one PR.

- Turn the rule on as an error.
- Put today's hits in a list, each line `path:line  #issue`.
- The check fails on a hit that is not in the list, **and** on a list entry that no longer matches
  a hit. The list can only shrink.

## Templates

- [`templates/clippy.toml`](../templates/clippy.toml)
- [`templates/eslint.config.js`](../templates/eslint.config.js)
