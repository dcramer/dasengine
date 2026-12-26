# Observing sky

Telescope Simulator, copyright 2026 David Cramer. Code and data adapted from [Telescope Simulator](https://github.com/dcramer/telescope-simulator/tree/9ea996b325ed7095ad75fd3d13b00747de0c0198), [Apache 2.0](../../../../LICENSE). See its [NOTICE](https://github.com/dcramer/telescope-simulator/blob/9ea996b325ed7095ad75fd3d13b00747de0c0198/NOTICE) and [credits](https://github.com/dcramer/telescope-simulator/blob/9ea996b325ed7095ad75fd3d13b00747de0c0198/CREDITS.md). The following material retains its own terms.

- `stars.bin` contains converted [HYG Database v4.1](https://github.com/astronexus/HYG-Database) data by David Nash, which remain [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). This file is unchanged.
- The fainter stars in that file and all of `sky_tiles.bin` come from the [Tycho-2 Catalogue](https://heasarc.gsfc.nasa.gov/W3Browse/all/tycho2.html), Høg et al. 2000, ESA Hipparcos satellite via NASA HEASARC. Free to use with credit. The tiles were cropped at −51° declination, regrouped by J2000 direction and quantized to four bytes per star plus cell headers.
- `constellations.json` and the line segments compiled from it in `lines.bin` use [d3-celestial](https://github.com/ofrohn/d3-celestial) by Olaf Frohn, BSD 3-Clause (below).
- The Milky Way in `sky.pack` is the star-filtered [Deep Star Maps 2020](https://svs.gsfc.nasa.gov/4851) panorama from NASA/Goddard Space Flight Center Scientific Visualization Studio, public domain. Resampled, desaturated and mapped to the inside of a sphere.
- Mars, Jupiter, Saturn and the rings in `sky.pack` use [Solar System Scope](https://www.solarsystemscope.com/textures/) textures based on NASA images, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Reprojected and shaded for the observing epoch. Jupiter's Great Red Spot longitude uses amateur observations collected by [Project Pluto](https://www.projectpluto.com).
- Ephemeris samples, planetary axes and radii use [Astronomy Engine](https://github.com/cosinekitty/astronomy) 2.1.19 by Don Cross (MIT), run offline. The [lunar image credits](../../CREDITS.md) still apply.

## Deep sky

`gaia_fields.bin` uses [Gaia Data Release 3](https://www.cosmos.esa.int/web/gaia/data-release-3) from the European Space Agency (ESA) mission Gaia, processed by the Gaia Data Processing and Analysis Consortium (DPAC). Funding for DPAC has been provided by national institutions, in particular the institutions participating in the Gaia Multilateral Agreement. The reference obtained these data via VizieR at CDS and CfA, ESASky and the GAVO Data Center. The 90 fields use six bytes per distinct J2000 position after removing overlaps. Depth varies by field, typically reaching magnitude 15.8 and reaching 16 in M15. The resolved Trapezium components come from the reference's `pairs.ts` (US Naval Observatory, [Washington Double Star Catalog](https://crf.usno.navy.mil/wds)).

`deep_atlas.rs` adapts the reference's positions, angular extents, surface brightnesses and resolved fractions. Its [OpenNGC](https://github.com/mattiaverga/OpenNGC) data by Mattia Verga and contributors remain [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Messier positions from d3-celestial use the licence below. The reference fits King profiles to [Harris globular cluster measurements](https://physics.mcmaster.ca/~harris/mwgc.dat) (1996, AJ 112, 1487, 2010 edition).

`deep.pack` resamples 60 reference maps as monochrome emission with a feathered edge, using the brightest channel raised to 2.4. The reference removed stars and calibrated the maps for visual observation, using survey cutouts from CDS Strasbourg's hips2fits service. M13, M15, M22, M5, M11 and NGC 7662 use the reference's analytic brightness profiles. The following image credits follow the [source list](https://github.com/dcramer/telescope-simulator/blob/9ea996b325ed7095ad75fd3d13b00747de0c0198/CREDITS.md).

- [Pan-STARRS1 Surveys](https://outerspace.stsci.edu/display/PANSTARRS/), University of Hawaii and STScI, with credit, for M27, M76, NGC 253, NGC 891, IC 434, Flame, Veil, Rosette and North America. NGC 2237 and NGC 7000 also use [IPHAS DR2](https://www.iphas.org) H-alpha data from the Isaac Newton Group, La Palma, processed by CASU, Cambridge.
- [Sloan Digital Sky Survey (SDSS)](https://www.sdss.org), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), for M31, M51, M81, M82, M104, M97, the outskirts of M42 and the atlas galaxies except NGC 253 and NGC 891. The reference lists no separate Digitized Sky Survey (DSS) plates.
- [ESO and Igor Chekalin](https://www.eso.org/public/images/eso1103a/) for M42 and M43, [ESO](https://www.eso.org/public/images/) for M33, M78, NGC 7009 and NGC 7293, [VPHAS+ and ESO](https://www.vphasplus.org) for M8, M16, M17, M20 and NGC 2438, all [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
- [ESA/Hubble and NASA](https://esahubble.org/images/) for M1, M57, NGC 2392 and NGC 6543, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Regeneration

From the repository root with Rust 1.100, Node, astronomy-engine 2.1.19 on the Node module path and ImageMagick 6, run `taskset -c 0-3 node games/telescope/client/tools/sky_assets.cjs REFERENCE_CHECKOUT`. This rebuilds the observing data, the second part of `epoch.rs` and `sky.pack`. Run this after regenerating the original Moon and epoch with `night.cjs`. No external services are used during play.

To regenerate only `deep.pack`, `deep_atlas.rs` and `gaia_fields.bin`, run `taskset -c 0-3 node games/telescope/client/tools/deep_sky.cjs REFERENCE_CHECKOUT` from the repository root with Node and Python 3 with [Pillow](https://pillow.readthedocs.io/en/stable/about.html#license) (HPND licence, offline WebP and PNG conversion) on the path.

## d3-celestial licence

Copyright (c) 2015, Olaf Frohn
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
