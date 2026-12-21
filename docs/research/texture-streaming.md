# How can a game have thousands of skins?

Asked on 2026-12-21, when Lowlight wore 177 of the 188 skins that a point could name. The limit was ours: one byte per point. The card was not full.

## What others do

| Way | What it needs | Can a browser do it? |
|---|---|---|
| Every texture bound at once ("bindless"), each loaded and dropped by itself | A card that shaders can ask for any texture | Not in a normal Chrome. It can be [tried behind a switch](https://developer.chrome.com/blog/new-in-webgpu-155-156.md.txt) |
| Whole sizes of each texture come and go, by how near it is | A fixed amount of memory, and a rule for who gets it. [The sampler is kept from sizes that are missing](https://devdocs.xbox.com/build/core-features/graphics/newfeatures/sfs/why-sf) | Yes |
| Tiles of textures come and go ("virtual texturing"), by what the card reports as seen | Feedback from the card, a table of tiles, borders around each | Yes, but [sharp slanted textures are harder](https://link.springer.com/content/pdf/10.1007/s00371-021-02152-z.pdf), and tiles [can take from milliseconds to seconds](https://docs.unity3d.com/es/2020.1/Manual/svt-how-it-works.html) to appear |

Cards can [report which sizes were read](https://devblogs.microsoft.com/directx/coming-to-directx-12-sampler-feedback-some-useful-once-hidden-data-unlocked/). WebGPU has no such thing.

Read as summaries from a search on that day, not in full.

## What we do

- Whole sizes. Every skin that is worn has a small picture of 128 by 128 that always stays. A fixed number of full pictures go to whoever needs them most.
- The need comes from distance, size and how finely the mesh wears its skin, for all that is around, also behind the eye and behind walls. That asks for more than what is seen, but whoever turns around does not wait.
- It looks half a second ahead of who moves.
- A picture gets sharp over about 25 pictures, so that nobody sees it change.
- A point has a byte for the material and four bits for the bank, taken from how much of a metal it is. That is 3,008 skins.
- WebGPU promises only 16 textures to a shader, and all were in use. So colours and forms of surfaces share one stack now, and so do the sky and its clouds.

## What is still open

- Files arrive whole, and their finest sizes wait in the memory of the page. That is fine for 240 MB of models. For gigabytes the finest sizes have to be asked for one by one. That is the next step.
- One size for full pictures. A skin that needs 256 points takes a place of 1024.
- When the page is allowed any number of textures, places of different sizes become simple.
