# Worlds

## Places

A **place** is anything you can be inside or on that moves as a whole: a planet, a ship, a lift. Everything has a `Spot`: which place it is in, and where in that place. So walking in a turning ship is the same as walking in a house, and nothing shakes far from the centre.

- "Down" comes from the place. Never assume `-Y`.
- To compare two things, use `das_place::offset(world, &from, &to)`. It is the way from one to the other, also when they are in different places. Comparing `at` alone is wrong as soon as somebody stands in a lift.
- `world.only::<Place>()` finds the first of several. Give the one you mean a component of its own, and look for that.
- Positions are `DVec3`, 64-bit. Everything that is close together can be `Vec3`.

### A lift

It is a place, with a floor, and with the space in which people come along:

```rust games/rooms/server/src/lib.rs
let lift = world.spawn((
    Spot { at: DVec3::new(9.0, 0.0, 6.0), place: yard, ..Spot::default() },
    earth,
    Inside { low: Vec3::new(-1.5, 0.0, -1.5), high: Vec3::new(1.5, 3.0, 1.5), ..Inside::default() },
    Lift::default(),
));
let steel = Shape { roughness: 0.4, material: material::GRATE, ..paint(0.3, 0.42, 0.5) };
solid(world, lift, [0.0, 0.1, 0.0], [3.0, 0.2, 3.0], steel);
```

A rule sets `Place.velocity`, or `spin` for what turns. At the end of `tick`, one call moves all places:

```rust games/rooms/server/src/lib.rs
// Last, so that everyone who acted in this tick did so where they saw the lift.
move_places(world, seconds);
```

Whoever steps in comes along. A place that comes down does not stop for people under it, and they would end up on top. So `steer_lifts` in Rooms turns back in time.

## Ready-made parts

| You want | Part | See it in |
|---|---|---|
| Walking, stairs, walls and ceilings, floating, swimming. `EasedSteps` and `EasedView` keep the eye from jolting | `parts/movement` | Every sample. Lifts and turning rooms: Rooms |
| Weapons, hits, explosions, health | `parts/combat` | Lowlight |
| Sides that only know what they have seen | `parts/sight` | Lowlight |
| Doors that slide open for whoever comes, and that have to be pushed without power | `parts/doors` | Rooms, Lowlight |
| Things that go wrong now and then, at a pace that nobody finds too much | `parts/incidents` | Rooms, Lowlight |
| Another level each time, by rules for what goes where | `parts/placing` | Lowlight, Rooms |
| Light and dark that matter to rules | `parts/dark` | Lowlight |
| Flashlights, muzzle fire, tracers, blood, explosions, dust, marks | `parts/effects` | Lowlight, Farreach |
| Bots that find their way | `parts/paths` | Lowlight |
| Ships and buildings made of parts, that break | `parts/machines`, `parts/machine_view` | Farreach |
| Land and planets: hills, caves, seas, rivers, digging | `parts/ground`, `parts/ground_view` | Farreach |
| Trees, bushes, ferns, stones, grass | `parts/plants` | Farreach |
| Clouds, rain, wind | `parts/weather` | Farreach |
| Flocks of birds, that can be hunted | `parts/birds` | Farreach, Valley |
| Animals in herds, and packs that hunt them | `parts/herds` | Farreach, Valley |
| People with a daily routine | `parts/residents` | Farreach |
| Creatures, traps, items and devices that do what a text or a seed says | `parts/behaviours` | Farreach, Rooms |
| Rooms that echo, walls that muffle, and sound that comes through doorways | `parts/ears` | Lowlight, Farreach |
| Bodies that walk, work, ride, float, aim and fall | `parts/figures` | Farreach, Lowlight |

Each begins with a page about what it needs and what you call in each tick. Read it with `cargo doc --open -p das_movement`, or at the top of its `src/lib.rs`. Most need three things:

1. `das_x::register(world)` in `Game::register`.
2. `das_x::prepare(world)` in `Game::prepare`, if it has one.
3. A call in `Rules::tick`.

### Is the map any good?

`Floors::survey` in `parts/paths` looks over a whole map and says what nobody can reach, where people fall in and cannot get out, and how far each walk is. `Floors::sights` finds the spots from which somebody sees very far. Put it in a test, as `the_map_is_fair_and_every_room_can_be_reached` in `games/lowlight/server/tests/matches.rs` does, and into `Rules::answer`, so that `cargo das ask map` prints it for the running game.

