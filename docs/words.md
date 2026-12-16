# Words

One word per idea, the same in code, data, tools and documents.

- **Keep** a common term when it is precise. Agents and developers already know it.
- **Change** a term when it is slang, or when engines disagree about what it means.
- Searching our help for the old word must find the new one.

## Words we change

| We say | Others say | Meaning |
|---|---|---|
| **sync** | replicate | Send world state to players |
| **synced entity** | ghost, replicated actor | A thing on the client that came from the server |
| **request** | RPC, server call | A player asks the server to do something |
| **event** | RPC, multicast | Something happened once |
| **input** | command, user command | What the player is holding down in one tick |
| **correction** | reconciliation, resimulation | Fix a wrong prediction |
| **relevance** | interest management, relevancy | Who gets sent what |
| **definition** | data asset, ScriptableObject, prototype | Facts about a kind of thing, such as an item |
| **global** | resource, singleton | Data the world has only one of |
| **link** | relation | A connection between two entities |
| **module** | plugin | A part of the engine that can be left out |
| **build assets** | cook, process | Turn source files into game files |
| **built asset** | cooked asset, artifact | A file the game loads |
| **build cache** | derived data cache | Stored build results |
| **content hash** | content address | A name made from a file's contents |
| **effect** | buff, gameplay effect, modifier | A temporary change to a stat |
| **particles** | VFX, effects | Smoke, sparks, fire. Never "effect", which means a change to a stat |
| **behaviour** | behaviour tree, StateTree | How a creature decides |
| **skeleton** | rig, armature | The bones of a mesh |
| **bounced light** | global illumination, GI | Light that arrives after hitting something |
| **world streaming** | world partition | Loading the world near a player |
| **place** | reference frame, physics grid | Something you can be inside or on that has its own motion |
| **machine** | grid, construct, contraption | Something players build from parts |
| **world rules** | procedural generation | Code that makes ground from a seed |
| **setting** | cvar, console variable | A value that can change while running |
| **text id** | string table key | The name of a text, for translation |

## Words we keep

- **Entities:** entity, component, system, query, tag, commands, schedule, world, scene, prefab, override, registry.
- **Time:** **tick** is one simulation step. **Frame** is one drawn picture. Never mix them.
- **Multiplayer:** server authority, prediction, snapshot, delta, interpolation, lag compensation, rollback (only for going back to an earlier tick), deterministic.
- **Graphics:** mesh, material, shader, texture, pass, render graph, culling, instancing, LOD, post-processing, upscaling, bake (only for light, paths and similar).
- **Motion:** clip, state machine, animation graph, skinning, IK, collider, raycast, navmesh.
- **Tools:** asset, manifest, bundle, hot reload, headless, replay, flag, migration, chunk.

## Units and directions

- Metres, seconds, kilograms and degrees. Names carry the unit where it helps, such as `speed_mps`.
- Right-handed, with `+Y` up, as in glTF. Compass directions belong to a place: on a map `-Z` is north, on a planet north points to its pole, and a ship has a front instead. glTF models face `+Z`, so the importer turns them to face the way they move.
- Tools say "facing north" or "2 o'clock, 4 m", not raw rotation numbers.
