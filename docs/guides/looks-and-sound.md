# Looks and sound

## The simplest picture

Everything with a `Shape` is drawn, and every `Lamp` gives light. That is enough to build a whole game and find out if it is fun. `Surroundings` on a place sets the sun and the air.

Three numbers in it make a sky that looks real over flat land: `air: 1.0`, `clouds: 0.3` and `rain: 0.0`. The colours follow from how high the sun is, so an evening is only a lower `sun`. The clouds go with the `wind` and throw shadows, and rain makes puddles. All of it is data on the server, so a rule can change the weather or move the sun. Try it while the game runs: `cargo das edit e1 Surroundings.sun=0.9,0.05,0.3`. A planet gets its air and clouds from the recipe of its ground instead.

## Models

| You have | Do | Look at it |
|---|---|---|
| Nothing yet | Write a `.model` text, such as `games/lowlight/client/models/warden.model` | `cargo das shot model=path/to/a.model` |
| A glTF file | `cargo das import games/NAME/client/assets/things.pack chair=chair.gltf` | `cargo das shot pack=things.pack shape=chair` |

- One pack is one download, and arrives while people play already. Keep it small: `most=16000` limits the triangles of each shape.
- Bones and recorded movements come along. `das_motion::Player` lets one flow into the next.
- What people bump into is the `Collider`, not the picture. For something larger, such as a rock or a ruin, add `solid=games/NAME/shared/things.solids` to the import. It fills each model with up to 24 boxes (`boxes=40` for more) and says how far off they are. `das_physics::Shapes` reads that file on both sides, and `placed` gives the boxes for a place's list of `Solid`s. `prepare` in `games/rooms/shared/src/lib.rs` shows how. For stones that grow on a planet, give the same file to `das_ground::Scans`, as `games/farreach/shared/src/lib.rs` does where it registers its components.
- Check the licence of what you bring in, and write it beside the pack.

**Make models as fine as they need to be up close.** Every model gets coarser levels by itself, and the engine draws the one
that is off by less than a pixel. So there is no distance to choose, and a level that changes cannot be seen. `cargo das shot
model=...` lists the levels, and `?report=1` on a page says how many triangles a picture has. What is
behind something else is left out by itself. `?hidden=turns` draws it for 5 of every 10 seconds, to see what that saves.

## Mirrors and metal

There is nothing to switch on. A smooth surface follows rays through the scene and shows what is there, also what is behind
the player or around a corner. The rougher it is, the softer that gets. `cargo das play gallery` shows it.

- For a mirror, use a smooth metal: roughness under 0.05. Polished stone or wet floors are around 0.1 to 0.3.
- **The player's own body** is not drawn before their eyes, but it should be in mirrors and in shadows. Give it to the scene with
  `hidden: true` on the `Body`, as `games/gallery/client/src/lib.rs` does. With a lamp in their hand, add `casts: false`, or the
  body stands in its light.
- Mirrors rougher than 0.10 are followed at half size, and smoothed over their neighbours and the pictures before. So a floor or ice costs a quarter of what a clear mirror does.
- Rays use a coarser level of a model, with about 3,000 triangles. `Renderer::mirror_as` picks another for your own meshes.
- Trees and other copies are not in there, and nothing that is further than 90 m from the mirror.

## People

`parts/figures` makes a body of anybody who walks. Feet stay where they stand, also on slopes and stairs, hips dip, arms swing,
and the head looks where the eyes look. People can also work with their hands, ride and float. It needs no recorded movements,
and fits every model with the right bones: its first page lists them, and an error names the one that is missing. Copy
`games/farreach/client/models/suit.model` to begin.

```rust games/farreach/client/src/people.rs
let bones = self.figures.show(&self.build, who, &Now { spot, walker, act }, seconds, ground);
let faces = self.figures.turn(who).unwrap_or(spot.turn);
let turn = turn * spot.turn.inverse() * faces;
let hidden = who == session.me && das_scenes::watched_by(world, who).is_none();
let body = Body { id: who.to_bits(), at, turn, tint: suit.color, hidden, ..Body::default() };
self.loaded.show(scene, body, bones);
```