### Pistons and rotors

Any kind of part can push or turn whatever is built on its end. Give its `PartKind` entity an `ArmKind` as well:

```rust games/farreach/shared/src/kinds.rs
PISTON => Some(ArmKind { high: 3.0, speed: 0.8, power: 160_000.0, ..arm }),
ROTOR => Some(ArmKind { moves: joint::HINGE, high: 0.0, speed: 0.9, power: 60_000.0, ..arm }),
```

1. After `das_machines::build` of such a part, call `extend`. It puts a second machine on the end, and people build on that as on any other.
2. Call `work_arms` in each tick, before `das_forces::step`.
3. `send(world, arm, goal)` says where to go: metres for a piston, and how fast for a rotor without limits. `reach_of` says where it is.

An arm that has to push too much stops, and one that is pulled too hard breaks. If the machine breaks apart, an arm stays with its own piece. `fit` and `use_arm` in `games/farreach/server/src/ships.rs` show all of it.

For machines that run by themselves, with an arm that carries another arm, see `games/farreach/server/src/works.rs`. Keep what a rotor turns in balance around it: a wheel that hangs to one side needs its power just to stay up.

### Air and wings

A place with `Air` slows down whatever flies in it, and wings carry there:

```rust games/farreach/server/src/lib.rs
world.insert(planet, Air { density: what.air, ground: radius, thins: SKY / 4.0, ..Air::default() });
```

1. Give the `PartKind` entity of a wing a `WingKind` as well. Its `area` can be larger than the part is, so that small wings carry heavy ships.
2. Call `das_machines::blow` before `das_forces::step` on the server, and before `glide` in `Game::guess`.
3. An autopilot asks `air_on` what the air does to its ship, or it climbs when the wings carry. `fly::drive` in Farreach does so.

How much a machine is held back depends on how broad it is from each side. A wing stalls when it is tipped too far. A glider needs a small tail that is tipped down a little, or it dives. `parts/machines/tests/air.rs` has one that flies.

### Doors, rooms and air

A part is a door if its kind has a `DoorKind`. `open_door` opens it, and it does not close while somebody stands in it. In a plan, write `open` after a part. `MachineView::slide` says which way it goes aside.

`das_rooms` finds the rooms by itself: whatever parts close off from outside is one, and has a pressure. Break a wall or open a door, and the air rushes to where there is less, as fast as physics says.

```rust games/farreach/server/src/lib.rs
// Slower than in reality, so that there is time to do something about a hole.
das_rooms::run(world, seconds, 0.2);
```

- `air_around(world, who, 1.6)` is what somebody breathes: 1 as on the ground, 0 nothing. What that does to people is your rule. In Farreach everybody has a suit, so only sounds get duller.
- `drag` pulls people to a hole. Call it in `Game::act`, so that they see it at once. `carry` does the same to loose things on the server.
- A kind of part with a `VentKind` fills its room.
- `Leak` says where air goes out and how much, for mist and sound: see `blow_out` in `games/farreach/client/src/effects.rs`.
- Machines with more than 16 million cells in the box around them have no rooms.

### Fire

`das_fire` lets fire spread from metre to metre: with the wind, uphill, and until nothing is left. What can burn is up to you: write a `Burns` that says for any point what fuel is there, how wet it is, how the wind blows and whether there is air. `games/farreach/server/src/fires.rs` has one for grass and trees.

- `ignite` starts it and `douse` puts it out. Rain, water and thin air do too.
- `run`, called in every tick, also says what caught fire and what is burnt through. Farreach fells trees with that and scares animals.
- `heat_at` says how much heat somebody gets, for your rules about people.
- `das_fire_view::show` draws flames, smoke, light and black ground, and `listen` lets it crackle.
- `das_fire_view::Blaze` is one fire without any spreading: a wreck, a barrel, a burning machine. Tell it where the ceiling is, and its smoke spreads there. Put something burnt under it, or it looks like a gas flame. Push `blaze.light(…)` to `scene.lights` as well.

What is burnt can burn again after five minutes. No more than 12,000 square metres burn at once.

### Wheels

