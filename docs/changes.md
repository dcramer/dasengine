# Changes that games have to follow

Newest first. Each line names what changed, such as `das_server::Rules::arrive`, and says what a game has to do. `cargo das check` fails if something that games can use changes or goes without a line here.

- **What counts:** every public name in `crates/` and `parts/`, how it is called, and the fields of its types. The list is in `xtask/interface.txt`, which the check keeps up to date.
- **What does not:** new names, values that are tuned, how something looks or sounds, and whatever is in `games/`.
- **Saved worlds** and recordings go on after fields came or went. A field that changed its meaning needs a new name.
- **Until the first release** names may still change, but never without a line.

## 2026-12-20

- `das_incidents` is new: things that go wrong now and then, at a pace that a text sets. Nothing to do. See [Things that go wrong](guides/worlds.md#things-that-go-wrong).
- `das_effects::Effects::billow` is new: thick steam or smoke that fills a corner. Nothing to do.
- `das_doors` is new: doors that slide open for whoever comes, and that have to be pushed without power. Nothing to do. See [Doors](guides/worlds.md#doors).
- `das_physics::layer::DOOR` is new, with the bit 8. A game that used this bit for itself takes another one.
- `das_physics::What`: `without` leaves out a layer, and `not` holds it. Code that writes out every field needs `not: 0`, or `..What::layers(…)`.
- `das_game::Surroundings::globe` has land, seas that glint, clouds with shadows, ice at its poles and a red edge where the sun sets, and the sky has a galaxy. Nothing to do. `globe_bands` at 0 is a world with land, and above that one of gas.
- `das_movement::EasedView`: new. Keep one in your view, and the eye glides into a seat or out of a changing body instead of cutting.
- Large puffs of smoke thin out before an eye that is inside of them. A blast nearby no longer turns the picture black. Nothing to do.

## 2026-12-19

- `das_behaviours` is new: creatures, traps, items and devices do what a text says, or what code makes from a seed. Nothing to do. See [Behaviour as data](guides/worlds.md#behaviour-as-data).
- The browser's memory grows in large steps. Nothing to do. It took 10 ms each time and happened several times in one picture.
- `das_asset::Arriving::more_sealed` gives the parts of a file as `Sealed`, still as small as in the file. `Sealed::open` unpacks one, and `more` works as before. `das_render::Pack` unpacks only what a game asks for, so a damaged part is reported when it is needed.
- `Models::pack` gives the same file to whoever asks for it again. It loaded the file once for each call, and kept all of them.
- `das_figures::Act`: has `Aims`, which puts both hands on what somebody aims with, `Figures::kick` and `flinch` move them, and `das_figures::Fallen` is a body that falls limp. A `match` on `Act` needs the new case.
- `das_figures::Beasts::fall` takes the place of `Frame::lies` for the dead, and starts from their last step. `lies` still works.
- `cargo das shot model=a.model fall=3` draws how a body falls.
- `das_ground::layer`: `crags` breaks hillsides into ledges and gullies. Add it as the last line that shapes a land. Lands without it are as they were.
- `das_ground_view`: ground is finer, wears each surface at three sizes, and has grass up to 70 metres away instead of 46. `das_plants` keeps every leaf a third further out. Pages use more memory: Farreach went from 523 to 644 MB on a bare planet.
- `das_render::Light`: has `air`, how much a lamp shows in dusty air, `lens`, for the beam of a flashlight, and `size`, so that a ball of fire does not burn a near wall white. Code that writes out every field needs `..Light::default()`.
- `das_render::Renderer`: `set_clock` and `prepared_at` tell how long its two halves take. The page's numbers now name what the slowest picture spent its time on.
- `Effects::shot` lights the room with about a quarter of the strength it had, because bounced light now adds to it. Nothing to do.
- `das_effects::Flashlight` is as weak as the wall before it needs from its first picture on. It dazzled for half a second when it was switched on. Nothing to do.
- Bounced light follows a lamp within half a second. It took about two seconds before. Nothing to do.
- `das_client::Corrections`: `felt` counts the guesses that were wrong by more than `FELT`, 5 cm. The page's numbers show it. Below that nobody notices.
- Pictures are darker by default: the eye aims lower, `even` is 0.12 and `contrast` 1.17. A game that liked it brighter can write its own look.
- `das_render::Shows` and `das_render::Look`: `shows` is new, for finding out where light comes from. Try `?look=heat`.
- `das_game::Surroundings`: `spin` turns the sky for a station that spins, and `globe` hangs a world in it. `das_render::Globe` and `das_render::Sky` have the same.
- `das_effects::Effects`: `drift` fills the air around the eye with motes, frost or cinders, and `pour` is a pipe that steams or anything else that goes on.
- `das_game::Surroundings`: `haze_outside` at 0 keeps haze inside walls and glass, for a station in space. `das_render::Air` has it as `outside`.
- `das_game::Lamp`: has `flicker`, `swing`, `turns` and `cable`. Code that writes out every field needs `..Lamp::default()`.
- `das_effects::Flashlight`: `lights` says how bright it makes what it points at. It no longer burns near walls white or fills the air before the eye.
- Pictures have more contrast by default: `even` is 0.17 instead of 0.3, and `contrast` 1.08 instead of 1. For the old picture write `(scene.look.even, scene.look.contrast) = (0.3, 1.0)` in `View::show`.
- `das_effects` is new: muzzle fire, tracers, chips, blood, explosions, marks, flashlights, and our own grenades at once. Games with their own can stay as they are.
- `das_dark` is new: how much light falls somewhere, and what a flashlight shows, for rules. Nothing to do.
- `scene.look.wear("dark")` is a new look: what is dark stays dark. Also lower `adapts` in `Surroundings` to about 0.5.
- Models: `das_growth.py` has muscles, veins and blisters, and `das_gear.py` cages of tube, bags, insulators and valves.
- Models: `pipe` in `das_art.py` makes stiff bent tube. `hose` sags between points that are far apart.
- `cargo das hear` and `heard` also find a thin high tone that never stops, such as a small piece of steel in a loop.
- `cargo das browser` fails if a thread of the page crashed, and says with what.
- `cargo das browser` has new steps: `film` for motion, `watch` and `watched` for how the view feels, `listen` and `heard` for the whole mix of sounds. See the skill see-it-running.
- `Rules::MOST_PLAYERS` is 250 if a game does not say otherwise, and was 500. The engine is tested with 250 players in one world. A game that wants more sets it and measures.
- `das_render::KeepUp::needs_quick` and `Renderer::use_quick_detail` are new: a card that is too slow even for the smallest pictures draws without rays. The engine does this by itself.
- `cargo das browser`: `DAS_BROWSER` is the path of another browser built like Chrome, and `DAS_BROWSER_FLAGS` is what else to tell it. Not Edge: it signs in to the Windows user's account by itself, also in an empty profile, and starts to sync.
- `das_figures` and `das_motion::Soles`: people who walk now straighten their legs, keep their heels down longer and let their arms hang, as measured on a person. A game with its own `Gait` for people looks best with a slow stride of about 1.15 m instead of 1.0.
- `person` in art scripts makes better faces: a nose that widens, full lips and brows, and no lumps in the cheeks. It gives the skin of the face, and `grown` makes hair from that. Packs keep the old faces until you bake them again. `das_motion::Hair` needs the new `.hair` file that comes with it.
- `das_motion::Hips` has `leans` and `rolls`. Use `leans(x)` where a game multiplied its lean by `ahead()`: people who go backward lean forward too. `Soles` rolls feet less for who goes sideways, by itself.
- `das_motion::fit` is new: it makes a recording for one skeleton fit another.
- `das_motion::Library::new`: say the bone of the chest after the hips. It tells which way a body faces.
- `cargo das import` measures the speed of a run on the spot only while a foot is on the ground. Import models with such runs again: they said too low a speed.
- `das_client::browser::Helpers::start`: also takes the meshes that need coarser levels. Only the engine calls it, so a game has nothing to do.
- `View::start` runs while the shaders are prepared, so nothing can be drawn yet. `Models::add_mesh` gives a mesh without coarser levels at first, and they follow. Nothing to change.

## 2026-12-18

- `das_motion::Gait`: `lift` is two numbers, for a slow and for a quick pace, and `narrow` says how much nearer to the middle feet come down at a quick pace. Creatures write `narrow: 0.0`.
- `das_motion::Feet::sway`: gives a `das_motion::Sway` with `rise`, `aside` and `ahead`. Turn hips and swing arms with `ahead`, and put the weight over a foot with `aside`. The foot with the offset 0 should be on the right.
- `das_motion::Soles`: new. A game that poses people by itself gives it their legs, and gets feet that come down on the heel and leave over the toes. `das_figures` does that already.
- `das_ears::Ears::noise` and `das_ears::Ears::play_noises`: new. For games where many things make a noise at once. `page.play` with `Ears::heard` works as before.
- Sounds: at most 40 that play once are heard at the same time, the loudest first, and the same one begins at most three times in 0.05 s. Nothing to change.
- `das_movement::Wish`: has `climb`. What has `Legs::clings` holds on to walls only while it is set. Letting go is no longer `crouch`.
- `das_movement`: a body on a wall keeps its `Spot::turn` upright, so its view does not turn over. To draw it on the wall, use `das_movement::clinging`.
- `das_movement::EasedSteps`: new. Keep one in your view and add what it gives to the eye, and stairs no longer jolt.
- `das_combat::Arms`: has `rest_0` to `rest_3`. A weapon is not ready any sooner because another one was in between, and one that was just brought up counts its trigger as not pressed yet.
- `das_combat::Impact`: a burst also tells one for everybody it hurts, after which comes the one with `burst`.
- `das_client::Session::happening`: news that names our own player comes as soon as it is here. All other news still waits for the picture of its tick.
- `das_client::Session::shown`: our own body is turned as the last tick left it, and only which way is up is blended. Add what the mouse did since then, as before.
- Rough mirrors, such as wet floors and ice, cost far less, because their rays are followed at half size. A mirror with a roughness under 0.10 is as sharp as before. Nothing to do.
- `cargo das import` and `cargo das art` put four skins on one picture where nothing is lost by it, so more models fit. Packs that exist stay as they are until you make them again. For more room, give small things a lower `pixels=`.
- People can look along their weapon. `das_combat::Trigger` has `aim`, `das_combat::Arms` has `aims` in place of `spare_a`, `das_combat::Fired` has `aimed`, and `aimed` in `das_combat::Weapon` is the part of the spread that is left then. Without them nothing changes. Code that names every field of a `Trigger` or a `Weapon` writes `aim: false` and `aimed: 1.0`.
- Whoever lands somewhere new no longer waits a second for the birds and the sounds of nature: `Flocks::show` and `Surroundings::listen` look at a little in each picture. If you have your own birds, answer with `shell.field().ground_at(at)`, which is new, and not with `first_surface`: it is a hundred times faster where nobody has been.
- What arrives while people play, such as new ground and finer models, is taken in only as fast as each picture leaves time for. For that `das_client::browser::Helpers::deliver` takes an allowance, and `das_client::browser::take_one` is now `take_some`. `das_client::play` calls both. Nothing to do, unless you wrote your own.
- What falls, pushes or bounces inside something with a `Mass`, such as a crate in a ship, now pushes it the other way. For what lies still nothing changes.
- Water no longer fills a cave whose only way in is from below: the air in it is shut in and holds the water back, less the deeper it is. Dig a shaft to let it out. Whoever swims into such a cave can breathe there.
- `das_treks` is new: ways over natural land, also around planets. Call `das_treks::plan` where you called `das_paths::plan`, and people find their way on land too. Without it, nothing changes.
- `das_paths::Goal` has `put_off` in place of `spare_2`. Nothing to do, unless you wrote out all its fields.
- `das_paths` has `plan_with`, `Finds`, `Asks` and `Answer`, for games with their own kind of ways. Whoever cannot get to their `Goal` now asks again after 10 seconds, not after 2. If yours should try sooner, call `stop` and then `go`.
- Land with a `Mass` meets walls, loose things and other land by itself, as an asteroid should. Before, it flew through all of them. Land without a `Mass`, such as every planet so far, is as before. Nothing to do.
- `das_calls` is new: set phrases and marks that players give each other. Nothing to do.
- `das_ears::Ears::steady` is for sounds that go on, and costs far less than `heard` in every picture. Use it wherever you call `page.keep_playing` with a sound that has a place.
- The skin of people keeps its own colour when a body has a tint, so a red coat no longer makes a red face. If you coloured skin with a tint on purpose, give the art script another tone instead.
- Art scripts have `lay`: lapels, pockets and labels that follow what they lie on. Nothing to do.
- `cargo das new <name> like=valley` begins a game in a green world. Nothing to do.
- A game behind another tab keeps its player in the world, stands still, draws nothing and is silent. Before, its connection ended after about 20 seconds. Nothing to do.
- `das_machine_view::Trails`: tracks and dust behind wheels on soft ground. `MachineView::wheels` has all wheels of the last picture. Nothing to do.
- `das_render::Mark` has `top`, for marks that point somewhere, such as tracks on a floor. If you write out every field of a `Mark`, add `top: Vec3::ZERO`.
- Rooms has sounds: steps on stone, boards and steel, motors and wind. `hear` in `games/rooms/client/src/lib.rs` is the smallest example of a world that sounds. Nothing to do.
- `das_game::Surroundings` has `air`, `clouds` and `rain`. If you write out every field, add them with 0. Nothing changes until you set them. With `air: 1.0` over flat land the colours of the sky come from the air and the height of the sun, so give `sun_color` back its white, or it is reddened twice, and `sun_strength` about 4.
- Models with bones are baked anew when their script or `das_art.py` changes, and then keep a little of what other parts cover. In your scripts, make lapels, pockets, buttons and everything else that lies on cloth `bone("soft")`: such pieces now bend exactly as the largest piece that they lie on. With a bone of their own they tear off where a joint bends.
- `das_motion::Features` gives each person their own face on a shared head: `Face::new(id).with(Features::of(id))`. For all of it, add the lines of `FEATURE_BONES` in `das_people.py` to the `.model` text and bake the head again. Heads without those bones only get other brows and mouths.
- Art scripts have `recess`, `louvres` and `corner`, for the sides of cabinets and machines. Nothing to do.
- `cargo das browser` has the step `away 30`, which puts another tab in front, and `?socket=1` in the address plays without WebTransport. Nothing to do.

## 2026-12-17

- `das_net`: news that overtook the welcome was confirmed and then forgotten, so over WebTransport a page could open without its land or its own body. Each packet now says which start it belongs to. `das_net::Receiver::restart` takes the `start` of the welcome, `das_net::ToPlayer` has it in `Welcome`, and `das_net::Viewer::start` gives it. Games need no change. Open pages reload by themselves.
- `das_asset::extra` has `CLOSE`: with the number of a material, its pattern lies on a skin from close by. Art scripts say `up_close(stone(), "rock")`. Nothing to do.
- `das_asset::extra` has `KEEPS` and `KEEPS_AND_GLOWS`: points that keep their own colour when a body has a tint. Art scripts say `keeps(...)` around a material. Nothing to do, but models get it only when they are baked again.
- `das_render::Scene` has `grass`: ground that looks like grass is darker where blades stand on it. `das_ground_view` sets it. Nothing to do.
- `das_motion::Cut` has `parted`: hair falls to both sides of a parting. Add `parted: 0.0` where you write out every field.
- Art scripts can make people with `person` from `das_people`. Nothing to do.
- `das_ground::Layer` has `bare`: `flat … bare 46` keeps bushes and ferns away from a building too. Nothing to do.
- `cargo das faults rest` goes on with a run that was stopped. Nothing to do.
- Lamps with a cone are as wide as a hand, so a wall right in front of a torch is no longer burnt white. From 2 m on they look as before.
- Broad leaves are small and grow in all directions along a twig. Before, a whole twig looked like one leaf. Nothing to do.
- `das_motion::Hair`: combed hair lies on the head and no longer goes into it, and glints less. `Hair::roots` reads where hair grows from an art script. Look at your hair again.
- `das_physics`: what slides past ground, trees or stones without touching them is worked out in fewer steps, and no longer falls through what is below. `das_movement`: people in exactly one place leave it in all directions. Nothing to do.
- `das_machine_view::MachineView`: has `join`, which shows blocks that lie side by side as one large plate. Games that do not call it look as before.
- `das_client`: a loud sound now pushes quiet ones and the music back for a moment. Nothing to do, but a game that turned its loud sounds up against the rest can turn them down again.
- `das_client`: while a player chooses a new key, any other button of the menu ends that. Nothing to do.
- `das_machines::Part`: `open` takes the place of `spare_a`, for doors. Code that names every field writes `open: false`.
- `das_machines`: has doors, `DoorKind` and `open_door`. Games without them do nothing.
- `das_fire` and `das_fire_view`: new, for fire that spreads. Games without them do nothing.
- `das_render::PuffKind`: has `Flame`, and `das_render::MarkKind` has `Burnt`. Code that matches every kind needs one more line for each.
- `das_server`: has the page `/map` for a person who moves things by hand, and `look above` for the same as text. Both only with tools, as `/why`.
- `das_entity`: has `World::at_once` with `Later`, for different systems at the same time. Rules that run one after the other stay as they are.
- `das_motion`: has `Library`, `Chooser`, `Wanted` and `Moment`, which find the moment that fits best among many recorded movements.
- `das_motion`: has `Soft` with `Flesh`, and `Hair` with `Cut`. Games without them do nothing.
- `das_rooms`: new, for air in closed rooms of machines. Games without it do nothing.
- `das_scenes`: new, for cutscenes. Games without them do nothing.
- `das_client::Controls`: use `controls.turn()` for how far the head turns, in radians to the left and up, and not `controls.mouse` with a number of your own. It is about half as quick as our games were, and slower still up and down. Multiply it by the player's setting.
- The page shows a loading screen of its own until the first picture. Take yours out, or give `.das-loading` your own style.
- `das_client::browser::all_at_once`: also takes what hears how far it is. Only the engine calls it, so games do nothing.
- `das_render::Renderer::ask_for_pipelines`: takes a `Detail`. Write `Detail::Full` for what it did before.
- `das_ground_view::keep_clear`: new. Call it in `Client::camera`, or somebody who swims up to the roof of a cave can look through it.
- `das_ground::Pool`: has a `floor`, 0 on the open ground. Code that makes one writes `..Pool::default()`.
- `das_ground::Shell::pools` and `das_ground::Shell::pool_level`: a column has a fourth number, the floor that the water stands on, because it can stand in caves too. It is 0 on the open ground. Pass it on from one to the other.
- `das_ground_view::spray`: takes the `Shell` and not its `Field`, because nothing falls below a dam. Write `spray(shell, ..)` for `spray(shell.field(), ..)`.
- `das_server::Settings`: has `quick`, where players come in by WebTransport. Write `quick: None` for only WebSockets. `das_server::main` reads it from `--quick`.
- `das_machines`: has wheels. `das_machines::blow` lets them work, and `register` adds their components, so games without wheels do nothing.
- `das_forces::Blown`: has `stands`, for what stands on something that is no contact. A rule that makes one writes `..Blown::default()`.
- `das_forces::step`: what `Driven` and `Blown` push now works all through a tick, against gravity. Something that hovers has a `velocity` of 0, where it was a few centimetres a second before.
- `das_render::Scene`: has `dry_holes`, where the surface of the sea is not. `das_ground_view` fills it in. `Scene::empty` has none.
- `das_ground`: a hole that somebody digs below the level of the sea stays dry until water runs in, also in worlds that were saved before. Bases that were meant to be flooded need a way to the sea.
- `das_stories::Part`: has `feels`, the words after `feels` in the text. Games that read stories do nothing.
- `das_birds::Birds`: has a `body`, how near a shot has to come to one. A kind of your own writes `body: 0.16`, or `..Birds::START`.
- `das_birds::Sky`: `sleep` takes the place of `night`. Instead of `night: sun < 0.02` write `sleep: das_birds::asleep(sun)`.
- The list begins. Before that, changes were not written down.
