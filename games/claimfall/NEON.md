# NEON: Comedy Punch-Up & Naming Bible

*Written as a blunt comedy pass over [NO-BUDGET.md](NO-BUDGET.md), [JOKES.md](JOKES.md), and the ghost of [PATCHED.md](PATCHED.md).*

**State: a proposal by Gemini Neon, which the owner asked for. The owner did not accept it, and nothing is renamed.** The first names under [No budget](NO-BUDGET.md) were descriptions. These are better, and we would take them with these changes:

| Neon's | Instead | Why |
|---|---|---|
| Vaporwar, the title | **Stretch Goal**, or keep Claimfall | [Another shooter in the making](https://doneoutofspite.itch.io/vaporwar) has that name. We found no game called Stretch Goal. Neither was looked up in a register of trademarks |
| Overscope Studios | Open | There is a developer called Over-Scoped Games |
| Basecamp (Site Office) | **The Trailer** | It is what a film crew works in, and what the money was spent on. Basecamp is also a known product |
| Grip (Rigger) | **Gofer** | *Key Grip* is another unit, and two grips are one too many in a fight. A gofer goes for ore |
| Swatch (Nibbler) | **Thimble** | A known brand of watches |
| Dye Pack (Popper) | **Glitter** | It bursts, it is everywhere, and nobody ever gets rid of it |

---

## 1. Honest Diagnosis of the Plan

First, give credit where it actually earned a laugh: **the core pitch is a killer.** "Spent the whole budget on the CG trailer, you play what they could still afford in a garage, shot like first-class stop-motion" is a legitimately great comedy engine. The three trial silhouettes—especially the two-person pantomime monster pushing warehouse brooms and the pompous swordsman wired to a car battery—are genuinely funny. And `JOKES.md` has a handful of mechanical gems worth keeping: the single Pylon sweating under six buildings, the F2-A-move *"Artist"* title, the fake-APM counter in quotation marks, and the fired commander walking out with a cardboard box and a potted plant.

Everything else in the current docs is either **way too polite**, **fighting itself**, or **dead by minute ten of match two**. Here are the ten biggest problems and the concrete fixes.

### 1. You left the funniest thing in the premise out of the game
* **The problem:** The entire joke is *"blew the budget on the trailer, this is what's left."* Then `NO-BUDGET.md` buries the trailer in the opening sentence and never shows it. Without the glossy $10-million lie sitting right next to the zinc bucket, you just have a quirky arts-and-crafts shooter.
* **The fix:** Put the fake AAA trailer **inside the UI**. Every spawn-menu card, tech-tree icon, loading screen, and HUD unit portrait renders the impossibly gorgeous, ray-traced CG hero from the trailer—until you spawn in (or take 1 point of damage), and the glossy render peels off like a cheap sticker to reveal a terrified human wearing a galvanized bucket.

### 2. Stop being reverent about the makers—comedy runs on delusion, not craft-fair wholesomeness
* **The problem:** *"Never at the makers' taste or skill. They love this game. Every prop is made with great care, by somebody who believed in it, at three in the morning."* That's a tender short film about a lonely shoemaker, not a parody of StarCraft and bloated studio hype. Laughing at hubris is not punching down; it's the entire target.
* **The fix:** Keep the crew's earnest craftsmanship, but wrap the studio in **unhinged PR delusion**. The director genuinely believes cardboard and a mop head constitute a *"bold tactile-brutalist revolution"* and insists in every press blurb that nobody can tell the gold paint ran out. The gap between the studio's colossal ego and a $47 hardware-store receipt is where the laughs live.

### 3. Half-metre texture jokes are invisible in a 24v24 shooter
* **The problem:** The *"40 m / 5 m / 0.5 m: price tag, washing label, thumbprint"* rule looks smart in an art-direction slide deck and dies the second a match starts. Nobody in a 48-player firefight is crouching half a metre from an enemy siege tank to read a washing label. If your third layer of comedy only works in photo mode, 95% of players will never see it.
* **The fix:** Move the close-up comedy into **first-person viewmodels, idle hands, and killcams**. Players stare at their own hands and helmet rim for 90% of a match—put the jagged tin-snip visor edge, peeling masking tape, flickering fluorescent starter, and stitched sock seam *in first person*, and let the death cam freeze-frame zoom straight onto the washing tag as the prop flops apart.

### 4. Visual prop jokes plateau at minute ten; bad Foley never gets old
* **The problem:** `NO-BUDGET.md` spends forty lines on textures and one throwaway sentence on sound (*"somebody coughs"*). After two matches, a competitive player's eyes tune out cardboard corrugation completely. Ears never tune out.
* **The fix:** Pair every clean, readable combat audio cue with **cheap, frantic mouth-and-household Foley**. The clear gameplay signal hits first (so fights never get muddy), followed instantly by the broke layer: a rattled baking sheet for artillery thunder, a hand-vacuum choking on a sock as a beam weapon ramps up, loud ripping gaffer tape during repairs, and a breathless guy whispering *"pew-pew-pew"* slightly off-mic on rapid fire.

### 5. "One can of gold spray paint" runs out of comedy by unit four
* **The problem:** If every Halcyon unit is "gold spray paint in front, raw cardboard in back, lampshade on head," it's one joke told nineteen times—and `NO-BUDGET.md` already burned the lampshade gag twice by putting lampshades on the Glut monster's eyes too.
* **The fix:** **Escalate the paint shortage up the tech tree.** Tier 1 units actually got real metallic gold spray paint (fronts only). Tier 2 units ran out and resorted to crinkly kitchen foil, brass lamp hardware, and shiny gift wrap. Tier 3 capital ships are pure late-stage panic: yellow highlighter scribbled over bare cardboard, holiday tinsel, and masking tape labelled *"CG GOLD PASS – DO NOT SHIP."* Now the match's economy visually tells the story of the studio going broke.

### 6. Making every big unit a blown-up tabletop miniature wastes your best scale gag
* **The problem:** *"On a ship of 60 metres a thumbprint is as wide as a door."* Hilarious once; monotonous if every vehicle and cruiser obeys the same shrunken-toy-soldier filter. Worse, it blurs the distinction between ground vehicles and giant spaceships.
* **The fix:** **Split scale by tier to parody bad forced perspective.** Infantry are full-sized humans sweating inside costumes. Ground vehicles are riding mowers, golf carts, and flatbed trolleys bolted inside cardboard hulls. *Only* capital ships and skybox planets are tabletop miniatures suspended on visible fishing line right in front of the clouds—so when a flagship explodes, a giant shadow broom pokes the wreckage out of frame.

### 7. `NO-BUDGET.md` and `JOKES.md` are telling two different comedies—pick one
* **The problem:** `JOKES.md` still thinks the three sides are *"a firm, a hunger, and a theatre"* (left over from the rejected `PATCHED.md` era), while `NO-BUDGET.md` says *"film crew, puppet department, costume department."* An office middle-manager wearing a zinc bucket with a leaf blower makes zero comedic sense.
* **The fix:** Fuse them into three sharply colliding movie-set tribes that mirror the classic three-faction archetypes:
  * **Terran slot:** Union film crew / grips / stunt performers—sarcastic blue-collar pros holding the set together with gaffer tape while cursing the director.
  * **Zerg slot:** Feral puppet-shop interns covered in hot-glue burns who treat their carpet-and-sock abominations like beloved pets and refuse to stop adding teeth.
  * **Protoss slot:** Insufferable classically trained stage divas and wardrobe snobs who refuse to drop their Shakespearean tragedy voices even while taped to a leaking car battery.

### 8. "One forgotten zip or peg per prop" turns comedy into a checklist
* **The problem:** *"What was forgotten is seen: a zip, a cable, a clothes peg. One for each prop."* The instant players clock that every model obeys the exact same *"spot the clothespin"* template, the laugh turns into homework.
* **The fix:** Vary **how** the budget collapsed on each prop. Some are absurdly over-engineered in the wrong place (a tank with a working cardboard cupholder and an unpainted drainpipe barrel); some are blatantly recycled from the studio's cancelled medieval game (a foam halberd taped onto a space mech); a few are straight-up unfinished wireframes with *"ANIMATION TBD"* stenciled across the ribs.

### 9. The jokes in `JOKES.md` read like polite museum placards
* **The problem:** Lines like *"We regret the overlap"*, *"By stepping here you agree"*, and *"I have lived nine hundred years. I shall now run at a tank"* are so dry and bloodless they sound translated through two Swiss diplomats. Gamers don't shriek-laugh at polite understatement in the middle of a 24v24 riot.
* **The fix:** Keep the working mechanical gags from `JOKES.md`, and rewrite every line, alert, and award to sound like **petty, stressed humans yelling in voice chat or across a hot soundstage**. Shorter setups, meaner verbs, sharper timing, zero narrator throat-clearing.

### 10. Only the props are broke—the rest of the game still acts like it had money
* **The problem:** Right now the budget crisis stops at the 3D models. The menus, map borders, patch notes, and victory screens still behave like a polished studio release.
* **The fix:** Let the money crisis leak into the **whole wrapper** (never touching combat clarity): map borders that end in studio cinderblock walls and a glowing green exit sign; a "Cosmetics Shop" tab that opens a photo of an empty folding table; victory fanfares whose cassette tape audibly jams after four seconds; balance hotfixes taped directly onto loading screens in black marker.

---

## 2. The Fake Studio

### Ten Studio Names
1. **Overscope Studios** *(Pick)*
2. **Sunk Cost Games**
3. **Pyrite Pictures**
4. **Full Price Interactive**
5. **Final_Final Games**
6. **Next Quarter Studios**
7. **Third Mortgage Interactive**
8. **Auteur & Sons**
9. **Cinderblock Dreams**
10. **Big Pitch Entertainment**

### The Pick: **Overscope Studios**
Why it wins: A delusional founder would never name his own company *"Sunk Cost Games"*—he'd pick **Overscope Studios**, convinced it sounds like *"bigger than widescreen cinema, transcending the scope of ordinary entertainment,"* completely oblivious that every gamer and developer on earth reads it as *"promised 400 planets, ran out of cash on planet zero."*

### Slogan
> **"Ambition Is Free."**

*(The founder prints it in gold foil on the studio mug. The line producer weeps quietly every time she sees it.)*

### The Staff (5 Running Characters)
1. **Dante Bellweather** — *Founder, Creative Director & Trailer Visionary.* Spent 94% of the funding round on a four-minute pre-rendered teaser scored by a sixty-piece choir. Has never launched a playable build. Refers to the cardboard assets in press releases as *"our bold neo-tactile pivot"* and leaves 2:14 AM voice memos asking whether the artillery tank can *"feel more like regret."*
2. **Marge Kowalski** — *Line Producer, Head Grip & Only Functioning Adult.* Former municipal-theatre stage manager who runs the hardware-store prop department out of her station wagon. Wears a utility belt packed with gaffer tape and box cutters. Every time Dante invents a new feature on a podcast, Marge quietly deletes the back wall of a building to pay for it. Signs all internal memos: *"DO NOT TOUCH THE RIG."*
3. **Toby "Hot-Glue" Finch** — *Lead Creature Builder (age 23, paid in "exposure and equity").* Runs the puppet department out of the damp storage alcove behind the studio water heater. Has permanently melted off his fingerprints with a craft glue gun. Talks to his sock-and-carpet monsters in a soothing baby voice and becomes genuinely distraught when testers shoot them. Constantly smuggles extra plastic teeth onto models after Marge signs off.
4. **Celeste Devereaux** — *Costume Director, Lead Voice Actor & Self-Appointed Lore Keeper.* Classically trained stage tragedian originally hired to record three narrator lines; stayed because she saw the wardrobe rack and *"refused to let philistines dress an ancient empire."* Rations the studio's last can of metallic gold spray paint like wartime medicine and refuses to deliver a single combat warning in fewer than four theatrical clauses.
5. **Garrett Cho** — *Sole Programmer, Balance Lead & Emergency Foley Artist.* Sleeps under the server rack. Built the entire engine, all netcode, and—after the audio house walked over unpaid invoices—records every explosion by slamming a wet catalogue onto a filing cabinet. Sneaks passive-aggressive footnotes into balance patches whenever the community complains about whichever unit he personally mains that week.

---

## 3. Game Title & The Three Sides

### The Game Title: Ditch *Claimfall*
*Claimfall* sounds like a dull 2016 mobile game about mineral-rights litigation. It carries zero comedy, zero parody energy, and zero hook. Replace it.

1. **Vaporwar** *(Pick)* — One word, looks awesome in colossal metallic trailer chrome, plays on *"vaporware"* (the famously over-promised game that never ships), works for all three factions, and sounds genuinely fun to shout in voice chat (*"Hop on Vaporwar?"*).
2. **Full Scale** — Sounds like hardcore total-war military sci-fi, and turns into a deadpan lie the instant you spot a 60-metre flagship hanging from fishing line.
3. **Stretch Goal** — Nails the crowdfunding/over-promise satire; crisp two-word title with instant gamer recognition.
4. **Mockwar** — Military wargame term + literal parody; punchy, aggressive, zero fluff.
5. **Final Render** — Reads like a grim sci-fi apocalypse; actually means Garrett hit Export at 4:59 PM on Friday.

---

### Side 1 (Terran / Film Crew & Hardware Store): Ditch *The Outfit*
*The Outfit* sounds like 1930s Chicago mobsters, not a union film crew duct-taping power tools together.

1. **Second Unit** *(Pick)* — Real Hollywood term for the stunt, rigging, and explosions crew who do all the actual dangerous work while the stars sit in trailers—and sounds 100% like a scrappy sci-fi military force.
2. **The Gaffers** — Named after both the lighting chief and gaffer tape; punchy, blue-collar, great to yell.
3. **Local 404** — Union chapter number + *"404 Not Found"*; killer on a T-shirt.
4. **Rigworks** — Industrial, mechanical, film-rigging authentic.
5. **Crew Seven** — Classic space-grunt vibe with a soundstage wink.

### Side 2 (Zerg / Puppet Department & Craft Bin): Ditch *The Glut*
*The Glut* sounds like an economics headline about surplus corn, or a leftover food pun from `PATCHED.md`. Nobody gets hyped to main "The Glut."

1. **The Felt** *(Pick)* — Sounds like a creeping, eldritch alien contagion (*"The Felt is spreading across the map!"*) until you realize it costs $0.89 a sheet at the craft store. One syllable, terrifying on a logo, hilarious in context.
2. **Polyfill** — Reads like an ominous bio-polymer swarm; is actually bargain-bin plushie stuffing.
3. **Lintborn** — Pompous alien-species name made entirely out of dryer fuzz.
4. **The Handfuls** — Literally operated by hands up their backs, and a nightmare to hold off.
5. **The Stitched** — Dark gothic sci-fi energy that really means Toby ran out of hot glue.

### Side 3 (Protoss / Costume Department & Drama Divas): Ditch *The Halcyon*
*The Halcyon* is generic sleepy sci-fi (and already well-worn elsewhere in games) with zero theatrical comedy or fake-gold bite.

1. **The Marquee** *(Pick)* — Sounds like an ancient golden alien aristocracy (*"The Marquee Armada"*), while literally being a glowing theatre sign begging for attention with three bulbs burnt out.
2. **The Gilt** — Means cheap junk hidden under a razor-thin coat of fake gold, and sounds like a noble empire.
3. **The Primed** — Sounds like ancient immortal *"Prime"* warriors; actually means they're still sitting in grey spray-primer because the gold ran out.
4. **The Matinee** — Pompous, velvet-draped, and subtly the afternoon discount show.
5. **The Regalia** — Grand, vain, obsessed with crowns and robes that cost twelve dollars.

---

## 4. All 54 Units & 52 Buildings

Every name below passed a ruthless second-draft purge: zero long descriptions, zero *"adjective + guy,"* zero recycled `PATCHED.md` puns, zero repeated suffixes (`-box`, `-ball`, `-rack`, `-bomb` collisions scrubbed), zero trademarks, zero Blizzard names or misspellings. The **20 funniest** are marked with ★.

---

### Second Unit (Terran — Film Crew & Hardware Store)

#### Units (18)

| Answers to | Best Name | Runner-Up | Visual Gag |
|---|---|---|---|
| SCV | **Grip** | Gofer | A crew member strapped into a garden wheelbarrow welded to a stepladder, wielding barbecue tongs in one hand, a soldering iron in the other, and a bike helmet with *"SAFTY"* in masking tape. |
| MULE | **Intern** ★ | Dayplayer | Drops from the sky inside a flat-pack cardboard box stamped *"UNPAID – RETURN BY 5PM,"* frantically scooping ore with two plastic dustpans while kitchen timers taped to its chest tick down. |
| Marine | **Extra** ★ | Stuntie | An upturned galvanized zinc bucket with tin-snip eye slots, a tea strainer taped over the mouth, sofa cushions belted on as armour, and an electric leaf blower with a paper-tube scope. |
| Marauder | **Sandbag** | Bumper | Wears a reinforced fridge carton with real film-set sandbags strapped on as pauldrons, firing paint-can launchers that lob tennis balls dipped in wet drywall paste to glue enemies' boots down. |
| Reaper | **Jumpcut** | Pogo | A jittery stunt runner with two pressurized fire-extinguisher bottles strapped to a backpack as jump jets, dual glue guns, and a visible fishing-line harness yanking him awkwardly up cliffs. |
| Ghost | **Chroma** ★ | Blackout | A sniper in a baggy lime-green chroma-key morphsuit with tracking X's drawn on his knees, wielding a broomstick rifle and a dollar-store cat laser pointer that summons a giant sandbag painted like a nuke. |
| Hellion | **Burnout** | Backfire | A stripped riding lawnmower with cardboard flames taped to the fenders and a propane weed-burner zip-tied to the hood, blasting fluttering orange silk ribbons through a desk fan. |
| Hellbat | **Wheelie** | Toaster | The exact same lawnmower hoisted permanently upright onto its rear bumper with two broom handles propping it up, the seat bolted sideways as a chestplate and a camp stove roaring out of the grille. |
| Widow Mine | **Squib** | Mousetrap | A ticking kitchen egg timer glued to a wooden rat trap with a bottle rocket taped on top, hiding under a doormat labelled *"TOTALLY SAFE"* while a red bicycle reflector blinks. |
| Cyclone | **Backpedal** | Tailgate | A motorized grocery trolley with its steering welded permanently into reverse, towing a spinning umbrella stand stuffed with bottle rockets and a yellow *"STAY BACK 15M"* bumper sticker. |
| Siege Tank | **Setpiece** | Jackstand | A golf cart clad in corrugated appliance boxes with a drainpipe barrel; to plant itself, four folding ironing boards flip out as stabilizers and a red *"SILENCE ON SET"* bulb flashes before it fires a painted bowling ball. |
| Thor | **Key Grip** ★ | Tallboy | Two stacked refrigerator boxes on aluminium stepladder legs, a folding lawn chair bolted into the chest for the driver, twin leaf-blower arms, and a milk crate of bottle rockets strapped to the shoulders. |
| Viking | **Flipflop** | Foldout | A ceiling fan duct-taped to a folding camp chair; when it lands, the metal legs clatter open with a vicious pinch-hazard snap and it waddles forward on rubber crutch tips. |
| Medivac | **Crafty** | Bandwagon | A suspended foam-core cargo van with a red cross made of electrical tape; underneath glows a blue fish-tank UV healing lamp beside a laundry chute that drops eight troops at once. |
| Liberator | **Chalkline** | Cordon | Two box fans strapped to an inverted traffic cone; when it locks down, it lowers a glowing hula hoop on four strings to mark the kill circle and aims a shop-vac cannon straight into the ring. |
| Raven | **Sparky** | Buzzkill | A floating metal toolbox under a desk-fan rotor with jumper cables dangling like tentacles, a clip-on work lamp for spotting cloaked enemies, and a spring-loaded staple gun it drops as a turret. |
| Banshee | **Tiptoe** | Hushkit | A model helicopter hastily swaddled in a quilted moving blanket and matte-black gaffer tape with *"YOU CANNOT SEE THIS"* chalked on the tail, firing bottle rockets out of paper-towel tubes. |
| Battlecruiser | **Tentpole** ★ | Bigshot | A two-metre miniature built from three taped-together PC towers, a studio microwave for the bridge, and an industrial hairdryer cannon—blown up to 60 m with a door-sized thumbprint and fishing line hauling it across the map on warp. |

#### Buildings (17)

| Answers to | Best Name | Runner-Up | Visual Gag |
|---|---|---|---|
| Command Center | **Basecamp** | Trailer | A cardboard-walled production trailer propped on milk crates with *"HQ – DO NOT MOVE"* stenciled on the roof and four leaf-blower thrusters bolted underneath for emergency liftoff. |
| Orbital Command | **Video Village** | Skycam | Basecamp upgraded with a lawn-chair roof deck, a satellite dish hammered out of a foil-lined wok, and a beach umbrella shading three mismatched CRT monitors. |
| Planetary Fortress | **Lockdown** | Deadbolt | Basecamp welded shut behind sheet-metal garage doors, piled to the eaves with sandbags, and topped with a rotating concrete-mixer drum firing double barrels. |
| Supply Depot | **Crashpad** | Flophouse | Eight cardboard shipping pallets stacked into a tiny bunkroom on car scissor-jacks that cranks frantically below ground level whenever a friendly vehicle honks. |
| Refinery | **Jerrycan** | Fume Hood | A giant red plastic fuel can jammed upside-down over the gas vent with silver dryer-vent ducting, a bicycle pump, and a marker sign reading *"NO SMOKING (DANTE!)."* |
| Barracks | **Callsheet** | Bullpen | A pop-up folding canopy with a deli ticket dispenser, a cardboard cutout of a drill sergeant, and a tall stack of galvanized buckets waiting by the exit flap. |
| Engineering Bay | **Pegboard** | Toolbench | A plywood garage wall covered in chalk outlines of missing wrenches, a bench vice clamping a leaf blower, and a paint roller coating cardboard vests in *"HEAVY-DUTY"* gloss. |
| Bunker | **Pillowfort** ★ | Duckblind | Three appliance boxes taped into an octagon around sofa cushions, broomsticks propping up the roof, and an orange *"75% STORE CREDIT IF RETURNED CLEAN"* receipt stapled to the door. |
| Missile Turret | **Whirligig** | Scarecrow | A spinning plastic patio-umbrella pole topped with a rotating milk crate of bottle rockets and a bicycle headlight sweeping the sky. |
| Sensor Tower | **Baby Monitor** | Boompole | A towering painter's extension pole with a pink plastic nursery intercom taped to the tip, broadcasting static and projecting a giant glowing red garden-hose circle around its detection range. |
| Ghost Academy | **Darkroom** | Pyro Shed | A light-tight photo tent draped in black bin liners with a single glowing red porch bulb over the zipper and a giant cardboard tube marked *"FINALE PROP – DO NOT DROP"* poking out the back. |
| Factory | **Chop Shop** | Carport | A corrugated tin carport overflowing with mismatched tires, an engine hoist dangling a riding mower, and a glossy printout of the $4M trailer tank taped next to a frantic crayon sketch. |
| Armory | **Junk Drawer** | Prop Cage | Three colossal sliding kitchen drawers jammed open with dead AA batteries, bent brackets, mystery bolts, and a cardboard sign reading *"IF IT FITS, IT SHIPS."* |
| Starport | **Rafters** | Windsock | A plywood roof platform propped on oil drums with a crooked masking-tape "H," striped sweatpants flying as a windsock, and a pulley crane hoisting model aircraft onto fishing line. |
| Fusion Core | **Breaker Box** | Genny | A buzzing industrial circuit cabinet wrapped in caution tape, fourteen orange extension cords daisy-chained into one smoking power strip, and a note reading *"DO NOT RUN MICROWAVE AND FLAGSHIP AT SAME TIME."* |
| Tech Lab | **Lean-To** | Sidecar | A crooked corrugated-plastic shed propped against the main hall on two cinderblocks, housing a folding card table and a desk lamp over a blueprint drawn on a pizza box. |
| Reactor | **BOGO** ★ | Twinpack | A second identical doorway hastily sawed into the cardboard wall right next to the first, bridged by a giant fluorescent-pink supermarket *"2-FOR-1"* sticker. |

---

### The Felt (Zerg — Puppet Department & Craft Bin)

#### Units (17)

| Answers to | Best Name | Runner-Up | Visual Gag |
|---|---|---|---|
| Drone | **Swatch** | Thimble | A finger-puppet mole sewn from grey dishcloth with mismatched shirt-button eyes; when ordered to build, it dramatically turns itself inside-out to unfurl a sprawling carpet tent. |
| Overlord | **Piñata** ★ | Beanbag | A lumpy papier-mâché squid hung from six visible white fishing lines, painted in garish craft stripes with a zippered belly that spills felt creatures and stray confetti when popped. |
| Overseer | **Googly** | Peepers | The Piñata upgraded with a dinner-plate-sized plastic rattle-eye glued dead center on its forehead; the black plastic pupil slides wildly to the wrong side every time it banks. |
| Queen | **Seamstress** | Pincushion | A towering padded dressmaker's dummy with four oven-mitt arms, a tomato pincushion strapped to her wrist, and fuzzy slippers that make her shuffle glacially the second she steps off the carpet. |
| Zergling | **Oddsock** ★ | Scruff | A furious mismatched knitted tube sock with plastic fork tines glued inside the heel as teeth, sprinting on a puppeteer's bare forearm sleeved in black felt that nobody bothered to hide. |
| Baneling | **Dye Pack** | Splotch | A neon-green water balloon knotted inside a lumpy pantyhose leg, rolling violently end-over-end until it bursts into a blinding cloud of craft glitter and dish-soap foam. |
| Roach | **Clog** | Hardcase | A squat, armoured wooden Dutch shoe upholstered in thick carpet remnants with stitched leather eyebrows, ducking completely under a throw rug to mend its seams in seconds. |
| Ravager | **Baster** | Slingshot | A Clog with a giant clear turkey baster sewn upright onto its spine, loudly sucking up neon-green dish soap before arcing a glowing papier-mâché gob onto whoever forgets to move. |
| Hydralisk | **Hatpin** | Bristle | A tall striped knee-sock cobra held upright by a bent wire coat hanger with two bamboo knitting needles fanned behind its collar, rapidly spitting coloured sewing pins through a drinking straw. |
| Lurker | **Zipper** ★ | Ripstitch | A crab-shaped corduroy cushion that dives beneath the felt turf, ripping a violent line of giant metallic brass coat-zipper teeth straight through the ground toward your shins. |
| Swarm Host | **Lint Trap** | Ragbag | A bulky felt hump shaped like an overloaded dryer vent that sneezes out frantic waves of tiny cotton-ball minions on coat-hanger wings, then immediately naps behind a ridge until cooldown ends. |
| Infestor | **Pullstring** | Hot-Glue | A bloated velvet pincushion creeping beneath the rug with a hot-glue nozzle for a mouth and a wooden marionette cross it lowers straight onto enemy commanders' helmets. |
| Mutalisk | **Mothball** | Flapper | A floppy felt bat dangling from a coat-hanger mobile, flapping wildly on a bouncing elastic cord as it flicks a shiny shirt button that ricochets noisily off three helmets in a row. |
| Corruptor | **Mildew** | Snag | A damp bath-sponge squid with rubber sink-plungers for tentacles that latches onto massive spaceships and squeezes suspiciously warm soapy green water down onto buildings. |
| Brood Lord | **Carpetbomb** ★ | Dandruff | A colossal rolled-up living-room rug suspended from a mop-handle crossbeam, floating at walking pace while two hidden interns furiously shake dustpan-loads of biting felt scraps out of its fringe. |
| Viper | **Yoink** ★ | Party-Horn | A bug-eyed dragon sock puppet with a coiled paper party-horn for a tongue that shoots out with a loud kazoo *FWEEEET* to hook a 10-ton tank by the bumper and drag it into the mob. |
| Ultralisk | **Doorjam** | Two-Step | A two-person carpet-and-upholstery pantomime monster with a mop-head mane, foam spikes, odd sneakers peeking below, and two massive warehouse push brooms strapped to its cheeks—forever wedging itself sideways in every choke point. |

#### Buildings (19)

| Answers to | Best Name | Runner-Up | Visual Gag |
|---|---|---|---|
| Hatchery | **Hamper** | Ragheap | A house-sized wicker laundry basket lined with purple carpet, vibrating gently as knitted yarn cocoons tumble out of its hinged lid. |
| Lair | **Trunk** | Closet | The Hamper upgraded into a giant mothballed steamer trunk with brass latches popping open and foam tentacles poking out through the cracks. |
| Hive | **Attic** | Hoard | A towering mountain of stacked storage totes, rolled rugs, and glowing fairy-light garlands topped with a wooden pulldown attic ladder that creaks ominously when Tier 3 finishes. |
| Extractor | **Snorkel** | Bellows | A knitted tea-cosy dome pulled tight over the gas geyser with a giant neon-orange foam pool noodle jutting out the top, gurgling loudly. |
| Spawning Pool | **Spin Cycle** | Soak Tub | A plastic paddling pool lined with bubbly green felt where a wooden broomstick furiously stirs dozens of mismatched socks in circles. |
| Evolution Chamber | **Patchwork** | Sewing Kit | An oversized blue butter-cookie tin that holds zero cookies and 400 pounds of tangled thread, safety pins, and spare buttons. |
| Spine Crawler | **Towel Snap** | Whipstitch | A giant knotted terrycloth bath towel mounted on a spring-loaded coat rack that whips violently at intruders and hops away on wooden dowel feet when uprooted. |
| Spore Crawler | **Duster** | Sneezer | A purple ostrich-feather duster glued to a squeaky rubber bike horn, coughing bright clouds of baking flour upward while two googly eyes scan the ceiling. |
| Baneling Nest | **Bleach Vat** | Soapdish | A cracked plastic wash tub overflowing with foamy neon bath-sponge mounds and half-inflated balloons squeaking ominously against each other. |
| Roach Warren | **Mudroom** | Shoe Rack | A sagging hallway entry bench draped in dark carpet remnants, from which armoured wooden Clogs clomp out in stubborn single file. |
| Hydralisk Den | **Loom** | Pinbox | A tangled wooden weaving frame bristling with bamboo knitting needles and hanging half-finished striped sock-cobras. |
| Lurker Den | **Seamripper** | Hemline | A subterranean felt trench propped open by two giant bent safety pins, with jagged brass zipper teeth rattling hungrily along the rim. |
| Infestation Pit | **Snarl** | Glue-Pot | A steaming slow-cooker of melted craft glue surrounded by hopelessly tangled wooden marionette crosses twitching by themselves. |
| Nydus Network | **Crawlspace** | Laundry Chute | A gaping accordion dryer-vent hose sewn into a velvet curtain tunnel, with tiny glowing hand-drawn exit arrows taped inside the throat. |
| Nydus Worm | **Peekaboo** ★ | Draft-Snake | A six-metre accordion dryer hose wearing a giant felt sock-puppet head that bursts out of the dirt with a party-horn roar, unzips its jaw, and spills forty furious Oddsocks onto the floor. |
| Spire | **Coatrack** | Clothesline | A towering wooden hall coat tree wrapped in purple chenille, with felt wings dangling from every brass hook like winter jackets waiting to be grabbed. |
| Greater Spire | **Carousel** | Hall-Tree | The Coatrack mutated into a squeaking dry-cleaner's overhead conveyor rack, spinning giant rolled-up rugs around under clear plastic garment bags. |
| Ultralisk Cavern | **Broom Closet** | Rug-Pit | A crooked hall closet jammed shut with a chair under the doorknob; giant push-broom bristles poke violently through the frame while two muffled voices argue inside about who goes out first. |
| Creep Tumor | **Doily** ★ | Carpet-Tack | A crocheted lace doily pinned into the dirt with a glowing brass thumbtack, steadily unrolling cheap purple hallway runner carpet across the map. |

---

### The Marquee (Protoss — Costume Department, Divas & One Dying Can of Gold Paint)

#### Units (19)

| Answers to | Best Name | Runner-Up | Visual Gag |
|---|---|---|---|
| Probe | **Usher** | Bellhop | A floating brass desk bell with a gold-sprayed holiday bauble for an eye and a little red velvet rope trailing behind; it rings *ding!* to summon a building and glides snootily back to the ore. |
| Zealot | **Bravo** ★ | Showoff | Struts proudly on paint-tin platform shoes in a fringed lampshade helmet, gold-sprayed cardboard breastplate (bare brown cardboard in back where the can sputtered out), shower-curtain cape, and twin buzzing fluorescent tubes wired to a belt car battery. |
| Stalker | **Flake** | Upstage | Four velvet-wrapped barstool legs bolted to a gold-painted soup tureen already peeling in huge strips; when it blinks, a stagehand briefly whips a black curtain across it and shoves an identical prop three metres sideways. |
| Sentry | **Chaperone** | Velvet Rope | A floating gilded vanity mirror dangling brass stanchions on chains; its impassable walls are red velvet ropes with *"VIP ONLY"* signs, and its hallucinations are flat cardboard standees wobbling on easels. |
| Adept | **Stand-In** | Silhouette | A haughty fencer wrapped in shiny gold gift foil who sends out a translucent bedsheet ghost on a broomstick, deciding at the last instant whether to swap places or leave the sheet hanging awkwardly. |
| High Templar | **Tantrum** ★ | Soprano | A dramatic hooded tragedian gliding on a hidden skateboard beneath gold-tasseled dining-room drapes, waving two sparklers to summon an overhead disco-ball "storm" of flashing icicle lights. |
| Dark Templar | **No-Show** ★ | Uncredited | A sulking performer dressed head-to-toe in cheap black stagehand velvet with a silver-foil cardboard scythe and a paper name tag taped to the chest reading *"DO NOT LOOK AT ME."* |
| Archon | **Co-Star** | Double-Bill | Two egomaniac actors stuffed sideways into a single gigantic illuminated paper lantern wrapped in gold cellophane, constantly elbowing each other for control of the arms while flinging handfuls of blinding glitter. |
| Observer | **Critic** | Paparazzo | A floating pair of cheap brass opera glasses wrapped in sheer black pantyhose for "stealth," hovering motionless over your base while a tiny fountain pen scratches disappointed notes in midair. |
| Warp Prism | **Limo** ★ | Tourbus | A stretch-limo hull folded out of shiny gold-foil baking trays; when it opens its warp field, velvet flaps drop down like a miniature red carpet and a neon *"STAGE DOOR"* bulb flickers on. |
| Immortal | **Trophy** | Tenured | A squat four-legged walker welded from gold-plated bowling and high-school drama trophies, firing dual brass candlesticks while an overturned plastic cake dome flashes around it to shrug off tank shells. |
| Colossus | **Floorlamp** ★ | Stilts | Three absurdly tall extendable brass curtain rods striding over cliffs beneath an ornate fringed lampshade, dragging twin red laser pointers across the dirt to ignite strips of orange crepe paper. |
| Disruptor | **Plot Twist** | Bauble | A hovering brass serving cloche wrapped in kitchen foil that launches a blinding mirrored ornament on a clear acrylic rod—sending both armies diving for cover before it shatters into flash-paper sparks. |
| Phoenix | **Hanger** | Uplift | Two brass wire coat hangers taped into swept-forward wings with gold ribbon streamers; to lift an enemy, it lowers a literal wire hook on a fishing reel and dangles the kicking unit helplessly in midair. |
| Void Ray | **Highbeam** | Heatlamp | Three foil-wrapped paper-towel tubes lashed around a salvaged car headlight and a magnifying glass; the longer it stares at one target, the brighter the bulb blazes and the louder the attached hand-vacuum whines. |
| Oracle | **Dazzle** | Freeze-Frame | A hovering gilded picture frame scribbled in yellow highlighter and sequins that swoops over workers firing a hair-straightener beam, dropping glowing *"HOLD FOR APPLAUSE"* floor stickers that freeze anyone who steps on them. |
| Tempest | **Nosebleed** | Balcony | A colossal crescent of unpainted balsa wood coloured over in yellow highlighter and brass thumbtacks, firing glowing gold ping-pong balls from a giant rubber-band slingshot two screens away. |
| Carrier | **Entourage** ★ | Showboat | A massive hollowed-out gilded chandelier chassis plastered with masking tape reading *"CG GOLD PASS PENDING,"* launching eight buzzing yellow Christmas-ornament drones on fishing-line loops while hovering smugly out of reach. |
| Mothership | **Headliner** | Grand Finale | A tabletop crystal-and-tinfoil chandelier hung from thick rope right in front of the skybox, trailing a sheer shower-curtain skirt that "hides" the entire army underneath while a giant paper *"INTERMISSION"* dome slows everyone inside. |

#### Buildings (16)

| Answers to | Best Name | Runner-Up | Visual Gag |
|---|---|---|---|
| Nexus | **Mainstage** | Pavilion | A grand gold-painted cardboard wedding-cake rotunda—magnificent from the front, visibly propped up by unpainted plywood triangles and sandbags if you walk behind it. |
| Pylon | **Sconce** | Footlight | A thrift-store crystal table lamp sprayed metallic gold on one side, balancing a buzzing blue lightbulb on top with a tangled white extension cord snaking out to every nearby building. |
| Assimilator | **Atomizer** | Decanter | A giant gold-foil vintage perfume bottle with a pink velvet squeeze-bulb perched over the gas geyser, politely misting toxic green fumes into crystal mason jars. |
| Gateway | **Stage Door** | Side-Wing | Two gold-sprayed cardboard Roman columns holding up a sagging shower-curtain rod, with a red velvet bathrobe hung across the middle as a curtain. |
| Warp Gate | **Guestlist** | VIP Entry | The Stage Door with its bathrobe tied back by gold tassels and a blazing neon *"ENTER NOW"* vanity bulb switched on above the arch. |
| Forge | **Vanity** | Gildery | A dressing-room mirror ringed with mismatched bulbs, the studio's rattling last can of gold spray paint chained to the counter, and a can of extra-hold hairspray labelled *"PLASMA SHIELD."* |
| Photon Cannon | **Strobe** | Flashbulb | A gilded brass birdcage on a velvet pedestal housing a violently pulsing camera flashbulb on a kitchen turntable, blasting blue sparkles at anyone without a backstage pass. |
| Shield Battery | **Touch-Up** | Powder Room | A hovering pedestal topped with a gold-rimmed hand mirror and a motorized powder puff that blasts glittering blue talcum dust onto anyone whose cardboard armour starts peeling. |
| Cybernetics Core | **Teleprompter** | Libretto | A glowing translucent storage tub on a gilded tripod scrolling a hand-lettered paper-towel roll of dramatic war speeches past a clip-on reading lamp. |
| Twilight Council | **Afterparty** | Salon | A velvet-draped gazebo housing three thrift-store armchairs, a plastic ficus sprayed gold, and a velvet rope keeping cheap Tier 1 extras off the rug. |
| Templar Archives | **Star Suite** | Dressing Room | A plywood shack with a giant cardboard gold star hot-glued to the door, muffled dramatic vocal warmups echoing from inside, and a three-page rider taped to the frame. |
| Dark Shrine | **Blackbox** | Shadowbox | A matte-black refrigerator box turned backward in a forgotten corner of the map with *"PROPS ONLY – IGNORE"* chalked on the side and a foil scythe poking through the air hole. |
| Robotics Facility | **Stagecraft** | Setworks | A curtain-draped workshop of wooden pulleys, half-assembled trophy walkers dangling from coat hangers, and an empty carton of gold spray cans overflowing the recycling bin. |
| Robotics Bay | **Flyloft** | Catwalk | A tall wooden gantry hung with spare brass curtain rods, fringed lampshades, and a hand-lettered sign warning: *"MIND THE HEIGHT – ANTI-AIR CAN SEE UP HERE."* |
| Stargate | **Trapeze** | Curtain Rod | A giant curved brass shower-curtain rod bolted upright onto two gilt picture frames, dangling shiny foil spaceships from clear fishing-line loops. |
| Fleet Beacon | **Premiere** | Playbill | A towering cardboard marquee arch ringed with flickering vanity bulbs—three burnt out—and masking tape across the top reading *"VFX BUDGET PENDING – DO NOT FILM FROM LEFT."* |

---

## 5. Fifteen Running Gags During Play (Small Mechanics)

All fifteen are purely cosmetic/feedback mechanics: zero gameplay advantage, never masking a combat alarm, and fully toggleable under *Jokes: all / few / none*.

1. **The Trailer Sticker Peel:** Your HUD unit portrait starts every life as the $10M ray-traced CG hero from the trailer. The instant you take 1 point of damage, the glossy portrait curls at the corner and peels off like a cheap decal, revealing the actual panicking human in a bucket, sock, or lampshade underneath.
2. **Live Gold-Paint Scarcity:** A little *"CAN WEIGHT: 14%"* gauge sits on the Marquee Mainstage wall and ticks down with every structure and heavy unit built. Past minute 12, freshly spawned Marquee units show progressively less gold—bare cardboard backs, then crinkly kitchen foil, and by minute 20 plain cardboard scribbled with *"GOLD IN POST"* in black marker.
3. **The Boom-Mic Dip:** During big mid-map skirmishes, the out-of-focus shadow of a fuzzy boom microphone occasionally dips into the top edge of the skybox for three seconds while Marge hisses *"Dip it! You're in frame!"* before it jerks out of sight.
4. **Asset #001 (The One Expensive Rock):** Every map contains exactly one absurdly photorealistic, 8K-textured, ray-traced granite boulder surrounded by corrugated cardboard hills. Walk up to it and a tiny brass plaque reads: *"ASSET #001 — REMAINING ART BUDGET: $0.00."* Shooting it throws genuine cinema sparks while every other surface puffs cotton wool.
5. **First-Person Costume Fixes:** Stand still for 8 seconds and your viewmodel nervously repairs its failing prop: Extras slap the side of their zinc bucket so the eye-slot lines up; Bravos smack a flickering fluorescent tube against their thigh until it stops buzzing; Oddsocks flex their fingers to pull the sock back over their wrist. Cancels on the first frame of any input.
6. **The Hot-Glue Tether:** When a Felt unit dies, a gleaming stretched string of melted hot glue briefly tethers its popped-off shirt-button eye to whoever got the kill, snapping back with a tiny rubbery *twang* a second later.
7. **Garrett's Missed Foley Cue:** Once every ~50 big explosions, the cotton-wool fireball blooms in dead silence—followed half a second later by hurried footsteps, a metal baking sheet slammed onto a desk, and a muffled *"Sorry, missed it!"*
8. **The Warehouse Map Edge:** Fly a scout or peer past the map boundary and the alien frontier ends abruptly at propped-up painted plywood flats, cinderblock garage walls, a glowing green fire-exit sign, and a folding table with half a box of donuts.
9. **Friendly Un-Keyed Cloak:** When a teammate cloaks as a Chroma or No-Show, allies don't see a fancy sci-fi shimmer—they faintly see bright neon-green morphsuit seams or a floating white *"VFX PASS #4"* paper tag until combat range (allies-only visual; never compromises enemy stealth readability).
10. **The Store-Credit Receipt:** Whenever Second Unit salvages a Pillowfort or cancels a building mid-construction, a fluttering two-metre hardware-store receipt prints straight out of the rubble and tumbles across the battlefield, itemized down to *"1x Zinc Bucket (Dented) — 75% Store Credit."*
11. **Dante's Mid-Match Note:** If a match stalls into three minutes of passive turtling with zero kills, Dante's voice crackles over the soundstage PA: *"Love the atmosphere, gang—can we try that push again, just with, like, 30% more stakes?"* Nearby idle bots briefly drop their shoulders and sigh in unison.
12. **Pantomime Back-Half Lag:** Whenever a Doorjam executes a sharp 180-degree turn, the rear pair of sneakered legs visibly overshoots by half a step and scrambles to catch up, accompanied by a muffled *"Warn me next time!"* from inside the carpet.
13. **Toby's Tech-Tree Sticky Notes:** Locked units in the spawn menu aren't merely greyed out—they're covered with hand-written yellow sticky notes: *"TOBY HASN'T FINISHED SEWING THIS YET — BUILD A LOOM FIRST"* or *"MARGE LOCKED THE CARPORT — BUILD A CHOP SHOP."*
14. **Emergency Gaffer Repair:** When a Grip repairs a smoking vehicle, instead of sci-fi welding sparks, it aggressively slaps wide silver strips of gaffer tape straight across the flames while the cotton-wool fire obediently tucks itself back inside.
15. **The Budget Victory Screen:** When a match ends, a majestic choir-and-brass victory theme swells for four glorious seconds—then the cassette tape audibly eats itself and slows to a groan, the confetti cannon jams and spits out one crumpled unpaid invoice, and Garrett gives two lonely claps from the booth.

---

## 6. Thirty Unit Voice Lines

Ten per side, written strictly in each faction's voice—no quoted StarCraft lines, no real people, no trademarks.

### Second Unit (10)
1. **Extra** *(spawning)*: *"Bucket's on backwards. Everything's dark. Just point me toward the screaming."*
2. **Extra** *(taking a pep shot)*: *"That wasn't combat stims, that was cold gas-station coffee and a slap."*
3. **Intern** *(dropping from orbit)*: *"I have ninety seconds to mine enough ore to earn a line in the credits!"*
4. **Jumpcut** *(leaping a cliff)*: *"Tell Marge the fishing line's fraying! Tell Marge—oh, okay, we made it!"*
5. **Chroma** *(cloaking)*: *"If anybody mentions they can still see my neon-green ankles, I'm calling the union."*
6. **Setpiece** *(sieging up)*: *"Ironing boards locked. Friendly-fire waivers signed. Everybody clear the front two miles."*
7. **Key Grip** *(clicked repeatedly)*: *"I'm two fridge boxes on stepladders and they still expect me to solo the air force."*
8. **Crafty** *(healing troops)*: *"Stand under the fish-tank lamp, drink your lukewarm water, and get back out there."*
9. **Tiptoe** *(cloaking)*: *"Shhh! I'm stealth! Ignore the lawnmower engine, I wrapped a blanket around it!"*
10. **Tentpole** *(warping across the map)*: *"Crew, hold the microwave door shut—we're jumping to the other side of the table!"*

### The Felt (10)
11. **Oddsock** *(spawning)*: *"Where's my match?! Who took my match?! I'll chew their knees off!"*
12. **Swatch** *(ordered to become a building)*: *"Oh sure, 'just turn into a laundry hamper,' he says. Do you have any idea what that does to my seams?"*
13. **Googly** *(spotting a cloaked unit)*: *"I see him! Wait—my pupil slid left—okay, NOW I see him!"*
14. **Seamstress** *(walking off-carpet)*: *"I am wearing house slippers, sweetheart, I am NOT sprinting to the third."*
15. **Clog** *(burrowing to heal)*: *"Excuse me, ducking under the rug for five seconds—Toby, hit me with the hot glue!"*
16. **Pullstring** *(mind-controlling an enemy flagship)*: *"Look at me, I'm a fancy captain! Pew-pew! Shoot your own friends! Hahaha!"*
17. **Mothball** *(harassing workers)*: *"Nice sweater! Be a shame if twelve of us ate it and left before your turrets woke up!"*
18. **Carpetbomb** *(moving slowly)*: *"We're coming! Stop pinging! Do you know how heavy a soaked living-room rug is?!"*
19. **Yoink** *(abducting a Siege Tank)*: *"Ooh, is that bolted down? Doesn't look bolted down! Mine now!"*
20. **Doorjam** *(wedged in a ramp)*: *"Front half, turn left! No, YOUR left! Stop stepping on my shoelaces, we're getting shot!"*

### The Marquee (10)
21. **Usher** *(summoning a building)*: *"Behold, a monument of eternal glory—just please don't walk behind it, the struts are showing."*
22. **Bravo** *(charging)*: *"Tremble before my blazing twin tubes of—hang on, the battery cable snagged—NOW TREMBLE!"*
23. **Flake** *(blinking away)*: *"I do not retreat; I exit dramatically to a more flattering angle!"*
24. **Chaperone** *(dropping a forcefield)*: *"I'm so sorry, darlings, this ramp is strictly VIP until your army finishes dying."*
25. **Tantrum** *(casting storm)*: *"You dare clump your Extras before me?! Enjoy three seconds of aggressive Christmas lighting!"*
26. **No-Show** *(revealed by a scan)*: *"How vulgar! Shining a work-light on a performer during a stealth monologue!"*
27. **Co-Star** *(overlapping voices)*: *"Together we are invincible!" / "Stop elbowing my ribs, you're taking up the whole lantern!"*
28. **Floorlamp** *(taking anti-air fire)*: *"I am a dignified titan of light—why on earth is a backyard bottle rocket hitting my hat?!"*
29. **Entourage** *(launching drones)*: *"Go forth, my little ornaments! Handle the rough stuff while I hover dramatically over this cliff!"*
30. **Headliner** *(arriving late)*: *"At last, the star arrives! Tell the enemy they may surrender once my shower curtain settles."*