`blow` also lets wheels work. A rover is a machine with some parts that roll:

```rust games/farreach/shared/src/fly.rs
world.insert(ship, Steering { ahead, right, brake, turned, front: bow.forward() });
```

1. Give the `PartKind` entity of a wheel a `WheelKind` as well, and the form `HOLLOW`. `wheel_kind` in `games/farreach/shared/src/kinds.rs` has numbers that work on rough ground.
2. Each tick, a driver sets `Steering` on the machine. On both sides, so that the car answers at once. Without it the brakes are on, and a parked car stays where it is, also on a slope.
3. Give wheels that turn a `steers`. Those behind the others steer the other way round by themselves.
4. Call `MachineView::roll` before `show`. The wheels hang on their springs and roll. `wheels_of` says how fast each one goes and what it stands on, for sounds.
5. Keep a `Trails` for tracks and dust: `follow` it with `MachineView::wheels`, say which ground is soft and in which colour, and `show` it. `roll` in `games/farreach/client/src/effects.rs` does that.
6. If it falls over: more `steady`, or build it lower and wider. If it is slow: more `power` for its top speed, more `force` for hills.

### Birds that can be hunted

Nobody sends birds. Everyone works out the same ones from the seed and the time. So the rules can ask whether something hits one:

```rust games/valley/server/src/birds.rs
if let Some(bird) = wild.hit(world, from, way, WIDE) {
    wild.fell(world, &bird, stone.velocity * 0.25);
```

1. Call `das_birds::register` in `Game::register`, and `Wild::live` in each tick.
2. `Wild::startle` makes flocks near a point take off, for everybody alike.
3. The browser calls `Flocks::follow` before `show`, and draws each `Downed` with `Downed::bird` and `Wings::pose`.
4. The rules and the browser have to use the same `ground`. In Valley both use `roosts` from its `shared`.
5. For another kind, write your own `Birds`: `FLYERS` in `games/farreach/shared/src/lib.rs` are large, slow and few. `body` says how near a shot has to come.

`Wild::hit` works out all flocks nearby each time. That is fine for stones and arrows, but was not measured with hundreds of shots in a tick.

## A planet

Land is a text of a few hundred bytes. Both sides work out the same ground from it.

```text
radius 700
seed 11
sea 0
hills scale 420 height 34 rough 0.42
caves scale 58 height 3.1 depth 28 share 0.15 parts 220
flat at 0 700 0 reach 120 height 7
river at 260 640 -60 wide 9 deep 1.8

matter 1                                 // rock
matter 6 slope 0 33 below -6 0.35        // grass, where it is not too steep
look 1 color 0.44 0.42 0.39 rough 0.88 surface rock
look 6 color 0.27 0.36 0.14 rough 0.95 surface grass
```

Look at it before you build anything on it:

```sh
cargo das shot ground=games/farreach/shared/ground/moss.ground
```

`at=` and `to=` look from one point to another, and each `dig=x,y,z,metres` makes a hole, with the water that runs into it.

An unknown word, or a river that cannot reach the sea, gives an error that says what to do.

`flat` makes room for a building. No trees and rocks grow in the inner 40% of its `reach`. Add `bare 46` to keep bushes and ferns
46 metres away too. Grass still grows, so put the floor higher than it is tall. `games/gallery` stands on such a place.

`crags height 9 scale 70` breaks hillsides into rock: ledges up to 9 metres high, smaller ones on them, and gullies about 70
metres apart. Level ground stays level. Put it after every step that shapes the land, or the caves move: chance counts the lines
before it. Without it, hills are as smooth as dunes.

`lake at -150 660 -150 wide 75 deep 6` makes a lake. It stands a little below the lowest point around it. A river that starts
in it flows out of it, and one that comes near ends in it. `falls 7` at the end of a line with `river` makes waterfalls of
about 7 metres.

`das_ground_view::spray` draws the mist at their feet, and says where they roar. `games/farreach/client/src/lib.rs` shows
how to give that a sound.

On the server, read the recipe and put it on a place:

```rust games/farreach/server/src/lib.rs
let planet = world.spawn((spot, place, inside, extent, day, Planet {}, Everywhere {}));
recipe.put(world, planet);
```

To put something on the ground, ask where that is:

