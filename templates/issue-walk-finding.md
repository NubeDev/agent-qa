<!-- Title: <where>: <what a user sees>, for example "Schedules: Rename saves, and the list shows the old name until reload" -->

**Walked:** `<sha>` of `<branch>`, as `<role>`, at `<address>`
**Kind:** broken | wrong | misleading | refused wrongly | offered wrongly | cannot find
**Found by:** walk step `<1 to 8>` | use case `<id>`

## Steps

From a fresh sign-in as `<user>`:

1.
2.
3.

## What happened

<one or two lines; the console or network line if there is one>

![](<screenshot>)

## What should happen

<one line, in a user's words>

## Read back through the API

<the request and what it answered, when the screen and the server disagree>

## The check that should have caught it

One of these, and what it would say:

- [ ] a type or the generated client
- [ ] a lint: `<the pattern to ban, and what to use instead>`
- [ ] a stateful invariant: `<in words>`
- [ ] a use case: `<id, existing or new>`
- [ ] a spec for this page

The fix's PR adds this check and shows it failing before the fix.
