# Your first game

You start with a field where players gather glowing orbs, and turn it into rounds with a winner. The finished game is in `games/rounds`.

You need Rust, and Chrome on Windows or Linux with a graphics card. If a tool is missing, the command that needs it says how to get it.

## 1. Start

```sh
cargo das new sky_race
cargo das play sky_race
```

That is a field with orbs to gather, in as little code as possible. For a game outdoors, `cargo das new sky_race like=valley` begins in a green world with woods, rivers, weather and animals. The rest of this guide is about the small one.

Open http://localhost:7000. Click, then walk with WASD. Open a second window: both players see each other.

Leave it running. When you save a file, the new version is built and the open pages load it, about 3 seconds later. The world begins again then. If your code has a mistake, the game goes on as it was, and the mistake is shown where you started it.

| You want | Do |
|---|---|
| Another port | `cargo das play sky_race 7070`, and `DAS_PORT=7070` before every other command |
| To end it | `cargo das stop` |

| Folder | What is in it | Runs where |
|---|---|---|
| `shared` | What a player can do, and what everyone may know | Server and browser |
| `server` | The rules. Browsers never see this code | Server |
| `client` | How it looks, sounds and is controlled. It decides nothing | Browser |

## 2. Change it while it runs

In another terminal, ask the game what there is. Then change something. A page must be open, or there are no players:

```sh
cargo das look with Points
cargo das look e19
cargo das edit e19 Points.points=50
cargo das edit new 20 like e7 spread=8
cargo das edit undo 1
cargo das time back 5
```

Use the numbers that `look with` shows you. `look e19` shows every value of one thing. `time back` works because the server remembers the last minutes, and everything comes out the same when it is played again. `cargo das time run` goes on.

Use this to find good numbers. Then write them into the code.

## 3. Add a component

A **component** is some data that something in the world has. All players should see how long the round still takes, so `shared/src/lib.rs` gets one more:

```rust games/rounds/shared/src/lib.rs
/// How the match stands. There is one, and everybody knows it.
pub struct Round: nearby {
    /// Who won the last round. NONE before the first one ends, or when nobody had a point.
    winner: Entity = Entity::NONE,
    seconds_left: f32 = 60.0,
    spare: u32 = 0,
}
```

- `nearby` is who gets it. [Who knows what](who-knows-what.md) lists the choices.
- Fields go from large to small, and fill whole steps of the largest one. That is what `spare` is for. If you get it wrong, it does not compile, and says so.
- A component that is sent is registered in `Game::register`. One that only the server knows is registered in `Rules::start` instead, so that browsers do not even hear its name:

```rust games/rounds/shared/src/lib.rs
world.register::<Round>();
```

## 4. Add the rule

First, `server/src/lib.rs` has to know the new words:

```rust games/rounds/server/src/lib.rs
use das_net::{Everywhere, announce};
…
use rounds_shared::{Gathered, Orb, Points, Round, Rounds};
```

The server makes one when the world starts. `Everywhere` sends it to all players, however far away:

```rust games/rounds/server/src/lib.rs
world.spawn((Round::default(), Everywhere {}));
```

`tick` runs 60 times a second. It calls the new rule:

```rust games/rounds/server/src/lib.rs
fn tick(world: &mut World, seconds: f32) {
    gather(world);
    count_down(world, seconds);
}
```

```rust games/rounds/server/src/lib.rs
fn count_down(world: &mut World, seconds: f32) {
    let Some(round) = world.only::<Round>() else { return };
    let left = world.get_or_default::<Round>(round).seconds_left - seconds;
    if left > 0.0 {
        world.get_mut::<Round>(round).unwrap().seconds_left = left;
        return;
    }
    let mut winner = (0, Entity::NONE);
    let mut players = Vec::new();
    world.each::<(&Points,)>(|player, (points,)| {
        players.push(player);
        if points.points > winner.0 {
            winner = (points.points, player);
        }
    });
    for player in players {
        world.insert(player, Points::default());
    }
    world.insert(round, Round { winner: winner.1, ..Round::default() });
}
```

You wrote no code to send it. The engine sends what changed.

**Same input, same result.** Take chance from `Random::for_each_of`, and sines and powers from `das_math`. Do not use clocks or the order of a hash map. Otherwise going back in time shows another match.

## 5. Show it

The view gives values names. In `client/src/lib.rs`, add `Round` to the line that begins with `use`, and this to `show`:

```rust games/rounds/client/src/lib.rs
let round =
    world.only::<Round>().map(|round| world.get_or_default::<Round>(round)).unwrap_or_default();
page.set("left", format!("{:.0}", round.seconds_left.ceil()));
let news = match round.winner {
    Entity::NONE => "",
    winner if winner == session.me => "You won the last round",
    _ => "Somebody else won the last round",
};
page.set("news", news);
```

The page decides what they look like. In `client/page/page.html`:

```html games/rounds/client/page/page.html
.round { position: fixed; top: 16px; width: 100%; text-align: center; font-size: 24px; text-shadow: 0 1px 3px #000b; }
…
<div class="round"><b data-text="left"></b><p data-show="news" data-text="news"></p></div>
```

## 6. Test it

`Play` runs a server and as many browsers as you ask for, with a real delay, but without a window. So a test sees what players see:

```rust games/rounds/client/tests/plays.rs
let mut game = Play::<RoundsView, RoundsRules>::new(2);
game.steps(60);
let me = game.seats[0].session.me;
let world = &mut game.host.world;
world.get_mut::<Points>(me).unwrap().points = 3;
let round = world.only::<Round>().unwrap();
world.get_mut::<Round>(round).unwrap().seconds_left = 0.5;
game.until("the round is over", 120, |game| !game.seats[1].page.value("news").is_empty());
// Not every browser hears of it in the same tick.
game.steps(20);
assert_eq!(game.seats[0].page.value("news"), "You won the last round");
assert_eq!(game.seats[1].page.value("news"), "Somebody else won the last round");
```

`game.host.world` is what is true, and a test may change it. `game.seats[1].world()` is what that browser knows. Things have the same number in both, so `is_alive(trap)` in a browser's world tells whether it knows the trap.

```sh
cargo test --release -p sky_race_client
cargo das check
```

To see it without opening a browser yourself, play it with keys and take a picture:

```sh
cargo das browser sky_race try '' '' 'click; down KeyW; wait 2; shot a'
```

## If something is wrong

| You see | Do |
|---|---|
| Something does not appear | `cargo das look with Orb`. Is it there, and in the same place as the player? Is its component registered, and `nearby`? |
| It was right a moment ago | `cargo das time pause`, then `time back 5`, then `look` |
| A bot does something odd | `cargo das look why e12`, or open `localhost:7000/why` |
| Something stands in the wrong place | Open `localhost:7000/map` and drag it there. The page lists the lines that do the same, for you or your agent to put into the map's code |
| It feels late | It waits for the server. [Who knows what](who-knows-what.md) says what the browser may guess |
