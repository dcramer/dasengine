# Who knows what

The server holds the truth. A browser sends what its player wants, and draws what the server tells it. Anyone can change the code in their own browser, so what it says is a wish, never a fact.

## What is sent

The word after a component's name decides it:

| Word | Who gets it | For example |
|---|---|---|
| none | Only the server | A bot's plan, how many hits a door still takes |
| `nearby` | Every player close enough to see it | A door, health, a colour |
| `owner` | Only the player it belongs to | What is in a bag |
| `predicted` | The same as `nearby`, and the browser guesses it for its own player | How fast someone walks |

- Forget the word, and it stays secret. That is on purpose.
- **This is about one component, not the whole thing.** A trap with a secret `Trap` component still sends where it is, because `Spot` is `nearby`. To hide all of it, see below.
- How far "nearby" reaches is `Rules::REACH`, 150 m unless you change it.
- `Everywhere` on an entity sends it to all players. Use it for what is few and changes rarely.
- A **list component** is for hundreds of things that belong to one entity, such as the parts of a ship. Only what changed in it is sent.

## What nobody may know

Give a thing `das_net::KeptSecret`, and no player is told that it exists. When the trap goes off, take it away, and everyone near gets it:

```text
world.spawn((spot, Trap::default(), KeptSecret {}));
…
world.remove::<KeptSecret>(trap);
```

Prove it in a test: `!game.seats[0].world().is_alive(trap)`.

## What only one side may know

Sending an enemy who stands behind a wall lets cheats see them. So the rules can refuse:

```rust games/lowlight/server/src/lib.rs
fn may_know(world: &World, player: Entity, thing: Entity) -> bool {
    sight::may_know(world, player, thing)
}
```

`parts/sight` works out what each side has seen, for hundreds of players. With `knows_like` a whole side is asked once instead of each player. That matters above about 50 players.

## What the browser guesses

A message to the server and back takes 30 to 150 ms. Walking must not wait that long. So the browser runs `Game::act` at once, and corrects itself when the server says something else.

| Put into `Game::act` | Leave in `Rules::tick` |
|---|---|
| Your own movement and aim | Damage, health, points, money |
| When your own weapon fires | What it hit |
| Sitting down at a helm | Building, buying, doors that others use |

`act` may only use what the browser knows. If it reads something that is not sent, every guess is wrong and the player jerks. `cargo das browser` says how many guesses were wrong: "18 of 1088 guesses wrong, worst 0.163 m" is fine, half of them is a bug.

## What happens in a moment

A shot or an explosion is not a component that stays. Tell it with `announce`:

```rust games/blank/server/src/lib.rs
announce(world, spot, 40.0, Entity::NONE, Gathered { worth });
```

It goes to everyone within 40 m. The view finds it in `session.happening::<Gathered>()`, once. If a player's connection is full, announcements are the first to be left out. So never put anything there that the game depends on.

## Who is how good

When a match is decided, tell the engine who was on which side, the winners first:

```rust games/lowlight/server/src/people.rs
MatchOver { sides: vec![of(true), of(false)], draw: false }
```

It works out how good everyone is, and remembers that for their next visit. With several worlds, people then come to one with others who are about as good. For the sides of a match, `fair_sides(&skills, 2)` shares people out evenly. `even_out` in Lowlight does that between two matches.

- `Skill` is on every player, and only the server knows it. Show people something else, such as a rank.
- Leave out whoever came too late to matter. Whoever left before the end is left out too, so leaving saves them from a loss. If people use that, end their match for them in `Rules::leave`.

## Hundreds of players

- Each player gets at most 256 kbit/s, and twice that in a crowd. What is near and changed comes first, and the rest comes a little later. Nothing has to be done for that.
- Ask for as few components as a rule needs, and only once in a tick.
- With hundreds of players, let `Game::act_all` walk them on several cores. `games/lowlight/shared` shows how.
- `cargo das edit new 100 like e27 spread=20` shows early what a crowd does to your rules.
