# Where these come from

All of it is our own work, made with Blender from the scripts in `../art`:

```
cargo das art games/lowlight/client/assets/lowlight.pack pixels=1500 games/lowlight/client/art/rifle.py games/lowlight/client/art/tools.py
cargo das art games/lowlight/client/assets/wardens.pack pixels.heavy=420 pixels.tech=420 pixels.scout=420 games/lowlight/client/art/warden.py games/lowlight/client/art/kits.py
cargo das art games/lowlight/client/assets/brood.pack pixels=400 pixels.skitter-own=1500 pixels.spitter-own=1500 pixels.brute-own=1500 games/lowlight/client/art/skitter.py games/lowlight/client/art/spitter.py games/lowlight/client/art/brute.py
cargo das art games/lowlight/client/assets/station.pack pixels=450 pixels.turret-head=700 games/lowlight/client/art/station.py
cargo das art games/lowlight/client/assets/doors.pack pixels=350 games/lowlight/client/art/doors.py
cargo das art games/lowlight/client/assets/outside.pack pixels=80 games/lowlight/client/art/outside.py
cargo das art games/lowlight/client/assets/rooms.pack pixels=350 pixels.beam=130 pixels.duct=130 pixels.pipes=130 pixels.skirting=130 pixels.tray=130 pixels.rib=130 pixels.hatch=130 pixels.lamp=130 games/lowlight/client/art/ducts.py games/lowlight/client/art/rooms.py
cargo das art games/lowlight/client/assets/sectors.pack pixels=260 games/lowlight/client/art/sectors.py games/lowlight/client/art/smelter.py
cargo das art games/lowlight/client/assets/nest.pack pixels=350 games/lowlight/client/art/nest.py
cargo das art games/lowlight/client/assets/walls.pack pixels=165 games/lowlight/client/art/walls.py games/lowlight/client/art/marks.py
cargo das art games/lowlight/client/assets/cave.pack pixels.ice-1=120 pixels.ice-2=120 pixels.ice-3=120 pixels.ice-4=120 pixels.ice-top=120 pixels.icicles=120 pixels.berg=120 pixels.berg-2=120 pixels.lump=120 pixels.column=120 pixels.ice-roof-1=120 pixels.ice-roof-2=120 pixels.ice-plates=120 pixels.ice-drift=120 games/lowlight/client/art/cave.py games/lowlight/client/art/iceroof.py
cargo das art games/lowlight/client/assets/cargo.pack pixels=700 pixels.counter=330 pixels.stand=330 pixels.cabinet=330 pixels.shelf=280 pixels.low=330 pixels.tall=330 pixels.barrier=280 pixels.bench=300 pixels.hangs-1=260 pixels.hangs-2=260 pixels.hangs-3=260 pixels.mess-1=260 pixels.mess-2=260 pixels.mess-3=260 pixels.torn-cable=260 pixels.case-2=300 games/lowlight/client/art/cargo.py games/lowlight/client/art/burnt.py games/lowlight/client/art/stock.py games/lowlight/client/art/loads.py
cargo das art games/lowlight/client/assets/halls.pack pixels=350 pixels.canopy=170 pixels.fern=170 pixels.forum-seat=170 pixels.servery=170 pixels.dispenser=170 pixels.halo=170 games/lowlight/client/art/halls.py games/lowlight/client/art/post.py games/lowlight/client/art/mess.py
cargo das art games/lowlight/client/assets/growth.pack pixels=230 games/lowlight/client/art/growth.py
```

The card has full pictures for 192 of what is near, and small ones for all others. Small things have a low `pixels.NAME`, so that four of them share one. The test
`all_models_fit_on_the_card_together` counts them: run it after each new model.