### Faces

`das_motion::Face` makes a face live: both eyes look at the same point, jump and rest as eyes do, lids blink and go along, the
mouth forms what is said, and moods mix. A model needs bones `eye.r` and `eye.l` on its `head`, and may have `lid`, `low` (the
lower lid), `brow` and `corner` (of the mouth), each with `.r` and `.l`, and `jaw` and `lip`. `games/farreach` has the keeper
to copy from: `client/models/keeper.model` and `client/art/keeper.py`.

```rust games/farreach/client/src/people.rs
keeper.face.step(&keeper.rig, looks_at, &keeper.mood, seconds, &mut bones);
```

- **A crowd from one head:** `Face::new(id).with(Features::of(id))` gives everybody their own nose, chin, cheeks, jaw, brows and
  mouth, and the same person always gets the same ones. The model needs the lines of `FEATURE_BONES` in
  `tools/art/blender/das_people.py` before it is baked. `games/square` does it.
- `face.say(text)` moves the mouth for as long as a person needs to say that.
- `Mood::read("joy 0.5")` takes the words that a story has after `feels`: `part thanks "That will do." feels joy 0.5`.
- Eyes turn 34 degrees to a side at most. Turn the head or the body for more, as the keeper does.
- Give the skin the material `flesh` in Blender: light goes into it and comes out red. Any material does that with
  `made["soft"] = 0.8`.

`tint` colours paint and cloth. Where a skin says it is metal, the metal keeps its own colour.

## Materials in layers

A `paint` line of a model can name a pattern, such as `concrete`, or a material in layers, such as `hull` or `mossy`. In those,
paint rubs off at sharp edges, dirt gathers in hollows, and snow, moss or dust lies on whatever is up at the moment. Bricks and
cobbles really go in. The engine finds edges and hollows by itself when it makes the model.

```text
paint plate 0.66 0.68 0.66 rough 0.45 material hull
```

`crates/model/materials/standard.materials` has all of them, and explains at the top what each line does.
`cargo das shot materials=all` draws every one on the same shape, and `materials=hull,mossy` only some.

**Your game's own** are two or three lines each, in a file beside its models. Lowlight's creatures wear these:

```text games/lowlight/client/looks/lowlight.materials
# Light goes into it and comes out red.
material meat on flesh
  dirt 0.55 color 0.16 0.02 0.03 rough 0.25
  coat 0.35
  soft 0.7
```

Hand the file over in `View::start`, before the models that use it:

```rust games/lowlight/client/src/lib.rs
models
    .add_materials(include_str!("../looks/lowlight.materials"))
```

- One with the name of an engine's material takes its place in your game.
- `cargo das shot materials=my.materials` draws yours, and `model=my.model materials=my.materials` a model that wears them.

## Marks on surfaces

Holes, soot, blood, cracks, leaks, tracks and painted signs go into `scene.marks`. A mark is a box, and every surface in that box
wears it, around corners and over steps. It has its own relief and shine, and the surface still shows through.

```rust parts/effects/src/lib.rs
scene.marks.push(das_render::Mark {
    kind: mark.kind,
    at,
    size: [mark.size; 2],
    deep: mark.size.max(0.08),
    color: mark.color,
    alpha: mark.alpha * ((50.0 - mark.age) * 0.2).min(1.0),
    way: turn.turn(mark.way),
    turn: mark.turn,
    seed: mark.seed,
    ..das_render::Mark::default()
});
```

`at` is on the surface and seen from the eye, and `way` is where the surface faces. `das_effects::Effects::mark` keeps them for you, also on ships that move. `cargo das shot marks=all` draws every kind. Clear mirrors show the 64 that look largest from where the eye is. Rough ones show none.

## The mood of the picture

The engine finishes every picture like a camera would: it evens out bright and dark parts, adds small shadows where things
touch, and lets what moves leave a trace. Nothing has to be switched on.

A **look** changes the mood. In `View::show`, `scene.look.wear("film")` is all it takes. There is plain, film, golden, cold,
dark, night, faded, harsh, dream and grey.