```rust games/farreach/server/src/lib.rs
das_ground::prepare(world);
let lands = world.derived::<das_ground::Lands>();
if let Some(land) = lands.of(planet) {
    let ground = land.first_surface(what.ship * f64::from(radius));
```

To search a whole land for a good place, ask `land.field().height_at(point)`. It knows nothing of what people dug, but
`first_surface` takes a hundred times as long wherever nobody has been yet. `games/valley/server/src/views.rs` finds a waterfall,
a beach, a wood and a ledge that way.

In the browser, the ground is made on other threads. That needs these two in the view:

```rust games/farreach/client/src/lib.rs
fn help(order: &[u8]) -> Result<Packed, String> {
    das_ground_view::help(order)
}

fn made(&mut self, mesh: MeshId, made: &Packed) {
    self.ground.made(mesh, made);
}
```

and this in `show`:

```rust games/farreach/client/src/lib.rs
self.ground.show(&lands, |land| session.eye_in(&eye, land, now), scene);
```

Call `das_ground_view::keep_clear` in `Client::camera`. It keeps the eye from looking through the roof of a cave when somebody swims or jumps up to it.

## Water that people let loose

Call `das_ground::run_water` on the server in every tick, and water runs where people dig. A trench from a river fills a pit to the river's own level, and through a broken bank a lake runs down the hill. `fill` builds a dam.

Whoever fills the bed of a river from bank to bank dams it up. Its water rises behind the dam and the bed below runs dry, until it gets over the lowest point of the dam or around it. Then the river goes on as before. A broken dam lets it all go again. `Shell::dams` lists them.

- People swim in it, things float in it and are carried along, and `GroundView` draws it. There is nothing else to call.
- It costs nothing where no water moves. A land has at most 5,000 wet columns, each about a metre wide.
- It is saved with the holes, and is as it was after a new start.

## People with a daily routine

`das_residents` moves people through their day. A text says who is where at which hour:

```text games/farreach/shared/story/farreach.routines
routine 2 fitter spread 15
  7:00 at bench or stores
  12:00 at rest
```

1. Give the place a `Walkable`, so that `das_paths` finds the way. This also works on a ship or a station that players build and break.
2. Put a `Post` wherever there is something to do. Its spot says where to stand and which way to look. Give it an `owner` if it is somebody's own bed.
3. Give people a `Resident` with the number of their routine, next to a `Spot`, a `Walker` and `Legs`.
4. In every tick, find ways, let everyone live, and walk. You say what hour it is:

```rust games/farreach/server/src/crew.rs
// On the station from floor to floor, and on a planet over the land.
das_treks::plan(world);
let mut wishes = live(world, &ROUTINES, Now { hours, people: &people, near: NEAR }, seconds);
das_paths::make_way(world, &mut wishes);
walk_all(world, &wishes, seconds);
```

`make_way` lets people walk around each other. It works for any list of wishes, as for the crowd in `games/square`.

The browser reads `Doing` to show what somebody is busy with. Where no player is near, people still get everywhere in time, but do not walk step by step. If somebody has to do something else, such as talk or flee, call `call_away`. `cargo das look why e45` says where they are going, and what is in their way.

## Ways over open land

`das_treks` finds the way over land with a recipe: around cliffs, lakes, trunks, ships and what people dig, on a plain or halfway around a planet.

1. Register it on the server with `das_treks::register(world)`.
2. In every tick, call `das_treks::plan(world)` in place of `das_paths::plan(world)`. It does both, so the same people can walk through a building and over a planet.
3. `go`, `follow` and `stop` of `das_paths` stay as they are. So do routines: see `games/farreach/server/src/rangers.rs`, where two rangers walk from hilltop to hilltop.

What somebody can do comes from their `Legs`: how steep they climb, how high they jump, whether they swim or cling. Swimming counts five times as long as walking.

- A long way over land that nobody asked about before is found over several ticks. Until then `follow` gives nothing to do.
- Only the next 30 m are exact. Trunks and buildings further away are not known yet, so a way through a wall of ships is only given up when somebody stands before it.
- Ways lead through caves and tunnels too, also those that people dig, and only where a whole body fits. From one cave to another they go over the open land.
- A cave of more than about 5,000 square metres is only searched in part.
- In our tests on wild land with caves, 1 person of 94 was still far from the goal after two minutes.

