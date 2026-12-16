# Use cases

A use case is one real job a user does with the product, written in the user's words, with a way to
tell it worked. It is the definition of "works" for a feature.

Unit tests ask "does this part do what its author meant". A use case asks "can a person get this
job done". Features regularly pass the first and fail the second.

## The file

One Markdown file per job, in `usecases/`. Markdown, because a person, an agent and a script all
read it.

```markdown
---
id: program-fan-on-schedule
title: Write a program that runs a fan during working hours
who: an engineer setting up a site (role: admin)
needs: [a site, an air handler with a fan command, a working-hours schedule]
tier: full
status: api+ui        # draft | api | api+ui
---

## The job
I am commissioning an air handler. I want the fan on while the building is occupied and off
otherwise, and I want to see it happen before I leave the site.

## Steps
1. Open the air handler and start a new program on it.
2. Write the program: fan follows the schedule.
3. Try it against the last hour without saving.
4. Save and enable it.
5. Change the schedule so that "now" is occupied.

## It worked when
- The Try run shows what the fan would have done, and no error.
- Within one period of the schedule change, the fan command reads on.
- The write shows who made it: the program, at the program's level.
- Disabling the program releases the fan.

## It must refuse
- An operator cannot save or enable the program, and is told why.
- A program that never finishes is stopped, and the screen says so.
```

`It must refuse` matters as much as `It worked when`: most permission bugs are a missing refusal.

## Three ways it is run

| Runner | How | Tier |
|---|---|---|
| **API** | A script does the steps through the product's public API (the same one the screen uses) and checks each line of *It worked when* and *It must refuse* | full |
| **Screen** | A Playwright spec does the steps in a browser | full |
| **Agent** | The walk is given the file's *The job* and *Steps* only, no selectors, and must get the job done as a new user would. It reports where it got stuck | deep |

The first two are written once, by a worker, and then run forever. `status` in the file says which
exist. The third costs tokens each time and finds what the script cannot: the step that works but
that nobody could find.

The file is the source. A runner's header names the use case's `id`, and a guard test fails when a
use case with `status: api` has no API runner, or a runner names an `id` that does not exist.

## Which use cases to write first

1. The first hour: install, sign in, set up one site from nothing.
2. The job the product is bought for.
3. Every job a support request or a walk has shown to be broken.
4. One job per role, including what that role is refused.

Ten good ones are worth more than a hundred thin ones. A use case is thin when its *It worked when*
could pass with the feature broken.

## The seed

Use cases need a known starting state. Keep one seed (a small demo site) that every runner loads
into its own instance. A use case that adds data removes it, or runs in a project of its own, so
the order of use cases never matters.

## Template

[`templates/use-case.md`](../templates/use-case.md)