- **Try one without changing the game:** add `?look=night` to the address of the page, or `look=night` to `cargo das shot`.
- **Is it lit well?** `cargo das browser` says for each `shot` how bright it is, how much is lost in black or burnt white, and
  what is wrong with it. Then ask where the light comes from:

  | Address | Shows |
  |---|---|
  | `?look=heat` | How bright everything ends up. Violet is black, blue is dim, green is seen best, yellow is bright, red is burnt |
  | `?look=lamps` | Only lamps and the sun, on grey |
  | `?look=bounced` | Only what surfaces and the sky throw back. If this alone fills a room, it looks flat |
  | `?look=mirrored` | Only reflections |
  | `?look=air` | Only lit dust. If it is bright in the middle of the picture, it hides what is behind it |

  A dark room is good when a few strong lamps with colours of their own leave a third of it black, and something is in front of
  the light.
- **Lamps that live:** `flicker`, `swing`, `turns` and `cable` of `das_game::Lamp`. Nothing is sent for them, and shadows follow.
- **Make your own:** write lines like those in `crates/render/looks/standard.looks`, read them with `Look::read`, and use
  `scene.look.put_on(&look)`. `Look::between` goes slowly from one to another.
- **Focus:** `scene.look.soft = 12.0` and `scene.look.focus = 3.0` keep what is 3 metres away sharp and blur the rest. That
  is for menus, portraits and films. In a fight it is in the way.
- **Some people get sick from traces.** Give them a setting that makes `scene.look.trace` 0.

| Line | What it does | Plain |
|---|---|---|
| `even 0.3` | Brings bright and dark parts together, from 0 to 1 | 0.12 |
| `contrast 1.2` | More than 1 makes dark parts darker and bright ones brighter | 1.17 |
| `warm 0.5` | From -1, ice, to 1, candle light | 0 |
| `tint`, `dark`, `bright` | Red, green and blue of everything, of the dark parts, and of the bright ones | 1 1 1 |
| `colour 0.6` | How strong colours are. 0 is grey | 1.05 |
| `glow`, `corners`, `grain`, `sharp` | Light around bright things, darker corners, film grain, sharpness | 0.05, 0.35, 0.012, 0.12 |
| `trace 0.3` | How long the shutter is open. What moves gets soft | 0.3 |
| `focus 3`, `soft 12` | Metres to what is sharp, and how soft the rest is | everything is sharp |

## Banners, flags, capes and curtains

`das_motion::Cloth` is cloth that hangs, blows, lies on things and never stretches. It runs in the browser and is only for the eye, so nothing of it is sent.

1. Say how it was cut and where it is held:

```rust games/lowlight/client/src/hangings.rs
            let sheet = Sheet {
```

2. `cloth.mesh(6, look)` makes its form, once. `look` gives the colour at a part of its width and length. `None` is a hole, and `at` moves the hem.
3. In every picture, call `cloth.step(at, turn, &around)`. `Around` has the seconds, gravity, the wind, and what it lies on: `solids` for arms, legs and people who brush past, and `floor`.
4. Draw it as a body with `cloth.bones()`.

- `gathered` pulls it together where it is held, so that it falls into folds. A banner has about 0.1 and a curtain 0.4.
- A flag is `Held::Side`. A cape is `Held::Top` and follows the chest bone of whoever wears it. Give their arms and legs as `solids`.
- `blast` throws it. `let_go` and `hold` take down what hangs.
- Twenty banners with 187 points each took 2 ms on one core (i7-10700K, 2026-12-17). Do not call `step` for what is far away: it keeps hanging as it was.


### Many recorded movements

Bodies walk without any recordings. If you have some, a library picks the moment that fits best, ten times a second. So nobody has to say which movement follows which.