## Animals in the browser

`parts/figures` moves the legs of anything with four of them. Hooves stay where they stand, also on slopes, and the head goes
down to graze. The model needs the bones and the four spots that `Frame` lists, as `games/farreach/client/models/grazer.model` has.

```rust games/farreach/client/src/animals.rs
let does =
    Does { velocity, grazes: animal.mood == mood::GRAZE, stalks: animal.mood == mood::STALK };
let down = |from: DVec3, to: DVec3| ground(spot.place, from, to);
let bones = self.all.show(frame, who, (&spot, does), seconds, down);
```

## Animals that hunt

A pack is a herd whose `Species` has a `Hunt`. Start from `Species::PACK`, and call `das_herds::settle` for it as for any herd:

1. `Hunt.kind` is the kind that it eats, by its place in your list of species.
2. A hungry pack walks towards what it smells, creeps when it is near, and runs at the end. If it is out of breath first, the prey gets away.
3. What it catches gets a `Killed` and lies there while the pack eats. `Caught` tells your rules about it.
4. `mood::STALK` tells the browser to draw it low. `Frame::lies` gives the pose of one that lies dead.

`cargo das look why e12` says whom a hunter follows, or what an animal runs from.

## Behaviour as data

`das_behaviours` lets a text say what something does. It is for whatever there are many kinds of, and for what a seed invents. Code is better for rules of the whole game and for what is one of a kind.

```text games/rooms/server/yard.behaviours
kind guest
  set pace 1.4 to 2.6          // metres a second
  set curious 0.2 to 0.8       // in which share of all times it cares about a player
  row make-way if near player 2 do flee 3 for 0.4
  row greet if near player 3.5 if sometimes curious 12 do look for 2
  row tag-along if near player 11 if sometimes 0.15 30 do go-to 4 3
  row stroll do wander 24 pace
```

- **The first `row` whose conditions all hold is what it does.** So put danger first, needs after it, and last a row without a condition.
- `set` is a number of its own. The seed of each one picks it from the range.
- `need hunger fills 300 to 500` grows in so many seconds. `if wants hunger 0.7` asks for it, and `meets hunger 10` in a row brings it back down in 10 seconds.
- `for 2` keeps it at a row for at least 2 seconds, unless a row above has its turn. Conditions let go a little later than they began, so nobody turns back and forth at an edge.
- `kind wolf-pup like wolf` has all that the wolf has. Its own rows come first, or take the place of those with the same name. `without hunt` drops one.

Things need no body and no rows. `when` says what happens after something else, step by step:

```text games/rooms/server/yard.behaviours
kind springboard
  when near anyone 0.9 do glow 5 wait 0.25 do glow 0.4 if near anyone 1 do push 9 0 again 1.5
```

Events are `used`, `hit`, `made`, `starts flee`, `near person 3`, `every 5`, and what your game tells with `das_behaviours::happen`. After an `if`, the rest only happens when it holds.

1. Register it with `das_behaviours::register(world)` in `Game::register`.
2. Say what your game adds: whom to look for, effects such as `glow`, and conditions. Everything else is in `ASKS`, `GOES` and `DOES`, which `cargo doc --open -p das_behaviours` shows.

```rust games/rooms/server/src/lib.rs
const WORDS: Words = Words {
    groups: &["player", "anyone"],
    does: &[Word { name: "glow", takes: &[Takes::Number], says: "shines so brightly" }],
    ..Words::NONE
};
```

3. Give something a `Behaves::new("guest", seed)`, and a `Walker` and `Legs` if it walks.
4. In every tick, call `das_behaviours::live` and then `walk_all` with its wishes. Your own effects come back as orders. If you use `das_combat`, call its `apply` after `live`.

`cargo das look why e12` says which row something is in and why. `das_behaviours::explain` goes through all rows.

### Creatures from a seed

The same kinds can be made as values, and checked like a text. `Book::text` writes them down, to see what came out. In `games/farreach/server/src/fauna.rs`, the seed of a planet picks tempers, sizes, colours and speeds:

```rust games/farreach/server/src/fauna.rs
let flee = Row::new("escape", call("flee", ["quick"]))
    .when(call("near", [names[hunter].as_str(), "18"]))
    .lasts(3.0);
```

