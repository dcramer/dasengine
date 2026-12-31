# Changes that games have to follow

Newest first. Each line names what changed, such as `das_server::Rules::arrive`, and says what a game has to do. `cargo das check` fails if something that games can use changes or goes without a line here.

- **What counts:** every public name in `crates/` and `parts/`, how it is called, and the fields of its types. The list is in `xtask/interface.txt`, which the check keeps up to date.
- **What does not:** new names, values that are tuned, how something looks or sounds, and whatever is in `games/`.
- **Saved worlds** and recordings go on after fields came or went. A field that changed its meaning needs a new name.
- **Until the first release** names may still change, but never without a line.

## 2026-12-30

- `das_desktop::Config` takes a window icon. Add `icon: None` for the system default or `icon: Some(include_bytes!("../icon.png"))` for an 8-bit RGBA PNG.

Games with a window of their own can be packed for people, with `cargo das package telescope`. See [the guide](guides/desktop.md#give-it-to-other-people).

- `cargo das package` wants to know what a game is called. A game with an `app` crate writes `[package.metadata.desktop]` into its `Cargo.toml`, with `title`, `id` and `about`.
- On Windows a black window stands behind a game that was clicked, unless `main.rs` of its `app` crate begins with the line about `windows_subsystem`, as in [the guide](guides/desktop.md#give-a-game-a-window). `das_desktop::run` still writes to the terminal it was started from. Without one, a small window says why the game cannot go on.

## 2026-12-29

Games can run in a window of their own, with their server inside. On Windows their page lies over the picture there. On Linux there is no page yet. The browser goes on as before.

- `das_render::Scene` has a new `flip_x`, which shows left and right the other way round, as in a mirror. Add `flip_x: false` if you list every field. A page that flipped its canvas with CSS has to stop that, or the picture is flipped twice.
- `das_render::Screen` and `das_render::Frame` are new: what a window shows, whatever library made it. `das_render::Gpu::keep_pipelines` and `save_pipelines` keep finished pipelines from one run to the next, on Vulkan. Outside the browser `das_render` now draws with Metal on a Mac, and with DirectX 12 or Vulkan on Windows. It was only compiled for those two, and has not run there yet. Nothing to do.
- `das_client::Page::interactive` makes a page that a person sits at, and `is_interactive` asks for it. A game with a title screen opens it in `View::start` if that is true, and no longer asks whether it was built for a browser.
- `das_client::Models` shows its `unfinished` and `even`, and has `fine`. `das_client::Page` has `news`, `take_sounds`, `take_clips` and `take_words`, with `das_client::News` and `das_client::Take`. The modules `age`, `allowance`, `batches`, `memory`, `pad` and `voices` of `das_client` are public. All of that is for whoever shows a game without a browser. Nothing to do.
- `das_server` has the features `keep` and `serve`. `serve` is on by default and has all that needs a network. A program with its server inside turns default features off. `das_server::Host::open` goes on with a world on disk, with the feature `keep`. Nothing to do.
- `das_desktop` is new: `das_desktop::run` plays a game in a window of its own, with `das_desktop::UiLayer` and `das_desktop::AudioOut` for whoever shows its page and plays its sounds. `cargo das desktop telescope` starts one. See [the guide](guides/desktop.md) to give your game one. Nothing to do.
- `das_desktop::Config` is new, and `das_desktop::run` takes one in place of a name: the name, and the text of the game's `page.html`. `das_desktop::UiLayer` also hears what is pressed on the page, as `das_desktop::Touch`. A game with an `app` crate writes its `main.rs` as in [the guide](guides/desktop.md).
- `das_desktop::CpalAudio` plays the sounds of a game in a window of its own, and `das_desktop::OfflineAudio` mixes the same without a loudspeaker, for tests. An own `das_desktop::AudioOut` may now also `report` how it goes. On Linux building needs the headers of ALSA, as in the package `libasound2-dev`, unless the feature `audio` of `das_desktop` is off. Nothing else to do.
- `das_client::Keys::choose` says whether the next press chooses a key, and `das_client::SHELL` is the page around a game. Both are for whoever shows a game without a browser. Nothing to do.
- `das_server::Keeping` keeps a running world on disk, for whoever runs its ticks. `das_render::Sheet` with `Renderer::sheet`, `read` and `wait_for_card` draws to memory, one picture after the other. Nothing to do.

## 2026-12-26

- `das_server::Rules::PAUSE_WHEN_EMPTY` (default `false`) pauses simulation ticks while no players are connected, waking immediately when someone joins or a `cargo das` tool runs. `das_server::Host::has_connections` reports whether anyone is connected, joining, leaving, or arriving. No game changes are needed.
- `das_render::Look` has a new `blur` field. Add `blur: 0.0` if you list every field. The value sets the radius of a disc of light at every distance, from 0 to 0.05 of the picture height. A file of looks takes the same number, as in `blur 0.01`.
- `das_render::Item` and `das_render::Body` now show `highlight` only along the visible outline. The face keeps its material colour. No code change is needed.

## 2026-12-25

- `das_asset::Packed::coplanar_overlaps` returns a `das_asset::Overlap` for each pair of triangles that may flicker. No game changes are needed. Check an existing model with `cargo das art check a.pack`.
- `das_render::Body` and `das_render::Item` have a new `highlight` colour in linear RGB. It brightens the edges and adds a little light across the face. If you list every field, add `highlight: Vec3::ZERO` to keep the old look. This is the default.
- `das_render::PuffKind` has a new `Point` for a round light with a soft edge. Code that lists every kind needs one more arm. The welding arc in `das_effects` uses it.

## 2026-12-24

- `das_render::Globe` has no `bands` and no `rings` any more, and `das_game::Surroundings` no `globe_bands` and no `globe_rings`. The clouds of a gas giant and rings of ice were made for one sample, and the engine is for what many games need. Take the fields out where they are written. A world in the sky always has land, seas and clouds. A game that wants another one can put a model far away.
- `cargo das check quick` tests what changed since the last check that passed here, whether it was committed or not. Where none has passed yet, it compares with main. Before, a commit hid a change from it. The list of what games can use is now compared with main too. Nothing to do, but the first run on a long branch tests a lot, and may name changes that nobody wrote down here.
- Imported models arrive in two parts. `cargo das play`, `browser` and `release` take each `.pack` apart into a small file and a `.later`, from which a page fetches finer levels and pictures when somebody is near. The files in `client/assets` stay as they are. Nothing to do for a game that uses `das_client`. What stands before a server, such as a proxy, has to let the `Range` header through.
- `das_render::Pack::mesh` and `mesh_after` give a coarser or finer level until the right one has arrived, and `kind` makes all levels come. `Pack::finer`, `wished`, `piece`, `fetches`, `brought`, `missed` and `lies_later` are new, and `das_render::Finer`. Only who fetches a taken-apart file without `das_client` needs them.
- `das_asset::apart`, `das_asset::Later`, `das_asset::Piece` and `das_asset::Arriving::piece` are new. `das_asset::Part` and `das_asset::Of` have `Later`, so code that lists all kinds of parts needs one line more.
- `das_client::browser::fetch` and `das_client::browser::take_some` are gone. `das_client` calls both itself. Nothing to do unless a game did too.
- `cargo das browser` and `film` play in Chrome on Linux too, and `net=50,40` in the query puts a line of 50 Mbit/s and 40 ms before the server. Nothing to do.

## 2026-12-22

- Models with thousands of loose parts now get simple shapes for far away too. Before, their coarsest shape still had about 100,000 triangles. `das_asset::clump` and `das_asset::clump_to` are new and make them. Nothing to do, but packs from before go on as they were: import the models again to profit. A battle of 270 detailed bodies went from 24.2 to 13.0 ms, see `experiments/claimfall-battle`.

## 2026-12-21

- `das_placing::FitRules` is new: a text says what each kind of thing needs around it, and every one in a map is looked at. It finds beams that end in the air, roofs that stick out, and walls before panels. See `docs/guides/worlds.md`. Nothing to do, but worth a test in every game that places things by rules.
- `das_armour`: new for scripts of models. `shell` is a plate that wraps around a limb, for armour, helmets and guards. See `docs/guides/making-models.md`.
- Every game has a camera for films and pictures: `das_client::Film`, `film` in `das_client::Session`, and `looks_from` in `das_client::View`. In `show`, ask `self.looks_from(session, now)` in place of `self.camera(session, now)`. A game that does not still works, but draws people in the wrong place while somebody films. `cargo das browser` can record a film with sound: see "Film it" in `docs/guides/looks-and-sound.md`.
- `das_render`: 192 lamps have shadows, not 40. A lamp that asks for `shadows` and finds no place is dark, and goes out over 6 metres before that. It once shone through walls. Nothing to do. If a far lamp is missing, give it less `reach`, or `shadows: false`.
- `das_render::Renderer` keeps its light when the picture gets another size, so that automatic quality no longer flickers. `Renderer::draw_changing` is new, for tests of that. Nothing to do.
- A `das_render::Globe` with `bands` has clouds that curl, eddies and storms, made once on the graphics card when it is first seen (44 MB). Its rings have finer ringlets and are brighter. Nothing to do. If they look dark, one sees the side that the sun does not shine on: move `globe` to the other side of the plane of its rings.
- `das_render::SpeckShape` has `Drop`, for liquids: `shape drop` in a `.specks` text. The drops of `das_effects` use it. Code that lists all shapes needs one line more.
- `das_cameras::Director` and `das_cameras::Seen` are new: a camera for those who only watch, which finds the fights. Nothing to do.
- A picture has one camera, also when that moves while the picture is put together. `looks_from` in `show` gives the one that is used. Before, games that moved a camera in `show` drew their own things a little beside the rest. In Lowlight plain boxes came through their models for everybody who watched somebody else.
- Imported models have room for 3,008 skins in place of 188. Each has a small picture that is always there, and `das_render::Renderer` gives 192 full ones to whatever is near. `das_render::Card::add_skin`, `das_render::Card::fill_skin`, `das_render::Renderer::add_skin` and `das_render::Renderer::fill_skin` say which one with a `das_render::SkinNumber` and no longer with a byte. `das_render::Card::takes_full_skin` and `das_render::Card::has_all_of_skin` are new, and need nothing. Only who takes parts of a `das_render::Pack` without `das_client` has to follow: after each picture, give `das_render::Renderer::wanted_skins` to `das_render::Pack::sharpen`, or what is near stays soft once 192 are there. `das_render::Renderer::keep_full_skins` is for cards with little memory, and `das_render::Renderer::count_skins` gives a `das_render::SkinCount`. Skins count as metal in steps of a 15th. `das_client::browser::take_some` now says whether pictures got sharper, for a loading screen that waits for them. Nothing to do unless a game calls it itself.
- `cargo das faults NAME` plants only the faults of one crate, or one fault. Nothing to do.
- `cargo das art` makes no model anew any more because Python left a folder beside the scripts. Nothing to do.
- `cargo das browser` leaves no hidden browser or server behind, also when something stops it from outside, such as `timeout`. It says `BUSY CARD` when other programs use the graphics card already. Nothing to do.
- What `up_close` lays on a model is only worked out where the model's own picture is too coarse for the screen, if that picture is 1,024 wide. It took 4 ms for a cave full of ice, and takes nothing from a few metres on. Packs from before go on as they were. Run their `cargo das art` command again to profit: the models are kept, so it takes seconds.
- `das_works` has `shard`, a piece that broke off along flat faces, for ice, glass and slate. Nothing to do.
- Flashlights fade out at their edge and spread a little wider. Whoever looks at `Light` with a `lens` sees a hotter middle and no rim. Nothing to do.
- After a place that is too much for the graphics card, pictures are back at their full width within seconds where there is time for it. Nothing to do.
- `das_insects`: new for scripts of models, with hard segments, soft folds, thorns and bristles for the legs of insects, spiders and crabs. See `docs/guides/making-models.md`.
- `das_stores`: new for scripts of models, with sacks, cartons, hard cases, cans, coils of hose and straps. See `docs/guides/making-models.md`.
- Pictures are worked out at their full width on more cards: the engine keeps a fifth of the time free, not more than a quarter. Nothing to do.
- `shot` in the steps of `cargo das browser` also writes how long each step on the graphics card took, to `target/reports/NAME.numbers`. `?room=100` keeps the width at 100% while you measure.
- `cargo das shot model=… walk=…` and `fall=…` take `pack=` and `shape=`, to show the Blender model, and `arms=aim` or `arms=low`. Nothing to do.

## 2026-12-20

- `cargo das art check`: new. It finds parts of a model that hang in the air, sides that are flat and empty, and skins that will be soft. Run it over your own models.
- `das_works`: new for scripts of models, with broken rock, gears, motors and the crust on a melt.
- `das_render`: imported models have stains and dents of one to four centimetres where their own pictures are too soft for them. Nothing to do. Large models look sharper from close by.
- `das_render::named`: new. It makes ids for what is no entity, from the name of a group and a number. Use it instead of `1 << 58 | index`: two groups with the same start made each other smear. `Renderer::shared_id` finds such ids, and the page writes a warning to the console.
- `das_render`: rays are followed in one loop. In Lowlight mirrors took 1.5 ms in place of 14, on an RTX 3080 Ti. Before, large scenes were too slow with traced light, and the engine went on without it after some seconds. It now says so in the numbers and the console, and `cargo das browser` prints NO TRACED LIGHT.
- The times of steps on the graphics card are sums now. A step that came four times in a picture was listed with the time of one.
- Shadows of the sun further than 12 metres away are drawn every second to eighth picture. Nothing to do.
- Films from `cargo das browser` say how much of the picture flickers, and where. Nothing to do.
- `das_movement::Legs`: has `skids`, how slowly somebody loses speed after a leap. Code that names every field writes `skids: 0.0`, which is what it was.
- `das_combat::Weapon`: one with `lunge` and `damage` hurts the first one its user flies into, and `das_combat::Pounces` remembers that. It hurt at once before, as a blow does. From the ground the leap goes along it, also when its user looks down.
- `das_paths::follow`: asks for `climb` only where the way leads up. Nothing to do.
- `das_effects::Flashlight::show` no longer takes `seconds`, and takes the eye before the lamp. It no longer dims for what is in the middle of the picture, so a window there changes nothing. Remove the argument, and look at your darkest room again: `strength` and `lights` mean more light than before.
- `das_render::Light`: `even` is new, the metres within which a lamp stops getting brighter. Floors that a beam meets at a flat angle get more of it. Code that writes out every field adds `even: 0.0`.
- Levels of detail no longer swap in one picture. `das_client::Loaded` and `das_render::Copies` let one take the place of the other bit by bit. Nothing to do. `das_render::Body`: `fades` is new, for those who choose meshes by themselves. Code that writes out every field adds `fades: 0.0`.
- `das_motion::Feet` lands where it meant to. Before, a foot could slide by 2 cm as it came down. Runners take longer strides and bring their heels up, and hips no longer spring up. Nothing to do.
- `das_fire_view::Blaze::light` is new: the light of a blaze, as large as its flames. Push it to `scene.lights` in place of a light of your own. A point of light made the wall behind a fire white and hid the flames.
- `das_fire_view::Blaze` is new: a single fire with flames and with smoke that rises, spreads under a ceiling and is lit from below. Nothing to do. `das_fire_view::SOUNDS` has a softer fire.
- Flames are volumes that lick and tear, and smoke rolls and shades itself. Every flame and puff of smoke looks different, and nothing is to do.
- `das_calls::Said` has `thing`, the number of what was looked at, in place of `spare`. `das_calls::call` takes `Option<das_calls::About>`, which is a place and a thing. A `Spot` still works with `.into()`. A game that shows calls can write the thing's name into the line.
- `das_effects::Flashlight` gives floors that it meets at a flat angle more light. Nothing to do. Look at your darkest room again.
- `das_render::KeepUp` returns to the full picture after a card has had time to spare for 20 seconds, so one busy minute no longer spoils the rest of a game. `das_render::Renderer::use_full_detail` may be called at any time. Nothing to do.
- `das_game::Lamp` with `flicker` no longer strobes. It fails now and then with two or three soft dips, at most three in a second. Nothing to do.
- `das_render::Pack::mesh_after` picks a level like `mesh`, but keeps the one from the picture before until the distance has changed a good deal. `das_client::Loaded` uses it, so models no longer change back and forth. Nothing to do.
- `das_client::Loaded::ask` lets a model come before it is first shown. Call it for bodies and weapons if your game has nearly as many skins as fit, or whoever comes last stays coarse.
- The graphics card holds up to 384 pictures of skins, if it can, in place of 256. Still 188 skins at the most. `all_models_fit_on_the_card_together` in `games/lowlight/client/tests/plays.rs` shows how to count yours.
- `even A B 0` in placing rules works. Before, nothing could be placed with it.
- The surfaces of imported models have fine grain from close by. Nothing to do. A model with its own `up_close` keeps that.
- `cargo das check` keeps to 4 cores. `DAS_CORES` is another number. Only the budgets use the whole machine, because they measure it.
- `das_placing` is new: what goes where in each match or level, by chance within rules that a text sets. Nothing to do. See [Another level each time](guides/worlds.md#another-level-each-time).
- `das_render::Renderer::add_skins` is gone, and `das_render::Renderer::add_skin` takes its place. It makes room for one skin, with a second picture for holes and glow if asked. `das_render::Renderer::fill_skin` takes the material and whether it is that second picture, as `(material, false)`. Games that use `das_client::Models` have nothing to do. A page now has room for 188 skins in 256 pictures, where one with holes or glow took two of the 188.
- `das_render::Card::add_skins` is gone here too. It has `add_skin`, and `das_render::Card::fill_skin` takes `(material, false)` in the same way. Only tests with a card of their own need it.
- `das_render::Globe`: `rings` is new, for a world with rings like Saturn. Code that writes out every field adds `rings: 0.0`. `das_game::Surroundings`: `globe_rings` is the same for games.
- A sky that turns stays sharp, and its clouds no longer have streaks. Nothing to do.
- A loading screen stays until everything that the first picture shows has arrived. Nothing to do.
- `das_paths::Goal`: whoever has not moved for five seconds, although it wants to get somewhere, lets go of the wall and steps away before it plans again. `was` and `still` are new for it. Nothing to do, unless code writes out every field.
- `das_cameras::Follow`: `swaps` is new. A camera over a shoulder looks past the other side where this one has no room. Code that writes out every field adds `swaps: false`.
- Clear things that are smooth no longer turn milky in bright light. Only rough ones do. For milky glass give it a roughness above 0.3.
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
