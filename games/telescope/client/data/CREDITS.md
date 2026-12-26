# Observing sky

Telescope Simulator, copyright 2026 David Cramer. Code and data adapted from [Telescope Simulator](https://github.com/dcramer/telescope-simulator/tree/9ea996b325ed7095ad75fd3d13b00747de0c0198), [Apache 2.0](../../../../LICENSE). See its [NOTICE](https://github.com/dcramer/telescope-simulator/blob/9ea996b325ed7095ad75fd3d13b00747de0c0198/NOTICE) and [credits](https://github.com/dcramer/telescope-simulator/blob/9ea996b325ed7095ad75fd3d13b00747de0c0198/CREDITS.md). The following material retains its own terms.

- `stars.bin` contains converted [HYG Database v4.1](https://github.com/astronexus/HYG-Database) data by David Nash, which remain [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). This file is unchanged.
- The fainter stars in that file and all of `sky_tiles.bin` come from the [Tycho-2 Catalogue](https://heasarc.gsfc.nasa.gov/W3Browse/all/tycho2.html), Høg et al. 2000, ESA Hipparcos satellite via NASA HEASARC. Free to use with credit. The tiles were cropped at −51° declination, regrouped by J2000 direction and quantized to four bytes per star plus cell headers.
- `constellations.json` and the line segments compiled from it in `lines.bin` use [d3-celestial](https://github.com/ofrohn/d3-celestial) by Olaf Frohn, BSD 3-Clause (below).
- The Milky Way in `sky.pack` is the star-filtered [Deep Star Maps 2020](https://svs.gsfc.nasa.gov/4851) panorama from NASA/Goddard Space Flight Center Scientific Visualization Studio, public domain. Resampled, desaturated and mapped to the inside of a sphere.
- Mars, Jupiter, Saturn and the rings in `sky.pack` use [Solar System Scope](https://www.solarsystemscope.com/textures/) textures based on NASA images, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Reprojected and shaded for the observing epoch. Jupiter's Great Red Spot longitude uses amateur observations collected by [Project Pluto](https://www.projectpluto.com).
- Ephemeris samples, planetary axes and radii use [Astronomy Engine](https://github.com/cosinekitty/astronomy) 2.1.19 by Don Cross (MIT), run offline. The [lunar image credits](../../CREDITS.md) still apply.

## Regeneration

From the repository root with Rust 1.100, Node, astronomy-engine 2.1.19 on the Node module path and ImageMagick 6, run `taskset -c 0-3 node games/telescope/client/tools/sky_assets.cjs REFERENCE_CHECKOUT`. This rebuilds the observing data, the second part of `epoch.rs` and `sky.pack`. Run this after regenerating the original Moon and epoch with `night.cjs`. No external services are used during play.

## d3-celestial licence

Copyright (c) 2015, Olaf Frohn
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
