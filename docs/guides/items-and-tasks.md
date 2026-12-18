# Items and tasks

Three ready-made parts: `das_items`, `das_bonuses` and `das_stories`. Each works alone. Farreach uses all of them: its keeper on the station has two tasks.

## Kinds of things

Weapons, bodies and creatures are easiest to balance as a text, where each says only how it differs from another:

```text games/lowlight/shared/kinds/arms.kinds
kind gun
  Weapon damage 10 every 0.1 ready 0.4 range 60 full_until 25 far_part 0.4 reload 1.5
```

```text games/lowlight/shared/kinds/arms.kinds
kind rifle from gun "Rifle"
  Weapon number 1 spread 1.4 rounds 50 reload 2.2
```

- The words after `Weapon` are the fields of that component. Any component works, also your own, such as `Price` in Lowlight.
- `das_entity::Kinds::read` checks everything, and says which line is wrong and what would do. `get` returns one component of a kind, and `put` gives an entity all of them.
- `without Price` takes away what the one above has.
- Save the file while the game runs, and it plays by the new numbers.
- `cargo das ask kind rifle` says what every value is and where it comes from, because `Rules::answer` in Lowlight passes that on to `Kinds::why`:

```
rifle.Weapon.damage is 10, from gun, games/lowlight/shared/kinds/arms.kinds line 5
```

Keep a number for whatever saved worlds or keys hold, and never give it to something else.

## Items and recipes

They are lines of text:

```text games/farreach/shared/story/farreach.items
item 2 ore "Ore" stack 50 heavy 2.5
make plate 1 from ore 2 seconds 2 at bench
```

Saved worlds hold the numbers of items, so a number never gets another meaning.

- Whoever has a `Bag` can carry things. Only they are told what is in it.
- `give` returns how many did not fit. `take` takes all or nothing. `shift` moves things between slots, also of two bags, such as a chest.
- `make` takes what is needed at once, and `work` says what is ready. Call `work` once each tick. `cancel` gives everything back.
- **Call `cancel` before you keep the bag of a player who leaves.** Else what they were making is lost.

## Trading

Two people swap things, and either everything changes hands or nothing does.

1. `ask(world, who, other)` asks, and the same call from the other side says yes. Your game decides who is near enough.
2. `offer(world, who, slot, count)` puts something on the table. It stays in the bag, and both see it: `Offer` is what somebody gives, `Offered` what they get.
3. `agree(world, catalog, who, version)` says yes to what is on the table. Any change takes back both answers, and an old `version` is refused, so nobody can swap the goods in the last moment.
4. Call `watch` in each tick. It ends trades with people who walked away, and takes back what was used up meanwhile.

`carry_out` in `games/farreach/server/src/keeper.rs` has all of them.

## Values that add up

`das_bonuses::value` works out a number from what it is at first and every bonus on it:

```rust games/farreach/server/src/keeper.rs
["stronger-jets"] => {
    das_bonuses::give(world, player, Bonus { amount: 2.0, ..Bonus::times(value::JETS) })
}
```

`explain` gives the parts of the sum, for a page or for an agent. A bonus with `until` ends by itself.

## Tasks and conversations

```text games/farreach/shared/story/farreach.story
task 1 first-load "Ground under the feet"
  step "Fly down to Cinder, drill, and bring the keeper 10 stones"
    count stone-given 10
  then stronger-jets
```

- The game tells what happened with `tell(world, &STORY, player, "stone-given", 10)`. Every step that counts it goes on.
- Words after `then` and `do` are for your game. Farreach obeys them in `obey`, and a test makes sure that it knows them all.
- An answer can ask first: `if can first-load`, `if on storm-light`, or your own words such as `if has stone 10`.
- The browser shows `answers`. The server asks everything again, so a changed browser cannot say what it may not.

## Cutscenes

`das_scenes` plays a scene from a text: where the camera is, who walks where, who says what and how they feel, sounds, shakes and fades. The start of `parts/scenes/src/lib.rs` has every word.

```text games/farreach/shared/story/farreach.scenes
  cut 6 at 2.6 1.9 -4.4 to keeper view 42
  camera 10.5 at 3.2 2.0 -2.2 to keeper view 34
```

```rust games/farreach/server/src/keeper.rs
let set = Spot { place, ..Spot::default() };
if let Err(problem) = das_scenes::begin(world, &SCENES, "around", set, &[player], &[("keeper", keeper)]) {
    eprintln!("the keeper cannot show anybody around: {problem}");
}
```

- **On the server:** `begin` starts it for everybody who should watch, and `run` once in each tick moves the actors. It gives you the words after `tells`, such as `open-gate`, for your rules. They come also when everybody skips the scene.
- **In `Game::act`:** ask `watched_by`, and let whoever watches do nothing else. `skip` ends it for one player. A scene that says `whole` cannot be skipped.
- **In the view:** `shot` gives the camera, the words and how dark it is, `acting` what an actor does, and `Sounds` what begins to be heard. `show_film` in `games/farreach/client/src/lib.rs` has it all.
- The actors are the real ones, so whoever does not watch sees them walk. They walk through walls if the text says so: look at the scene once with `cargo das play`.
- The browser knows what is near the player, and not what is near the camera. Set a scene where its audience is.

## Calls instead of a chat

`das_calls` lets players talk in set phrases and marks. Nobody can write anything of their own, so nothing has to be watched over, and everyone reads it in their own language. Lowlight's phrases are in `games/lowlight/shared/calls/lowlight.calls`:

```text
call 1 here "Look here" lasts 7 marks
call 3 follow "Follow me" lasts 5
```

- **On the server:** give players a `Caller`, and pass each wish on with `das_calls::call`. You say who hears it, such as one side. In a large match take only those who are near: Lowlight tells the overseer and the 16 nearest. `marks` is for calls about a point: find it with a ray from the eyes, as `say` in `games/lowlight/server/src/orders.rs` does, and do not believe the browser. `mute` stops somebody's calls for one player.
- Nobody can flood the others: four calls at once, then one every two seconds.
- **In the view:** put each `Said` that is announced on a `Board`. Its `shown` has what can be seen now. Add the phrases to your words files.

## Menus

The browser sends what was chosen as one number of the input. See `Order` in `games/farreach/shared/src/tale.rs`. The server checks where the player stands and what they have.