- Kinds can look for each other by name, so hunters and prey need nothing else.
- `das_behaviours::number(world, book, who, "size")` gives a number that a kind has with `set`, for whatever your game makes of it.
- `suits` in `Around` says where creatures can live. They go around everything else.
- Try many seeds in a test, as `every_seed_makes_creatures_that_can_live` does.
- Further than 240 m from everybody in `watch`, creatures stand still and only think every 4 seconds.
- Where the place has a `Walkable`, `go-to`, `home` and `wander` find ways with `das_paths`. Elsewhere creatures walk straight, and around what does not suit them.

## Birds

`parts/birds` gives flocks that circle, land, sit through the night, and fly up when somebody comes near. They are only for the picture, so the server does not know them and nobody can shoot them. Still everybody sees the same birds in the same places, because the seed and `session.time(now)` say where they are.

1. Make `Wings` from a model with the bones `body`, `head`, `tail`, and on both sides `wing` and `tip`. `games/valley/client/models/bird.model` is one.
2. In every picture, call `Flocks::scare` for whoever walks about and for loud noises, and then `Flocks::show`. You say where the ground is, and where birds do not live.
3. `Flocks::left` says where a flock just took off in fright, for the sound of wings.

`Birds` says how many there are, how high they fly, and how long they sit.

## Animals to ride

`das_herds` brings herds to where people are. Anything with a `Walker` and `Legs` can also be ridden:

1. Give people a `Rider`, and the animal a `Saddle` that says where the rider sits.
2. In `Game::act`, call `get_off` when the player asks, or tell the server what they want to get on. `saddle_near` finds it. Only the server calls `get_on`.
3. Call `ride` first, and `walk` only if it returns false:

```rust games/farreach/shared/src/lib.rs
if !das_movement::ride(world, player, &wish, seconds) {
    walk(world, player, &wish, seconds);
    sweep_along(world, player, seconds);
    world.tell(Walked { player, wish });
}
```

   `sweep_along` is Farreach's own: air that rushes out of a hole pulls people with it.

4. On the server, call `own_what_is_ridden` in every tick. Then the rider's browser guesses the ride, and it answers at once.
5. Also there, call `das_herds::tame` for whoever got on. The animal leaves its herd and comes along when they walk away. It is gone soon after they are.

A rule that puts a rider somewhere else calls `let_go` first. In Farreach, people who keep low are not noticed, so that they can get close.

## Doors

`das_doors::spawn` puts up a door of two leaves in an opening. It stops people, shots, sight and light while it is shut.

1. Call `das_doors::register` in `Game::register`, and `spawn` on the server with the middle of the threshold and the size of the opening.
2. Give both `leaves` a look: a `Shape` for each, or draw your own model wherever there is a `Leaf`.
3. Call `advance` in every tick, with everyone who can open doors.
4. Set `powered` to false when the power is out: then the door stays as it is, and somebody has to stand at it to push it open slowly. `locked` keeps it shut, and paths lead around it.

Paths from `das_paths` lead through doors. Questions of your own do so with `What::layers(layer::SOLID).without(layer::DOOR)`.

## Things that go wrong

`das_incidents` makes a world feel alive: a pipe bursts, a door jams, the power fails. A text says what can happen and how often, and the game says where, and what it does.

```text games/lowlight/shared/lowlight.incidents
pace
  every 55 to 100      // seconds from one to the next
  most 2               // never more at once

incident pipe
  weight 3             // how often it is chosen, next to the others
  after 70             // not in the first 70 seconds
  warns 4
  lasts 70
  fix 5                // seconds of work to mend it
```

Also: `again 60` for a pause after the last one of its kind, `alone` for something large that nothing else may disturb, and `punctual` for what comes as soon as it may, instead of by chance.

1. Call `das_incidents::register` in `Game::register`, and `begin` on the server when a match starts.
2. Call `advance` in every tick, with a function that says where each kind can happen now. If it gives nothing, that kind is not chosen.
3. Do what follows from the news it gives: `Warns`, `Starts` and `Ends`.
4. If somebody can mend it, call `mend` for whoever works on it.
5. In the browser, every `Incident` that is near is an entity with a `Spot`. Show something from the warning on, so that nobody is surprised without a chance.

