# Telescope Simulator

Telescope Simulator
Copyright 2026 David Cramer

Code and tests adapted from [Telescope Simulator](https://github.com/dcramer/telescope-simulator/tree/ba17116), under the [Apache License 2.0](../../LICENSE). Changes include the Rust port, a single observing epoch, an offline lunar bake and a smaller set of star tiles. See the original [NOTICE](https://github.com/dcramer/telescope-simulator/blob/ba17116/NOTICE) and [credits](https://github.com/dcramer/telescope-simulator/blob/ba17116/CREDITS.md).

| Included material | Source and terms |
|---|---|
| Bright stars in `client/data/stars.bin` | [HYG Database v4.1](https://github.com/astronexus/HYG-Database), David Nash. The HYG data remain [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). The reference converted the coordinates, magnitudes and colour indices. This sample copies the binary unchanged. |
| Fainter stars in that file and `client/data/sky` | [Tycho-2 Catalogue](https://heasarc.gsfc.nasa.gov/W3Browse/all/tycho2.html), Høg et al. 2000, ESA Hipparcos satellite via NASA HEASARC. Free to use with credit. Tiles copied unchanged. |
| `client/assets/moon.pack` | Derived from NASA Scientific Visualization Studio's [CGI Moon Kit](https://svs.gsfc.nasa.gov/4720), LRO colour and terrain, public domain. Rendered for this date using the reference's colour, slope and shadow maps. |
| Test positions in `shared/tests/observation.rs` | [JPL Horizons](https://ssd.jpl.nasa.gov/horizons/), NASA/JPL, public domain. |
| Basis and body data in `shared/src/epoch.rs` | Computed offline with [Astronomy Engine](https://github.com/cosinekitty/astronomy) 2.1.19 by Don Cross (MIT), the reference's ephemeris library. No runtime dependency. |

## Regeneration

From this directory, pass the reference checkout to `node client/tools/night.cjs /path/to/reference`. It needs astronomy-engine 2.1.19 on Node's module path and ImageMagick 6 for WebP decoding and PNG encoding. Run `cargo fmt -p telescope_shared`, then from the repository root run `taskset -c 0-3 cargo das import games/telescope/client/assets/moon.pack moon=games/telescope/moon.gltf`. Discard the intermediate moon.gltf, moon.png and moon.bin. The catalogue builders remain in the reference's tools/build-data.mjs and tools/build-sky.py.

## Equipment and hands

- The [Blender equipment](https://github.com/dcramer/telescope-simulator/tree/c6be09c472560771eb3ab891c743f92a5e7c1ec3/tools/gear) is original to Telescope Simulator (Apache-2.0). The lettering was made with Liberation Sans Bold (SIL OFL 1.1). Manufacturer photographs and manuals were visual references only. The sample extracts five moving groups with their original attachment frames and generates collision boxes from them.
- The first-person arms adapt Microsoft [Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) Male_Adult_04, including mesh, skeleton, colour and normal maps. Copyright 2020 Microsoft, [MIT licence](ROCKETBOX-LICENSE.md). Rig changes, cuffs, watch, nails, clips and prop keys by Telescope Simulator (Apache-2.0). This sample selects the idle, walking and three parts' handling clips from the matching Blender export and action table.

In a scratch directory, run `python3 path/to/client/tools/gear.py path/to/tools/gear/plain` with the supplied Blender exports. From the engine root with `OUT` set to that scratch directory, import the gear.

```sh
taskset -c 0-3 cargo das import games/telescope/client/assets/gear.pack solid=games/telescope/shared/gear.solids boxes=32 "$OUT"/{dobBase,dobBase_ra,dob,finder850,e32}.glb
```

To swap the hands, run `taskset -c 0-3 python3 games/telescope/client/tools/hands.py path/to/tools/hands` with matching `Arms.glb` and `actions.json`. This regenerates both the pack and the prop keys, contact times and wrist anchors. Run the client tests to check the result.
