# Let a person judge a change

A review page says in a minute what changed, what is proven and what you want to know. Make one when somebody should see, hear or play a change. Not for changes that a check can judge.

## Make one

1. Write `reviews/<name>.review`. Each line starts with one of these words:

| Word | What follows |
|---|---|
| `title` | What is different for a player, in one line |
| `ask` | What to judge. One or two, and each can be answered |
| `level` | `glance`, `play` or `decide` |
| `since` | The commit before the change |
| `note` | What is missing, or was not done as asked. It stands at the top |
| `take` | A `cargo das` command that takes pictures, without `cargo das` |
| `picture` | A file that it writes in `target/reports`, and what it shows |
| `play` | A game to start with a button |
| `first` | A command for that game once somebody is there, such as `edit me Spot.at=0,1,0` |

2. Run `cargo das review <name> before`, before you change anything. If it is too late for that, copy the project at the older commit with `git worktree`, and run it there.
3. Make the change. Then run `cargo das review <name>`. It takes the pictures again, tests every crate that changed, plants the new bugs, and shows the page at `localhost:7100`.
4. Tell the person that it is there. `cargo das review <name> said` prints their answer.

`cargo das review <name> show` opens a page that was made earlier.

## What the page adds by itself

- Tests that failed, bugs that no test noticed, and checks that were changed or taken away. They stand at the top, before anything you wrote.
- Every promise of the crates that changed, with new ones first.

Do not explain away what it says. If a check had to be changed, say why in a `note`.