`cause` makes one happen now, for a story or a test.

## Another level each time

`das_placing` decides what goes where, so that no two matches are the same and all of them are good. A text sets the rules, and chance does the rest. It knows nothing of the things themselves: the game lists spots with tags, and gets back which of them are taken.

```text games/lowlight/server/secret.rules
put ore
  at room                // only spots with this tag
  count 12
  in home 2              // both homes always have some
  in hub 1
  even ours theirs 2     // both sides have about as much of it near to them

put sealed-door
  at doorway
  not near-home
  count 6 to 9
  in hub 1 to 2          // at least one there, and never more than two
  apart 14               // metres from one to the next
```

Also: `from ore 10` for the distance to something that comes earlier in the text, and `likes hall 3` for spots that are chosen three times as often.

### Does everything fit?

A map that is made by rules has thousands of things in it, and nobody walks past all of them. So `das_placing::FitRules` looks at every one. A text says what each kind needs around it:

```text games/lowlight/shared/lowlight.fits
fit beam
  touch -1.08 -0.2 0
  touch 1.08 -0.2 0

// On a wall, with nothing before it.
fit bay*
  touch -0.9 1.4 0.1
  touch 0.9 1.4 0.1
  clear -0.9 1.2 -0.34 to 0.9 2.0 -0.14
```

| Rule | What it finds |
|---|---|
| `touch 1 0 0` | An end in the air, or a thing that floats. The point has to be a little inside of what it touches |
| `clear -1 0 0 to 1 2 0` | A wall or a thing that stands in it or before it |
| `rim`, `rim 0.1` | A slab whose edge hangs in the open, such as a roof that sticks out into a room. The number is how many metres of it do not matter |
| `anywhere` | Nothing. Without any rule a thing is told as wrong, so new ones cannot be forgotten |

Points are as the thing sees them: X right, Y up, its front to -Z. Put it in a test over many matches, as `everything_fits_where_it_is` in `games/lowlight/shared/src/map.rs` and `games/rooms/server/tests/fits.rs` do. `told` makes a short list of what is wrong and where.

It only knows the points that a rule names. It does not say whether something looks good.

1. Read the text once with `PlacingRules::read`. A mistake is told with its line.
2. List the spots: where each is, its tags, and a `number` of your own to find it again.
3. Call `solve` with a number for this match. The same number always gives the same level, so a browser can work it out by itself from one number.
4. Forbid what no rule can say with the last argument. Lowlight asks there whether one can still get everywhere.
5. Test a hundred numbers. If rules cannot be kept, the error names the rule and where it lacks spots.

Spawn what comes of it as entities with a mark of your own, and despawn those when the next match begins. See `games/lowlight/server/src/chance.rs`.

**Keep secrets apart.** Whatever a browser can work out, a player can read. Lowlight sends the number for what lies about, and keeps that for ore and doors, because it depends on where the other side lives.

## Asteroids that can be dug

Give a place both a recipe and a `Mass` with an `inertia`. Then it flies and turns as fast as you like, people stand on it and dig, and walls, ships, loose things and other asteroids push it as they would push anything else that heavy. See `drifter` in `games/farreach/server/src/lib.rs`: a rock near the station, with its own small `pull`. A `Place` without a `Mass` moves too, but nothing stops it.

## Limits today

- Lakes and seas always stand as high as the recipe says, also below a dam that keeps a river from them. A river that runs into another one does not change that one. A lake is round with an uneven shore.
- Behind a dam the water is about three metres wider on each side for each metre that it rose. The land hides what is too much, so in a very wide valley the edge can be seen. Where it runs over or around a dam, no water is drawn on the dam itself.
- What people dig below the level of the sea stays dry until water finds a way in. Caves that the recipe makes are full of sea below its level: lay those that should be dry higher. The sea is only left out of the 64 nearest holes that go through its level, up to 600 m away.
- Water runs into caves and tunnels down to 120 m below the open ground, through every gap of at least 25 cm. Air that has no way out holds it back, and gives way as air does: 10 m under the surface half of it is left. It does not bubble out through water.
- An asteroid that can be dug feels what hits it from outside, and what lands on it or pushes against it from inside its `Inside` box. A ship can so push an asteroid away.
- Land is at least 100 m across.
- One world runs in one server program.