1. Import them with `cargo das import`. If they were made for other bones than those of your model, call `fit(&take, &their_bones, &our_bones, &[("Hips", "hips"), ("LeftAnkle", "foot.l"), …])` for each: it follows other lengths and another resting pose, and feet that stood still stand. A minute takes about 7 ms. Useful are: rest, walk, run, sideways, backwards, starting, stopping, and turning to both sides. A way that nobody recorded slides: a diagonal run is no run to the side. Look at the speeds that the import prints. For a run on the spot, it is the speed of the foot on the ground.
2. Make the library once: `Library::new(&rig, hips, chest, [right_foot, left_foot], takes)`. For each take, say whether it loops. The chest says which way a body faces, because whoever runs sideways turns the hips.
3. Give each body a `Chooser`. In every picture: `chooser.step(&rig, &library, &Wanted::new(speed, wished_speed, faces), seconds)`. All three are seen from the body, and ahead is -Z.

200 bodies that choose from ten minutes take 0.8 ms for each picture (i7-10700K, movements made by formula with 3 bones). The game samples do not use this yet, because we have no recordings in the project. A trial with 11 minutes of a real person, 19,731 moments at 30 a second, needed no tuning. Ask only for speeds that somebody recorded: that person ran at 1.4 m/s, and at 3 m/s the feet slid. Before a game with it is sold, a lawyer should look at [one patent](../components.md#animation-m1-to-m2).

## Hair

`das_motion::Hair` is made of single hairs that hang, swing, blow and lie on heads and shoulders.

1. `Hair::grow(&Cut { long: 0.2, ..Cut::START }, &skin, color, seed)` gives the hair and its mesh, once. `skin` has a point and the way it faces for each hair: 3,000 to 6,000 are enough for a head. For a head from Blender, `roots("../models/NAME.hair", face, 5000, where)` in its art script writes them, and `Hair::roots(include_str!(..))` reads them. `games/farreach/client/art/keeper.py` does so. `Cut` says how long, stiff and curly it is, and how it was combed. Give long hair a parting with `parted: 0.9`, or it hangs over the face.
2. In every picture, call `hair.step(at, turn, &around)`, with the head and shoulders as `solids`.
3. Draw it as a body with `hair.bones()`.

### Soft things

`das_motion::Soft` is flesh, jelly or a full sack. It wobbles when it is hit or moved, and bulges where nothing presses on it. What people bump into stays as the server says.

1. `Soft::new(&Flesh { low, high, swings: 3.0, ..Flesh::START })` for the box around it. `hold` says which points have grown onto something.
2. `soft.bind(&mut mesh)`, once, for any mesh inside of the box.
3. `soft.hit(from, speed, radius)` when something hits it, and `soft.step(at, turn, &around)` in every picture. While `moves()` is false you can leave that out.
4. Draw it as a body with `soft.bones()`.

## Sounds

Sounds are text as well, so they need no download. What one hears often and close by, such as steps, is better as a [recording](#recordings):

```text
sound gather vary 0.04
ring for 0.4 loud 0.25 fade 10 from 880
ring at 0.07 for 0.5 loud 0.2 fade 8 from 1320
```

Each line is a layer. `tone`, `noise` and `ring` are for machines, menus and music. For everything that one could touch, use the kinds that follow how things really sound:

| Kind | For | Choices |
|---|---|---|
| `struck` | One thing hits another | `stuff`, `size` in metres, `hard` from 0 to 1, `many` bounces |
| `grains` | Debris, gravel, shards | the same, `many` pieces, `rough` for all at the beginning |
| `scrape` | Sliding, bolts, zips | `stuff`, `size`, `hard`, `rough` for how much it catches |
| `blast` | Shots and explosions | `size`: 0.1 pistol, 0.2 rifle, 1 grenade, 3 and more a ship |
| `voice` | Creatures and people | `from` and `to` a pitch, `size` (1 is a person), `mouth 0.2 0.8`, `rough` for a growl. With `many 11` it talks: eleven syllables in phrases, in no language. Nine of them at once are a crowd, see `games/square/client/sounds/square.sounds` |
| `air` | Wind, steam, engines, water | `from` a pitch, `rough` for gusts |

`stuff` is steel, sheet, glass, wood, plastic, stone, concrete, earth, flesh or bone. A sound with `vary` has four different takes, and never plays the same one twice in a row.

### Recordings

1. Put WAV, FLAC or OGG files into one file for the game. Say where they are from, because nobody will know later:

   `cargo das import games/mine/client/assets/mine.clips source="Ann Example, example.org/steps, CC0" step_stone_1=a.wav step_stone_2=b.wav rate=24000 wind=long.ogg@3-20`
2. Call `page.load_clips("mine")` where the view loads its sounds.
3. Use them as layers, together with any others:

```text
sound step_stone vary 0.06
recorded step_stone loud 0.7
grains for 0.1 loud 0.04 stuff stone size 0.01 many 8

sound wind loop
recorded wind for 24 loud 0.4 low 5000
```

- `recorded step_stone` takes `step_stone_1`, `step_stone_2` and so on in turn. Four versions or more stop steps from sounding like a machine.
- `speed 0.8` plays one slower and lower. All else that a layer can have works too: `at`, `rise`, `fade`, `low`, `high`, `drive`.
- A second takes 26 kB, or 13 kB after `rate=24000`, which is enough for wind and water. `@3-20` takes only those seconds.
- Versions of one name keep how loud they are to each other. The loudest becomes as loud as there is room for.
- They arrive after the game has started. Until then their sounds are silent, and all others can be heard.

**Listen to them:** `cargo das hear games/NAME/client/sounds/NAME.sounds` makes a page with a button for each sound, and pictures and numbers for agents, who cannot hear. While a game runs, the last of its numbers says how loud it was and how it echoed.

**Hear the whole game:** `cargo das browser NAME a '' '' 'wait 10; click; listen; down KeyW; wait 5; heard walk'` records what a player's loudspeakers would get, without a sound in the room. It says how loud that is by the standard of broadcasters, how the pitches are spread, and what a player would complain about. `cargo das hear a.wav` does the same for any recording.

`crates/sound/src/lib.rs` lists all words. The view loads them once and plays them by name:

```rust games/blank/client/src/lib.rs
page.play("gather", Heard { pitch, ..Heard::from(eye.turn.inverse().turn(at)) });
```

For what goes on, such as an engine, write `loop` after the name in the text: `sound hum loop`. Then call `page.keep_playing(id, "hum", heard)` in every picture for as long as it should be heard. The `id` is any number that tells two engines apart.

## Rooms, walls and distance

The part `das_ears` looks around with a few rays, so a cabin, a hall and a plain sound as large as they are:

```rust games/farreach/client/src/lib.rs
let room = self.ears.listen(world, space, eye, now, solid);
self.open = room.open;
page.room(room);
```

Then play what is in the world with `ears.heard(world, space, eye, at, loud, solid)`. It is duller behind a wall and half as dull around an edge. If a doorway leads to it, around up to two corners, it comes from that doorway instead, as loud as the longer way leaves it. If many things make a noise at once, as in a battle, tell `ears.noise(name, at, loud)` of each and call `ears.play_noises(page, world, space, eye, solid)` once in every picture: only the loudest eight are looked at and played. For a sound that goes on, use `ears.steady(world, space, eye, (id, at), loud, solid)` with `page.keep_playing`: it looks for the way only a few times a second. Openings are found at the height of the ear, so not a hatch in the floor. The engine lets far sounds arrive later, and takes away their high parts.

Loud sounds push quiet ones back by themselves: for about a second after a shot at the ear, the hum of a room and the music are softer, but never below a third of themselves. So give each sound the loudness it has in life, and do not turn quiet ones up to be heard in a fight.

To let steps sound like the floor, ask with a ray what is under the foot, and take the sound from its material, as `people` in `games/rooms/client/src/lib.rs` does.

A room sounds real when what hangs in it sounds. `noises` in `games/lowlight/client/src/rooms.rs` lets the nearest duct, pipe and lamp be heard, and the hull now and then.

### Outdoors

The part `das_nature` lets a landscape from `das_ground` sound: birds by day where trees stand, leaves, wind that grows with the height, rain, rivers, and waves from the side where the sea is. It also has a step for every kind of ground, and one for metal. How to use it stands at the top of `parts/nature/src/lib.rs`. Its recordings are in `games/valley/client/assets/valley.clips`, which a new game can copy: all are CC0.

## Music that follows the game

Music is a score in text, played with the sounds of the game. Copy `games/lowlight/client/sounds/lowlight.music`:

```text
part heart plays m_thud loud 0.55 from 0.45
  steps x . . . . . x .
```

- Load it with `page.load_music` after the sounds, and call `page.play_music(Some("station"), tense, now)` in every picture.
- `tense` is from 0 to 1. A part with `from 0.45` joins there, slowly. Another piece starts with the next bar.
- `Piece::read` in `crates/sound/src/music.rs` explains all words. Make instruments with notes at 220 hertz.

## Captions, text size and colours

- A line `says A door opens` under a sound makes it a caption. `data-list="captions"` in the page shows them, with the side they come from.
- `data-keep="NAME"` on a slider or checkbox is kept, and CSS sees it as `--kept-NAME` and `[data-kept-NAME="1"]`. Lowlight's page does text size, captions and other colours with that alone.

## Other languages

Write the game in English. Another language is a text file with two lines for each text, such as `games/lowlight/client/words/lowlight.words`:

```text
language de Deutsch
Buy weapons
  Waffen kaufen
Growing. {1}%
  Wächst. {1} %
```

- Load it with `page.load_words`. The page then speaks the browser's language, or the one the player chooses from `data-list="languages"`.
- `{1}` to `{9}` stand for numbers and names, and may change places. Give each sentence of the page an element of its own, or it is translated in pieces.
- Put `translate="no"` on what shows players' names.
- Copy the test `everything_is_translated` from `games/lowlight/client/tests/plays.rs`. It names every text that a language lacks.

## A camera behind the player

`das_cameras` has `Follow`, for people and vehicles, and `Shake`. The camera moves in when a wall would come between, and goes back
slowly:

```rust games/rooms/client/src/lib.rs
} else if self.from_behind {
    spot = self.follow.spot(&session.world, &spot, session.me);
}
```

Call `follow.step` in `show`, and let `View::sees_itself` say that the player's own body is drawn. Press V in Rooms to see it.

With `swaps: true` it looks past the other shoulder where this one has no room, as in a door. It can also follow somebody else, such as for players who wait to return: see `games/lowlight/client/src/watching.rs`.

For those who only watch, `Director` finds where something happens. Give it everybody it may show, with their side and how busy they are. It goes to opponents who see each other, stays for at least four seconds, and cuts at once when somebody is gone:

```rust games/rooms/client/src/lib.rs
director.step(&session.world, &others(session, now), self.seconds);
```

Press B in Rooms to see it. In Lowlight, `do watch fight` shows both sides, for films.

## Film it

Every game has a camera in nobody's eyes, for trailers and pictures. The page tells it what to do, with `data-do` or with `do` in `cargo das browser`:

| Say | It does |
|---|---|
| `camera at 0 2 5 to 0 1 0` | Stands there and looks there |
| `camera at 0 2 5 to 0 1 0 \| 4 at 6 2 5 to 0 1 0 wide 40` | Is at the next point after 4 seconds, and goes smoothly through any number of them. `wide` is degrees from top to bottom |
| `camera with e12 from 0.6 1.9 2.4 to 0 1.5 -4` | Goes along with something: to its right, up and back. `me` is the player |
| `camera off` | Back to the player's eyes |

While it films, the page over the picture is gone, and the player's own body is drawn. In `show`, ask `self.looks_from(session, now)` and not `self.camera(...)`, or people are drawn in the wrong place. `session.film.is_some()` says when to leave out what only the player sees, such as hands.

The browser gets what is near the player, and not what is near the camera. Put the player's body there first, with `tell edit me Spot.at=...`.

A whole film, with cuts, words and sound, is a text with one step in each line:

```
do camera at 0 2 6 to 0 1 0 | 5 at 6 2 0 to 0 1 0
roll                      // records from here
title 3 A quiet morning   // for 3 seconds
wait 5
cut                       // leaves out what comes now
do camera off
wait 2
roll                      // goes on
wait 4
```

`cargo das film games/lowlight/client/films/tour.film` makes `target/reports/tour-film.mp4`, 1920 points wide. All steps of `cargo das browser` work. The first `roll` lets go of the mouse, so click again to go on playing. `bare` takes away the page while somebody plays. A film is a real game in real time, so no two are the same.

## Sparks, dust and embers

Small things that fly about are specks. The graphics card makes and moves them, so there can be 262,144 at once. They bounce off whatever is in the picture, and light and wind reach them. What they are like is text:

```text parts/effects/looks/effects.specks
specks grit like splinters
  burst 16
  lives 0.6 to 1.8
  speed 1 to 4.5
```

- Ready-made: sparks, fire, splinters, dust, embers, steam, splash, snow. `cargo das shot specks=all` draws them, and `specks=embers time=2` draws one after 2 seconds.
- `Bursts::start(name, spot, way, burst)` starts one where something happens, and `Bursts::show` adds it to the picture.
- For something that goes on, put a `Jet` into `scene.jets` in every picture, always with the same `id`.
- They only bounce off what the eye can see. All of them are gone when the eye jumps, or steps into another place.
- They are not sorted, so large thick smoke looks better as a few `scene.puffs`. Those also throw a shadow, in the sun and
  before lamps, on everything and on each other. Behind a wall no lamp lights them.

## Keys, gamepads and touch

A game names what the player can do, and the keys that do it at first. After that it only asks for the names:

```rust games/blank/client/src/lib.rs
Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
Action { name: "run", says: "Run", keys: &["ShiftLeft", "LeftStick"] },
…
right: controls.axis("right", "left"),
ahead: controls.axis("ahead", "back"),
```

- `controls.turn()` says how far the head turns, with a mouse, a stick or a finger. Multiply it by the player's own setting.
- Gamepads work at once, and sticks can be half way. The right stick turns the head like the mouse.
- On a touch screen the left half is the stick and the right half turns the head. Buttons are `data-hold="jump"` in the page. Show them
  with `[data-hands="touch"]`.
- Players choose their own keys in a list with `data-list="keys"`, and the browser keeps them. Lowlight's menu has one.
- `data-text="key jump"` shows the key that jumps now, for the hands that play now.

To try it without holding anything: `cargo das browser rooms try '' '' 'pad PadA; pad; pad StickUp; wait 1; pad; touch 300 600; drag 300 540; wait 1; lift; shot a'`

## The page

Words, bars and menus are HTML and CSS in `client/page/page.html`. You write no JavaScript. The game gives values names with `page.set`, and the page uses them:

| In the page | Does |
|---|---|
| `data-text="ammo"` | Shows the value |
| `data-show="dead"` | Is there while the value is not empty and not 0. `data-show="menu=shop"` while it is `shop` |
| `data-style="--health:health"` | Puts it into a CSS property, for a bar |
| `data-mark="mood"` | Puts it into `data-is`, for CSS such as `[data-is="hurt"]` |
| `data-list="board"` | Repeats its `<template>` for each row |
| `data-do="buy 4"` | A button that tells the game `buy 4` |
| `data-keep="volume"` | A slider that tells the game its value, and remembers it |
| `data-do="invite"` | Copies a link that brings friends to the same world |
| `data-do="forget-me"` | Deletes the player's account |

Call `page.free_mouse(true)` while a menu is open.

Chrome needs about 0.1 s to draw a large display for the first time, and the game hangs meanwhile. Let that happen behind your title screen: give the display `opacity: 0.004` there instead of `display: none`. Lowlight's `page.html` does it. To find such hangs: `cargo das browser NAME try '' '' 'wait 7; watch; do play; wait 3; watched a'`

Until the first picture, the engine shows a loading screen with the name of the game. To give it your own look, write CSS for `.das-loading`, its `h1`, its `.bar` and its `p`. The full shaders come some seconds after the first picture, so mirrors show less until then.

## Is it fast enough?

`cargo das browser NAME try` says how long each part of a picture took on the graphics card. A game that wants 60 pictures a second has 16 ms for all of it. On a slow card the engine draws fewer points by itself and says so. If even the fewest are too many for 8 seconds, it does without rays: mirrors then show only what is in the picture. See your game as such a player does with `?detail=quick`, or as a card that has only 4 ms for a picture with `?room=4`: `cargo das browser NAME poor detail=quick`.
