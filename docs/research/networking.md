# Networking for the engine: transport, replication, feel, server, testing

Date read: 2026-12-14. Every link below was opened, or its data fetched, on that day. Pages that refused us are listed under [What could not be verified](#what-could-not-be-verified).

## How to read this

Marks on claims:

| Mark | Meaning |
|---|---|
| [P] | Primary source: the maker's own docs, code, talk or paper |
| [S] | Secondary source: someone else's account |
| [M] | Measured here, on one desktop machine. See [Appendix 1](#appendix-1-what-was-measured-here) |
| [D] | Derived: our own arithmetic or our own design judgement |
| [U] | Unverified. Do not rely on it yet |

**What the older project notes were used for.** Two notes from an earlier repo were read for *needs* only: 1,000 players on one server, a persistent world, digging and building. No design choice here rests on them. Where no outside source settles a choice, it is marked "needs experiment" and named in [section F.6](#f6-experiments-that-must-settle-open-choices).

Terms used throughout:

- **Authority**: the machine whose answer counts. Here, always the server.
- **Tick**: one fixed step of the simulation, with a number.
- **Replication**: copying chosen server state to clients and keeping it current.
- **Snapshot**: the state of many objects at one tick.
- **Prediction**: the client runs its own player's movement at once, without waiting for the server.
- **Reconciliation** (or rollback and replay): when the server's answer differs, the client goes back to it and re-runs its later inputs.
- **Interpolation**: drawing other objects slightly in the past, between two known states.
- **Datagram**: one small packet that may be lost or arrive out of order.
- **Stream**: ordered bytes that always arrive, later if packets are lost.
- **Interest management**: deciding which objects each client is told about.

---

## Summary of the recommendation

| Topic | Recommendation |
|---|---|
| Transport | WebTransport first, WebSocket as fallback, one interface over both. No WebRTC |
| Hosting | A machine with its own public IP and open UDP. Not Fly.io or Cloudflare's proxy for game traffic |
| Replication | Per-component "latest state wins", in datagrams, filled by priority up to a byte budget |
| Local player | Predicted and replayed. Other things interpolated 100 ms in the past |
| Rates | 60 Hz tick for movement, slower rates for other systems, 20 Hz send, 256 kbit/s per client |
| Interest | 32 m grid, 128 m default radius, with a larger radius for landmarks |
| 1,000 players | One process, many threads. Split by region only if a load test fails |
| Saving | World state in SQLite, copied to object storage. No event sourcing |
| Versions | The server serves its own client. The two always match exactly |
| Author's API | A few words on a component, one input struct, request functions that run on the server |

---

## A. Transport

### A.1 Browser support today

WebTransport is a browser API for datagrams and streams over HTTP/3, which runs on QUIC, which runs on UDP.

| Browser | WebTransport since | `serverCertificateHashes` since | Source |
|---|---|---|---|
| Chrome, Edge | 97 / 98 | 100 | [caniuse](https://caniuse.com/webtransport), [MDN data](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/WebTransport.json) [P] |
| Firefox | 114 | 125 | same [P] |
| Safari on macOS | 26.4 (24 March 2026) | 26.4 | same, [Apple release notes](https://developer.apple.com/documentation/safari-release-notes/safari-26_4-release-notes.md) [P] |
| Safari on iOS | 26.4 | 26.4 | same [P] |

- MDN calls it "Baseline 2026, newly available" since March 2026 ([MDN](https://developer.mozilla.org/en-US/docs/Web/API/WebTransport)) [P].
- Global use share with support is 92.14% ([caniuse](https://caniuse.com/webtransport)) [P]. The rest need a fallback.
- It works in Web Workers ([MDN](https://developer.mozilla.org/en-US/docs/Web/API/WebTransport)) [P]. So the network code can run off the drawing thread.
- One source says macOS itself must be 26.4, not only Safari. The page could not be opened (expired certificate). [U]

**It is not finished.** The IETF draft is version 17, dated 2 November 2026, in working group last call ([datatracker](https://datatracker.ietf.org/doc/draft-ietf-webtrans-http3/)) [P]. The W3C API is a Candidate Recommendation dated 30 July 2026 ([W3C](https://www.w3.org/TR/webtransport/)) [P]. Known rough edges:

- Chrome is renaming the datagram buffer settings ([Chrome intent](https://groups.google.com/a/chromium.org/g/blink-dev/c/dc9HgoHa74k)) [P].
- An open Firefox bug reports datagrams dropped silently when the page raises the send buffer above about 200 full datagrams. The default setting is safe ([bug 2079425](https://bugzilla.mozilla.org/show_bug.cgi?id=2079425)) [P].
- The "low latency" congestion option is a hint. The spec says no browser has such an algorithm yet ([spec source](https://raw.githubusercontent.com/w3c/webtransport/main/index.bs)) [P].

### A.2 Datagrams or streams

Datagrams are not resent, but they are encrypted and they obey congestion control ([RFC 9221](https://www.rfc-editor.org/rfc/rfc9221.html)) [P]. Congestion control means the sender slows down when the network is full. One datagram cannot be split across packets [P].

| Data | Carrier | Why |
|---|---|---|
| Positions, health, animation state | Datagram | A newer value replaces a lost one |
| Player input | Datagram, each repeating recent inputs | A lost packet costs nothing |
| Requests (dig, build, trade), chat | One ordered stream | Must arrive, in order |
| Terrain and large first loads | Separate streams, lower priority | Large, must arrive, must not delay the rest |

Limits to design for:

- Read the maximum datagram size from the browser and from the server library. It can change ([quinn](https://docs.rs/quinn/latest/quinn/struct.Connection.html)) [P]. About 1,200 bytes is the safe minimum ([web-transport README](https://github.com/moq-dev/web-transport)) [P].
- When quinn's send buffer is full it drops the *oldest* datagram first ([quinn](https://docs.rs/quinn/latest/quinn/struct.Connection.html)) [P]. That is what we want for state.
- Per-packet overhead is about 55 bytes for IP, UDP, QUIC and encryption [D].

### A.3 Certificates

| Case | Method | Source |
|---|---|---|
| Local development | The dev server makes a short-lived certificate. The page pins its hash with `serverCertificateHashes`. It must be ECDSA P-256 (not RSA) and valid for under two weeks | [MDN](https://developer.mozilla.org/en-US/docs/Web/API/WebTransport/WebTransport) [P] |
| Public server with a name | ACME, the protocol for automatic free certificates. `instant-acme` 0.8.6 is maintained and used in production | [README](https://github.com/djc/instant-acme) [P] |
| Self-hosted server with no name | Let's Encrypt issues certificates for bare IP addresses since 15 January 2026. They last 160 hours and need the `shortlived` profile | [Let's Encrypt](https://letsencrypt.org/2026/01/15/6day-and-ip-general-availability) [P]. `instant-acme` has an `Ip` identifier ([code](https://raw.githubusercontent.com/djc/instant-acme/main/src/types.rs)) [P] |

The IP certificate matters. A player can host a server without buying a domain.

One catch for home and LAN servers: Chrome 147 and later limits WebTransport from a public page to a local address ([MDN data](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/WebTransport.json)). It shows a permission prompt ([Chrome status](https://chromestatus.com/feature/5126430912544768)) [P]. Serving the page from the same local server should avoid it. [U]

### A.4 When UDP is blocked

| Measurement | Blocked | Source |
|---|---|---|
| Google, 2017 | 4.4% of clients blocked, 0.3% rate-limited | [IETF 99 slides](https://datatracker.ietf.org/meeting/99/materials/slides-99-maprg-the-quic-transport-protocol-design-and-internet-scale-deployment-01.pdf) [P] |
| RIPE Atlas, 2016 | 2 to 4% of access networks | [paper](https://ar5iv.labs.arxiv.org/html/1612.07816) [P] |
| APNIC, 2025 | Chrome did not use QUIC in 11% of tests; far more in China | [APNIC](https://blog.apnic.net/2025/06/17/a-quic-progress-report/) [P]. Upper bound only: other causes are mixed in |

No newer direct figure was found. **Plan for 5 to 10% of players on the fallback** and measure it (experiment E4). The QUIC guidance itself has a section titled "The Necessity of Fallback" ([RFC 9308](https://www.rfc-editor.org/rfc/rfc9308.html)) [P].

The WebTransport spec allows a fallback over HTTP/2, and Safari describes it ([WebKit](https://webkit.org/blog/17862/webkit-features-for-safari-26-4/)) [P]. We found no Rust server library offering it, so use our own WebSocket fallback [D].

- Start both connections. Give WebTransport a short head start. Keep whichever is ready first.
- On WebSocket everything shares one ordered pipe, so one lost packet delays all that follow. This is called head-of-line blocking.
- Therefore the server must keep at most one or two unsent state packets queued per client, and drop state *before* writing it.
- A shipped precedent: Vintage Story added UDP for creature movement and drops to TCP automatically where UDP fails ([1.20 notes](https://www.vintagestory.at/blog.html/news/v120-rc6-lore-update-the-journey-r392/)) [P].

### A.5 WebRTC data channels

WebRTC data channels also give unreliable messages, and have worked in browsers for years. Chrome's docs say an HTTP/3 server is generally simpler to run than a WebRTC one, which needs three more protocols: ICE, DTLS and SCTP ([Chrome](https://developer.chrome.com/docs/capabilities/web-apis/webtransport)) [P].

With Safari now on WebTransport, the main reason to use WebRTC is gone. **Skip it.** It also runs on UDP, so it does not help the blocked group unless we run relays. Keep it for voice (section D.8). If ever needed, `str0m` 0.26 supports data channels ([str0m](https://github.com/algesten/str0m)) [P].

### A.6 Rust server libraries

Versions are from the crates.io API on 2026-12-14.

| Crate | Version, date | What it is | Judgement |
|---|---|---|---|
| [quinn](https://github.com/quinn-rs/quinn) | 0.11.12, 2026-09 | QUIC with datagrams. 191 million recent downloads | **Use.** The common base |
| [web-transport-quinn](https://github.com/moq-dev/web-transport) | 0.14.0, 2026-11 | WebTransport on quinn. 2.2 million recent downloads | **Use.** Accepts both old and new handshake names and handles Safari's one-session limit ([notes](https://raw.githubusercontent.com/moq-dev/web-transport/main/rs/web-transport-proto/README.md)) [P] |
| [wtransport](https://github.com/BiagioFesta/wtransport) | 0.7.2, 2026-08 | WebTransport on quinn | Its README says it is not completely production-ready [P]. Second choice |
| [quiche](https://github.com/cloudflare/quiche) | 0.30.1, 2026-11 | Cloudflare's QUIC and HTTP/3. Runs their edge [P] | Mature. README does not mention WebTransport. `web-transport-quiche` adds it |
| [s2n-quic](https://github.com/aws/s2n-quic) | 1.93.0, 2026-12 | Amazon's QUIC | Mature. README does not mention WebTransport or HTTP/3 datagrams [P] |
| [noq](https://github.com/n0-computer/noq) | 1.7.0, 2026-12 | A quinn fork that adds draft QUIC extensions | Keep as an alternative backend |
| [h3-webtransport](https://github.com/hyperium/h3) | 0.1.3, 2026-12 | WebTransport on the h3 crate | Early version numbers |

**Main transport risk.** The newest draft requires a QUIC extension called `reset_stream_at` on both sides ([draft 17](https://www.ietf.org/archive/id/draft-ietf-webtrans-http3-17.html)) [P]. The quinn-based crate does not send it, so strict peers cannot connect ([notes](https://raw.githubusercontent.com/moq-dev/web-transport/main/rs/web-transport-proto/README.md)) [P]. If browsers become strict, quinn-based servers break until fixed. Guard against this:

1. Hide the library behind our own small interface.
2. Run a nightly test against Chrome, Firefox and Safari beta builds.
3. The WebSocket fallback then doubles as insurance.

### A.7 Hosting and proxies

| Platform | Can it carry our QUIC? | Source |
|---|---|---|
| Bare metal or a plain VM with a public IP | Yes | [D] |
| Fly.io | **No, in practice.** Docs say QUIC is not supported on UDP services, flows can move between machines, and there is no date for support. UDP also needs a dedicated IPv4 | [Fly docs](https://docs.fly.io/networking/udp-and-tcp) [P] |
| Cloudflare normal proxy | No. HTTP/3 to the origin is not supported | [Cloudflare](https://developers.cloudflare.com/speed/optimization/protocol/http3/) [P] |
| Cloudflare Spectrum | UDP is an Enterprise paid add-on only | [plans](https://developers.cloudflare.com/spectrum/protocols-per-plan/) [P] |
| AWS Network Load Balancer | Yes. It passes QUIC through and keeps a client on one target by connection ID, since November 2025. Not with dual-stack or security groups, and one QUIC listener per balancer | [AWS](https://aws.amazon.com/about-aws/whats-new/2025/11/aws-network-load-balancer-quic-passthrough-mode), [listener rules](https://docs.aws.amazon.com/elasticloadbalancing/latest/network/create-listener.html) [P] |
| Kubernetes with Agones | Agones runs fleets of game servers. It joined the CNCF at Sandbox level in March 2026. Good for many short rooms, more than one persistent world needs | [CNCF](https://www.cncf.io/blog/2026/03/23/agones-moves-to-the-cncf-a-new-era-for-open-source-multiplayer-game-infrastructure/) [P] |
| Caddy, Envoy | Not documented for WebTransport. Envoy's extended CONNECT over HTTP/3 is marked alpha | [Caddy](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy), [Envoy](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/http/upgrades) [P] |

**Rule:** the game server ends QUIC itself. Web pages and assets may sit behind any CDN.

### A.8 Cost of egress

Egress is data sent out to players. At our budget of 256 kbit/s, 1,000 players connected all month use 256 Mbit/s, or about 84 TB [D]. Real use will be lower, since players come and go.

| Host | Price | 84 TB a month [D] |
|---|---|---|
| OVH Game-2 (16 cores, 64 GB) | $401 a month with 1 Gbit/s unmetered and game DDoS protection ([OVH US](https://us.ovhcloud.com/bare-metal/game/)) [P] | $0 extra |
| Hetzner dedicated | Unlimited on the default 1 Gbit port ([docs](https://docs.hetzner.com/robot/general/traffic/)) [P]. Server prices rose sharply in 2026; no current price could be verified [U] | $0 extra |
| Fly.io (Europe, North America) | $0.02 per GB ([pricing](https://docs.fly.io/about/pricing)) [P] | about $1,700 |
| AWS | about $0.09 per GB for the first tier ([Akamai comparison](https://www.akamai.com/lp/cloud-egress-savings-estimator)) [S] | up to about $7,600 |
| Edgegap | $0.10 per GB, containers limited to 24 hours ([pricing](https://edgegap.com/resources/pricing)) [P] | about $8,400 |

**Bandwidth price, not CPU price, decides the host.** Unmetered bare metal wins by a wide margin.

---

## B. Replication

### B.1 The five basic methods

| Method | What is sent | Good at | Bad at | Fit |
|---|---|---|---|---|
| Snapshot + interpolation (Quake 3, Source) | All visible state, compressed against the last state the client confirmed | Small arenas where everything moves | Large worlds at rest; cost follows object count | Partly |
| **Delta state per component** (Tribes, Unreal, Unity, replicon) | Only changed components, latest value, chosen by priority | Large worlds, tight byte limits, crowds | More bookkeeping per client | **Yes** |
| Deterministic lockstep | Only inputs. All machines compute the same world | Thousands of units, few players | Everyone waits for the slowest. All clients hold all secrets | No |
| Rollback with inputs only (GGPO, Photon Quantum) | Only inputs, with prediction | Fighting games, small matches | Everyone simulates everything | No |
| Commands and events | One-off messages | Actions, chat, effects | Not a way to keep state correct | Alongside |

Why not lockstep or rollback for the whole world:

- Fiedler puts GGPO-style games at 4 to 8 players, perhaps 32 ([network models](https://mas-bandwidth.com/choosing-the-right-network-model-for-your-multiplayer-game/)) [P].
- Photon Quantum states a limit of 128 players ([Quantum](https://doc.photonengine.com/quantum/current/quantum-intro)) [P].
- Quantum's own docs say secrets and fog of war are "easily hackable" since each client holds all state ([cheat protection](https://doc.photonengine.com/quantum/current/manual/cheat-protection)) [P]. An open web client makes that worse.

### B.2 What each system does, and what to copy

| System | How it works | Copy |
|---|---|---|
| **Quake 3** | Keeps 32 past states per client. Sends the difference from the last confirmed one. A table of field names, offsets and bit sizes drives the encoder. Lost packets need no special case ([Sanglard](https://fabiensanglard.net/quake3/network.php)) [S] | Generate the encoder from a field table. Never resend old state |
| **Source** | Draws others 0.1 s in the past by default, or two updates, whichever is larger ([SDK code](https://raw.githubusercontent.com/ValveSoftware/source-sdk-2013/master/src/game/client/cdll_bounded_cvars.cpp)). Rewinds targets by at most 1 s ([SDK code](https://raw.githubusercontent.com/ValveSoftware/source-sdk-2013/master/src/game/server/player_lagcompensation.cpp)) [P] | Two updates of delay. Bounded rewind |
| **Tribes** | Per object and per client, a bit mask of changed state. When a packet is reported lost, its bits are set again unless newer data has gone. Objects are written in priority order until the packet is full. 128 players on modems at about 2 KB/s ([paper](https://www.gamedevs.org/uploads/tribes-networking-model.pdf)) [P] | **The core of our design** |
| **Overwatch** | 16 ms ticks. The client runs ahead by half the round trip plus one tick. If its inputs arrive late, it runs slightly faster to refill the server's buffer ([Edgegap write-up](https://edgegap.com/blog/game-backend-deep-dive-overwatch-2016-netcode-architecture-rollback)) [S]. Built on an ECS ([GDC](https://www.gdcvault.com/play/1024001/-Overwatch-Gameplay-Architecture-and)) [P] | Client clock ahead, small speed changes |
| **Rocket League** | 120 Hz physics. The server buffers inputs. The client predicts everything, including the ball. At 200 ms ping a correction re-runs 24 steps. It works well for the ball, less well for other cars ([slides](https://media.gdcvault.com/gdc2018/presentations/Cone_Jared_It_Is_Rocket.pdf)) [P] | Input buffer. Predict physics only when it is the game |
| **Unreal Iris** | Turns changed state into compact form once, then shares it between connections. Separate filter and priority steps ([intro](https://dev.epicgames.com/documentation/en-us/unreal-engine/introduction-to-iris-in-unreal-engine)). Still opt-in and labelled Experimental in 5.9 docs ([page](https://dev.epicgames.com/documentation/en-us/unreal-engine/iris-replication-system-in-unreal-engine)) [P] | **Encode once, share with all** |
| **Unreal Mover** | Movement written once with rollback. Experimental in 5.9 ([Mover](https://dev.epicgames.com/documentation/en-us/unreal-engine/mover-in-unreal-engine)) [P] | The idea. Note Epic has not finished it either |
| **Fortnite** (Replication Graph) | 100 players and about 50,000 replicated objects. Objects sit in grid cells with ready-made lists. Resting objects cost nothing ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/replication-graph-in-unreal-engine)) [P] | Grid lists, dormancy |
| **Unity Netcode for Entities** | One packet of fixed size per tick. Priority is importance times ticks since last sent ([docs](https://docs.unity3d.com/Packages/com.unity.netcode@1.8/manual/optimization/optimize-ghosts.html)). Attributes set who receives a component ([docs](https://docs.unity3d.com/Packages/com.unity.netcode@1.8/manual/ghostcomponentattribute.html)) [P] | Priority rule. Attribute-based API |
| **Photon Fusion** | `[Networked]` properties and one update function that runs predicted ([docs](https://doc.photonengine.com/fusion/current/manual/data-transfer/networked-properties)) [P] | Simplicity of marking |
| **SpacetimeDB** | A database that runs game logic and pushes table rows over a WebSocket protocol ([2.0 changes](https://spacetimedb.com/docs/upgrade)) [P]. The game BitCraft uses one global module, one module per world region, and a relay between them ([repo](https://github.com/clockworklabs/BitCraftPublic)) [P] | Region split with explicit messages. Its table of safe schema changes |
| **Roblox** | Server authority with prediction became generally available on 9 July 2026 ([release](https://devforum.roblox.com/t/full-release-ship-fair-and-competitive-games-with-server-authority/4727993)). Authors bind one function that runs on both sides. Inputs are the only client data trusted ([docs](https://create.roblox.com/docs/projects/server-authority.md)) [P] | **The closest model for our API** |
| **lightyear, bevy_replicon** | Bevy libraries. replicon handles replication, with per-client visibility and priority ([docs](https://docs.rs/bevy_replicon/latest/bevy_replicon/)). lightyear adds prediction on top, and moved onto replicon in 0.27 ([releases](https://github.com/cBournhonesque/lightyear/releases)) [P] | Prior art and a yardstick |
| **Valve Deadlock** | A Steam support page reportedly gives 60 ticks/s for it, and 64 for Counter-Strike 2. The page would not load for us. No entity or bandwidth detail was found [U] | Nothing to copy with confidence |
| **Star Citizen** | A fixed set of servers per shard, each owning a territory. As of August 2026, servers started on demand cover new instances only, not the shared world ([letter, wiki copy](https://starcitizen.tools/Comm-Link:Letter_from_the_Chairman_-_2026-08-27)) [S]. The 4.0 preview ran 500 players per shard ([wiki](https://starcitizen.tools/Server_meshing)) [S] | A warning: splitting live space is very slow to build |
| **Minecraft** | Block edits are grouped per 16×16×16 section, 12 bits of position each. Digging is guessed on the client and confirmed by sequence number. Chunk sending is paced by the client's own measured speed ([protocol](https://minecraft.wiki/w/Java_Edition_protocol/Packets)) [S] | **All three, for digging and building** |
| **Folia** | Splits the world into groups of chunks that tick in parallel and never touch each other's data ([overview](https://docs.papermc.io/folia/reference/overview)). Its test server peaked near 330 players; 16 cores advised ([FAQ](https://docs.papermc.io/folia/faq/)) [P] | Region ownership rules, if we ever need them |

### B.3 Making state small

Fiedler's worked example takes one moving cube from 321 bits to 80 bits before any delta coding. Position takes 50 bits and rotation 29 bits. With deltas, a changed position averages 26 bits. His target was 256 kbit/s for 901 cubes at 60 Hz ([snapshot compression](https://gafferongames.com/post/snapshot_compression/)) [P].

Terms: **quantising** means rounding a number to a fixed step so it needs fewer bits. **Bit packing** means writing fields with no padding.

Our record for one moving creature or player [D]:

| Field | Encoding | Bits |
|---|---|---|
| Short ID, per client | Assigned when it enters interest | 16 |
| Which groups follow | Mask | 8 |
| Position x, z | Within a 32 m cell, 2 mm step | 14 + 14 |
| Position y | Over 256 m, 4 mm step | 16 |
| Facing | 1.4 degree step | 8 |
| Speed, action, flags | Game-defined | 16 to 20 |
| **Total** | | **about 12 bytes** |

So one 1,100-byte datagram carries about 90 updates.

Positions relative to a cell make most baseline deltas unnecessary. That removes the need to store past states per client. Add delta coding later only if experiment E5 shows a real gain.

**Round on both sides.** Fiedler rounds the full state on client and server before each step, so both compute from the same numbers ([state synchronization](https://gafferongames.com/post/state_synchronization/)) [P]. Roblox warns that rounding also causes slow drift in some joints ([deep dive](https://devforum.roblox.com/t/server-authority-tech-deep-dive-engineering-insights/4624565)) [P]. Do it for predicted components only.

### B.4 Priority and fairness

Each client has a number per object, the **priority accumulator**. Each send, add the object's priority. Send the highest first until the packet is full. Reset those sent. Leave the rest to grow, so nothing starves ([state synchronization](https://gafferongames.com/post/state_synchronization/)) [P].

Default priority: near beats far, moving beats still, in front beats behind. A thing the player just touched goes first [D]. Authors can multiply it.

Effect in a crowd, with 12-byte records at 20 Hz [D, using in-range counts from M]:

| 1,000 players standing in | In range (128 m) | One datagram per send | Two per send |
|---|---|---|---|
| 200 m × 200 m | 665 | each updated 2.7 times/s on average | 5.5 times/s |
| 2 km × 2 km, plus 5,000 creatures | 74 | all changes sent | all changes sent |

Priority makes near ones much faster than the average and far ones slower. Whether that looks good is experiment E2.

### B.5 Interest management

| Layer | Method | Default |
|---|---|---|
| Coarse | Grid of 32 m cells | Always on |
| Distance | Enter at 128 m, leave at 144 m, so edges do not flicker | Per component or per kind |
| Landmarks | Large buildings, big fires, bosses get a wider radius | 512 m |
| Rules | Owner only, team only, all | Declared on the component |
| Line of sight | Optional; for player-against-player games | Off |

Reference points: Minecraft's multiplayer simulation distance defaults to 10 chunks, or 160 blocks ([wiki](https://minecraft.wiki/w/Simulation_distance)) [S]. Roblox streams with a 64-stud minimum and 1,024-stud target ([docs](https://create.roblox.com/docs/workspace/streaming.md)) [P].

Line of sight is worth having later. In Valorant the first version cost about 50% of server frame time. Precomputed visibility between map cells cut it to under 2% ([Riot](https://www.riotgames.com/en/news/demolishing-wallhacks-valorants-fog-war)) [P]. A diggable world cannot fully precompute this, so it needs its own test.

For ores and hidden rooms, do not send what is sealed inside rock. Paper's anti-xray replaces hidden ores with fake blocks for this reason ([Paper](https://docs.papermc.io/paper/anti-xray/)) [P].

### B.6 Published rates and bandwidth

| Game or engine | Tick | Send or bandwidth | Source |
|---|---|---|---|
| Valorant | 128 Hz | | [Riot](https://www.riotgames.com/en/news/peeking-valorants-netcode) [P] |
| Rocket League | 120 Hz | | [slides](https://media.gdcvault.com/gdc2018/presentations/Cone_Jared_It_Is_Rocket.pdf) [P] |
| Unity Netcode default | 60 Hz | Same as tick unless set | [API](https://docs.unity3d.com/Packages/com.unity.netcode@1.8/api/Unity.NetCode.ClientServerTickRate.html) [P] |
| New World (2,500 players, 7,000 AI) | 30 Hz | | [AWS](https://aws.amazon.com/blogs/gametech/the-unique-architecture-behind-amazon-games-seamless-mmo-new-world/) [P] |
| Minecraft / Folia | 20 Hz | | [Folia](https://docs.papermc.io/folia/reference/overview) [P] |
| Tribes | 31 inputs/s | 2 KB/s on a modem | [paper](https://www.gamedevs.org/uploads/tribes-networking-model.pdf) [P] |
| Fiedler's million-player design | 100 Hz | 1 Mbit/s up, 100 Mbit/s down per player | [post](https://mas-bandwidth.com/creating-a-first-person-shooter-that-scales-to-millions-of-players/) [P] |

The last row shows why priority matters. Sending thousands of nearby players at full rate needs 100 Mbit/s each.

Reliable per-player figures for survival games were not found. Hosting blogs quote 2 to 5 Mbit/s for Rust, with no method given. [U]

### B.7 Client and server versions

A web game has an advantage here: the page can always load the matching client.

- **On the wire: exact match.** Hash the list of components, inputs and messages. Refuse a different hash. replicon does this with a protocol hash ([docs](https://docs.rs/bevy_replicon/latest/bevy_replicon/)) [P].
- Name client files by that hash. The connect answer tells an old tab which build to load. The tab reloads itself and resumes.
- Do not support mixed versions on the wire. It is a large cost with little gain for a browser game [D].
- **Saved data is different.** It outlives every build. See section D.4.

### B.8 Build or adopt

| Option | For | Against |
|---|---|---|
| lightyear on Bevy | Has prediction, interpolation, WebTransport and wasm ([README](https://github.com/cBournhonesque/lightyear)) [P] | Tied to Bevy's version. Its 0.27 backend move left per-component priority and deltas behind at first; deltas returned in 0.28 ([releases](https://github.com/cBournhonesque/lightyear/releases)) [P] |
| bevy_replicon + own prediction | Active (0.45.11, 2026-12-06), has priority and visibility [P] | Whole bytes, not bits. Needs Bevy's ECS on both sides |
| SpacetimeDB | Persistence and logic in one | WebSocket protocol only as documented. Logic must live in its functions. Crate licence is listed as non-standard on crates.io [P] |
| **Own replication layer on quinn** | Fits any ECS. Encode-once. Bit packing. Owns the author's API, which is the product | We must write and test it |

**Recommendation: write our own.** The core is a change mask, a grid, an accumulator and a bit writer. The API in front of it is what makes this engine easy. If the engine picks Bevy's ECS, run replicon as the yardstick first (experiment E7).

---

## C. Feel

### C.1 The timeline

| Who | Drawn at | Why |
|---|---|---|
| Your own body | Now, ahead of the server | No input delay |
| Everything else | About 100 ms in the past | Two updates at 20 Hz, so one lost packet does not show |
| Things you are driving or pushing | Now, by a prediction | They must react to you |

Two updates of delay is the default in both Source ([code](https://raw.githubusercontent.com/ValveSoftware/source-sdk-2013/master/src/game/client/cdll_bounded_cvars.cpp)) and Unity ([API](https://docs.unity3d.com/Packages/com.unity.netcode@1.8/api/Unity.NetCode.ClientTickRate.html)) [P]. Fiedler is more careful: he uses about 150 ms at 30 updates/s to survive two lost packets in a row ([snapshot interpolation](https://gafferongames.com/post/snapshot_interpolation/)) [P]. So start at two updates and let the delay grow on bad links.

### C.2 Each technique

| Technique | Default | Basis |
|---|---|---|
| Prediction and replay | Keep unconfirmed inputs. On the server's answer, drop confirmed ones, reset, re-run the rest | [Gambetta](https://www.gabrielgambetta.com/client-side-prediction-server-reconciliation.html) [P] |
| Mismatch limit | Ignore differences under about 2 cm | Roblox uses 0.1 stud ([deep dive](https://devforum.roblox.com/t/server-authority-tech-deep-dive-engineering-insights/4624565)) [P] |
| Clock sync | The server reports how early each input arrived. The client speeds up or slows down by up to 10% to stay two ticks early | Unity: target 2 ticks, 0.9 to 1.1 speed ([API](https://docs.unity3d.com/Packages/com.unity.netcode@1.8/api/Unity.NetCode.ClientTickRate.html)). Rocket League's slides describe the same method ([slides](https://media.gdcvault.com/gdc2018/presentations/Cone_Jared_It_Is_Rocket.pdf)) [P] |
| Jitter buffer | Hold others' updates and release them on schedule. Size it from measured variation × 1.25 | Unity's scale ([API](https://docs.unity3d.com/Packages/com.unity.netcode@1.8/api/Unity.NetCode.ClientTickRate.html)) [P] |
| Missing input | Repeat the last one | Rocket League ([slides](https://media.gdcvault.com/gdc2018/presentations/Cone_Jared_It_Is_Rocket.pdf)) [P] |
| Smoothing after a correction | Fix the simulation at once. Keep the drawn offset and shrink it by 5% (small errors) to 15% (over 1 m) per frame at 60 Hz | [Fiedler](https://gafferongames.com/post/state_synchronization/) [P] |
| Teleports | Never interpolate across a declared jump | Unity's `MaxSmoothingDistance` ([docs](https://docs.unity3d.com/Packages/com.unity.netcode@1.8/manual/ghostfield-synchronize.html)) [P] |
| Lag compensation | On a hit request, rewind target positions to what the shooter saw. Cap at 250 ms | Method from Source, which caps at 1 s ([code](https://raw.githubusercontent.com/ValveSoftware/source-sdk-2013/master/src/game/server/player_lagcompensation.cpp)) [P]. Our lower cap is [D] |

**The cost of rewinding:** a player who has just reached cover can still be hit. A lower cap limits this. It is a game choice, so expose it.

### C.3 Projectiles

| Kind | Method |
|---|---|
| Instant shots | A request with the aim and the tick seen. The server rewinds and decides. The client shows flash and sound at once |
| Slow projectiles (arrows, rockets) | The client creates one at once. The server creates the real one on the same tick. The engine matches the two and merges them |
| Creature projectiles | Server only, interpolated |

Matching uses a hash of the tick and the starting components in lightyear ([prespawning](https://cbournhonesque.github.io/lightyear/book/concepts/advanced_replication/prespawning.html)) [P]. Roblox calls it instance stitching ([docs](https://create.roblox.com/docs/projects/server-authority.md)) [P]. We can use tick, owner and a counter, which is simpler [D].

### C.4 Physics objects

Unreal offers two useful modes ([networked physics](https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview)) [P]:

1. **Predictive interpolation**: the server owns it. The client's own push shows at once and blends back. Cheaper.
2. **Resimulation**: the client re-runs physics from the server's state. More CPU, memory and traffic.

Defaults: loose objects use mode 1. A vehicle you drive uses mode 2. Nothing else is resimulated.

Resimulation cost is real. Roblox states that correcting 100 ms costs about 6.25 times a normal frame's physics ([deep dive](https://devforum.roblox.com/t/server-authority-tech-deep-dive-engineering-insights/4624565)) [P].

Exact equality between browser and server is **not** needed, because the server corrects the client. Closer results mean fewer corrections, though. Rapier can give identical results across platforms, including wasm, with its `enhanced-determinism` feature ([Rapier](https://rapier.rs/docs/user_guides/rust/determinism)) [P].

### C.5 Digging and building

Follow Minecraft's method ([protocol](https://minecraft.wiki/w/Java_Edition_protocol/Packets)) [S]:

1. The client shows the change at once and sends a request with a number.
2. The server checks reach, tool and permission, then changes the world.
3. Everyone nearby gets the edit, grouped by section.
4. The requester gets "done up to number N". Guesses up to N are then replaced by the server's truth.

This is simpler than rollback and handles refusals cleanly. The body must be replayed against the terrain *including* open guesses, or a player will bounce at a wall just dug away [D].

### C.6 Write once, run on both sides

The common pattern across Roblox, Unity and Fusion is one step function that:

- reads the input for this tick,
- reads and writes only state marked as predicted,
- runs at a fixed step,
- does no drawing, sound or outside calls.

Rust can enforce more of this than those engines. The compiler can reject a predicted function that writes an unmarked component, or that asks for a server-only one [D].

| The engine does it | The author declares it |
|---|---|
| Buffers, sends and repeats inputs | What is in the input |
| Clock sync and jitter buffers | Nothing |
| Saves, restores and replays predicted state | Which components are predicted |
| Interpolates and smooths | Which fields are positions or angles (built-in types already are) |
| Priority, budget, interest | Who may see it: near, owner, all |
| Rewinds targets on request | That a request is an aimed hit |
| Merges predicted spawns | That a spawn happens in a predicted function |
| Suppresses repeated effects in replays | Effects are sent through `Effects`, not played directly |
| Reach and rate checks | The numbers |
| Game rules | **Always the author**: may this player do this? |

---

## D. The server

### D.1 The loop

One clock at 60 Hz. Systems declare a slower rate when they can [D].

1. Take in arrived inputs and requests.
2. Run predicted systems with this tick's inputs.
3. Run accepted requests, in arrival order.
4. Run server systems due this tick. Spread slow ones, so they do not all fall on one tick.
5. Step physics. Record positions for rewinding.
6. Every third tick: encode changed state once, then fill each client's packet in parallel.
7. Copy changed state to the save thread.

When overloaded: first slow distant creatures, then drop sends to 10 Hz, and only then let the tick slip. Report each step.

### D.2 A thousand players in one world

| Way | Who does it | Good | Bad |
|---|---|---|---|
| **One process, parallel systems** | Common in ECS engines | Simple rules. Any two things can interact | Limited to one machine |
| One process, independent regions | Folia | Uses many cores | Every cross-region action needs a message. A crowd becomes one region |
| Fixed regions on several machines | New World: 7 compute servers and 4 entry servers per world, 2,500 players ([AWS](https://aws.amazon.com/blogs/gametech/the-unique-architecture-behind-amazon-games-seamless-mmo-new-world/)) [P]. BitCraft: one module per region [P] | Proven at this scale | Handover at borders. All gameplay code must allow for it |
| Regions that split under load | Star Citizen, still partial after years | In theory unlimited | Extremely hard |

**Regions do not solve crowds.** A thousand players in one square are one region in every scheme. Priority and budgets solve crowds.

What we measured [M], for networking only:

| Work for 1,000 clients | Cost |
|---|---|
| Interest, priority and packet filling, 6,000 things over 4 km² | 3 ms on one core per send |
| Same, everyone in a 200 m square, no creatures | 6 ms on one core, 3 ms on eight threads |
| Same, with 5,000 creatures in that square too | 45 ms on one core, 8 to 10 ms on eight threads |
| QUIC: 20,000 datagrams/s of 1,100 bytes out, 30,000 small ones in | 0.8 to 1.1 cores |
| QUIC memory for 1,000 connections | about 60 MB |

At 20 sends per second the budget is 50 ms per send. So **networking for 1,000 players fits in one machine with room to spare**. Game simulation is the unknown: 1,000 moving bodies on terrain, plus creatures.

**Decision: one process first.** Be clear about the evidence. No shipped game we found proves 1,000 players in one process. Folia's public figure is about 330. New World used eleven machines for 2,500. So this choice **needs experiment E1**, and the fallback is fixed regions.

Keep three rules so a later split stays possible:

1. All persistent things belong to a 32 m cell.
2. Systems that touch far-apart things must do so by message.
3. The connection layer talks to the world only through a queue of plain bytes. It can then move to its own process.

The first split, if any, should be that connection layer. New World's entry servers do this job. It also helps restarts and DoS defence.

### D.3 Sleeping worlds

Minecraft moves nothing far outside a square around each player ([wiki](https://minecraft.wiki/w/Simulation_distance)) [S]. For creatures and settlements we need more than a stop. Three levels [D]:

| Level | When | What runs |
|---|---|---|
| Live | Within 128 m of a player | Everything, at full rate |
| Coarse | Within 512 m, or marked important | Decisions once a second. No physics |
| Asleep | Elsewhere | Nothing. On waking, compute what the elapsed time did |

The author writes one `catch_up(elapsed)` function per system that matters: crops, hunger, smelting, settlement stock. A world with no players sleeps completely and costs only storage.

Risk: catch-up and live results can differ, and players will exploit the gap. That is experiment E8.

### D.4 Saving

| Approach | For | Against |
|---|---|---|
| Event log only | Full history | Replaying old events needs old code. Replay grows without end |
| Snapshots only | Simple | Loses the last seconds |
| **Snapshots of changed cells, plus a log for valuable actions** | Bounded loss. Item trades are safe. Audit trail for admins | Two paths |

Recommended [D]:

- **World:** one SQLite file per world. Rows are cells, entities, players. Whether it keeps up with 1,000 players digging **needs experiment E9**. In WAL mode (changes go to a side file first) readers do not block the one writer ([SQLite](https://www.sqlite.org/wal.html)) [P].
- With `synchronous=NORMAL`, a power cut can lose the last commits but writers rarely wait [P]. Use `FULL` for trades and purchases.
- **Check the bundled SQLite version.** A rare corruption bug with several connections was fixed in 3.51.3 [P].
- **Write rate:** changed cells every 5 seconds, from a copy, on another thread. For scale, New World's store handles about 800,000 writes per 30 seconds ([AWS](https://aws.amazon.com/blogs/gametech/the-unique-architecture-behind-amazon-games-seamless-mmo-new-world/)) [P].
- **Moves of items** between two holders happen in one transaction. This stops duplication after a crash.
- **Backup:** Litestream streams SQLite changes to object storage ([Litestream](https://litestream.io/)) [P]. Cloudflare R2 costs $0.0185 per GB-month with free egress ([R2](https://developers.cloudflare.com/r2/pricing/)) [P].
- **Accounts across worlds:** Postgres, separate from the game server.

**Changing saved components.** SpacetimeDB's rules are a good guide: adding a column at the end with a default is automatic; changing a type is refused ([migrations](https://spacetimedb.com/docs/databases/automatic-migrations)) [P]. Ours:

- Save each component under a fixed name with a version number. Rust type names must not leak into saves.
- Added fields need a default. Anything else needs an upgrade function from the previous version.
- Upgrade a cell when it is loaded, plus a slow background sweep. SpacetimeDB documents the same lazy pattern ([incremental migrations](https://spacetimedb.com/docs/databases/incremental-migrations)) [P].
- Keep a small sample save from every release. Load all of them in CI.
- The build fails if a saved struct changes and its version does not.

`postcard` has a stable byte format, but its docs do not address changing types ([postcard](https://docs.rs/postcard/latest/postcard/)) [P]. So the version number is essential.

### D.5 Restarting without kicking players

A persistent world cannot run in two processes at once. So the usual method of draining old connections, as in Cloudflare's udpgrm ([blog](https://blog.cloudflare.com/quic-restarts-slow-problems-udpgrm-to-the-rescue/)) [P], does not fit.

- **Stage 1:** save, exit, start, load only cells near players. Clients keep their screen, reconnect with a resume token, and continue. Goal: under 5 seconds of pause (experiment E6).
- **Stage 2:** move the connection layer to its own small process. It holds the connections while the world process restarts.
- Warn players through the engine: "world updating" rather than an error.
- If the wire hash changed, the client reloads its code from cache during the pause.

### D.6 Rooms, accounts, admin

| Need | Recommendation |
|---|---|
| Finding a world | A small HTTP list of worlds and rooms. No matchmaker in the engine. Open Match 2 is still a "public preview" ([repo](https://github.com/googleforgames/open-match2)) [P] |
| Many short rooms | Several worlds in one process first. Agones or similar later |
| Sign-in | Guest by default, upgradable to a passkey or an outside login [D] |
| Connecting | WebTransport sends no cookies ([W3C](https://www.w3.org/TR/webtransport/)) [P]. The web service issues a short-lived signed token. The client sends it as its first message, not in the URL. The netcode standard describes this pattern, with expiry and single use ([standard](https://github.com/mas-bandwidth/netcode/blob/main/STANDARD.md)) [P] |
| Origin | The server must check the `Origin` header ([draft 17](https://www.ietf.org/archive/id/draft-ietf-webtrans-http3-17.html)) [P] |
| Admin | Built in: roles, kick, ban, mute, teleport, invisible watch, roll back an area, who-changed-this. Every admin action is logged |
| Observing | Per tick: time per system, late ticks. Per client: round trip, loss, bytes by component, mispredictions by component, fallback or not. Prometheus format and trace spans |

"Bytes by component" and "mispredictions by component" deserve an in-game panel. They answer most author questions.

### D.7 Cheating and abuse

The client is open. Assume it is fully rewritten.

| Attack | Defence |
|---|---|
| Speed, flight, teleport | Clients send inputs, never positions. Roblox made the same choice ([docs](https://create.roblox.com/docs/projects/server-authority.md)) [P] |
| Seeing through walls or rock | Do not send it (section B.5) |
| Aim bots, scripts | Cannot be prevented in a browser. Limit by design; detect by statistics; let admins act |
| Fast repeated requests | Rate per request type, declared. Roblox limits to about 500 calls/s per client ([docs](https://create.roblox.com/docs/reference/engine/classes/RemoteEvent.md)) [P]. Paper kicks above 500 packets/s averaged over 7 s ([Paper](https://docs.papermc.io/paper/reference/global-configuration/)) [P]. Ours should be far lower |
| Bad bytes | The reader must return an error on any input: no crash, no unbounded memory. Fuzz it always |
| Faked source addresses | QUIC "retry" makes a client prove its address before the server spends memory ([quinn](https://docs.rs/quinn/latest/quinn/struct.Incoming.html)) [P]. Turn on under load |
| Large floods | Needs the host. OVH includes game DDoS protection ([OVH](https://us.ovhcloud.com/bare-metal/game/)) [P]. Whether its filters accept our QUIC traffic is [U] |
| Many fake accounts | Limits per address, plus a browser check such as [Turnstile](https://developers.cloudflare.com/turnstile/) at sign-in |

### D.8 Voice and text

- **Text:** in the engine, on the ordered stream. Channels: near, team, world. Include rate limits, mute, block, report with context, and a hook for a filter service.
- **Voice:** do not build it. Use a WebRTC media server. LiveKit's server is open source; its cloud costs $0.0005 per minute per participant above the allowance ([LiveKit](https://livekit.com/pricing)) [P]. 1,000 people in voice for an hour is then about $30 [D]. Cloudflare's service costs $0.05 per GB after 1,000 GB free ([Cloudflare](https://developers.cloudflare.com/realtime/sfu/pricing/)) [P].
- The game server decides who hears whom, from positions.
- Chat between strangers brings legal duties in some countries. The UK regulator's page refused our fetch, so this is [U]. Get advice before opening public chat.

---

## E. Testing

| Need | Method | Basis |
|---|---|---|
| Bad networks | A simulated link inside the process: delay, variation, loss, reordering, duplicates, bandwidth limit. Seeded, so it repeats. Same interface as the real transport | Roblox ships this in its editor ([release](https://devforum.roblox.com/t/full-release-ship-fair-and-competitive-games-with-server-authority/4727993)) [P]. `turmoil` runs many hosts deterministically in one thread, with partitions and UDP ([docs](https://docs.rs/turmoil/latest/turmoil/)) [P] |
| On by default | Local play runs at 80 ms round trip and 1% loss, unless turned off | [D]. Otherwise authors never see the problem |
| Replays | Record inputs, requests, seed and build hash. The server re-runs them. State hashes per tick show where a run differs | [D] |
| Faster than real time | Whole client and server under a fake clock | TigerBeetle simulates a full cluster with faults at 1,000× speed ([docs](https://docs.tigerbeetle.com/concepts/safety/)) [P] |
| Missing saved data | A test mode that saves and reloads the world every tick, and compares | Factorio's "heavy mode" ([wiki](https://wiki.factorio.com/Desynchronization)) [P] |
| Desync | Client and server compare predicted state. Count and log by component. In tests, more than a set number fails the build | [D] |
| Bots | Two kinds: in-process (thousands, cheap) and over real QUIC (hundreds per machine). Both use the author's own input and request types | BitCraft's repo includes load-test bots ([repo](https://github.com/clockworklabs/BitCraftPublic)) [P] |
| Browsers | Nightly run of real Chrome, Firefox and Safari against the server | Because the draft still moves (A.6) |

Bot scripts to keep: idle, walk far, crowd to one point, dig and build constantly, join and leave storm, hostile bytes.

---

## F. The recommended design

### F.1 In one paragraph

The server owns everything and runs at a fixed 60 Hz. The browser sends inputs and requests. The player's own body is predicted by the same Rust function the server runs, compiled to wasm. All else is drawn 100 ms in the past. The server sends each client one or two datagrams 20 times a second. They hold the most important changed components near that player. Digging, building and trading are requests on an ordered stream. Terrain arrives on separate streams. Where UDP is blocked, the same messages go over WebSocket.

### F.2 Defaults

| Setting | Default | Basis |
|---|---|---|
| Tick | 60 Hz for predicted systems; AI 10 Hz; world systems 1 Hz | Unity's default is 60. New World ran 30 at 2,500 players. **Needs experiment E1** |
| State send | 20 Hz | [D]. **Needs experiment E2** |
| Input | One per tick, sent 30 times/s, each packet repeating the last 6 | Tribes sent each three times [P] |
| Datagram size | 1,100 bytes, lower if the path needs it | A.2 |
| State budget | 256 kbit/s per client; up to 512 in crowds | Fiedler's target is also 256 [P] |
| Terrain budget | 1 Mbit/s while loading, paced by the client | Minecraft's pacing [S]. Rate **needs experiment E3** |
| Interpolation delay | 100 ms, growing with jitter | Source and Unity [P] |
| Input lead | 2 ticks | Unity [P] |
| Interest radius | 128 m; landmarks 512 m; cells 32 m | [D], near Minecraft's 160 blocks. Tune in E2 |
| Rewind cap | 250 ms | [D] |
| Save | Changed cells every 5 s; trades at once | [D] |

Total traffic at 1,000 players: up to 256 Mbit/s out and about 45 Mbit/s in [D].

### F.3 What the author sees

This is a sketch. It has not been compiled.

```rust
use engine::prelude::*;

// ---- State. Nothing is sent or saved unless it says so. ----

#[derive(Component, Net)]
#[net(near, predict, save)]          // seen by those nearby; owner's client runs it ahead
pub struct Body { pub pos: WorldPos, pub vel: Velocity, pub facing: Angle }

#[derive(Component, Net)]
#[net(near, save)]                   // others see it; not predicted
pub struct Health(#[net(max = 100)] pub u8);

#[derive(Component, Net)]
#[net(owner, save(v = 2, from = bag_v1))]   // only its owner; saved; upgraded from version 1
pub struct Bag { pub slots: Vec<Stack> }

#[derive(Component, Net)]
#[net(save)]                         // never leaves the server
pub struct Mood { pub hunger: f32, pub fear: f32 }

// ---- Input: what the player is holding down, every tick. ----

#[derive(Input, Default, Clone)]
pub struct Controls { pub walk: Stick, pub look: Look, pub jump: bool }

// ---- Runs now in the browser, for real on the server, and again on a correction. ----

#[predicted]
fn walk(mut me: Mine<(&Controls, &mut Body)>, ground: &Ground, step: Step) {
    let (c, body) = me.get();
    body.vel = steer(body.vel, c.walk, c.look, step);
    if c.jump && ground.under(body.pos) { body.vel.y = 6.0; }
    move_and_slide(body, ground, step);
}

// ---- Requests: ask once, the server decides. ----

#[derive(Request)]
#[request(reach = 5.0, per_second = 8)]      // the engine checks these first
pub struct Dig { pub at: BlockPos }

#[server]
fn dig(ask: Asked<Dig>, mut ground: Edit<Ground>, mut bags: Query<&mut Bag>) -> Reply {
    let block = ground.get(ask.at);
    if !may_dig(ask.player, ask.at) { return Reply::no("This land is claimed"); }
    ground.set(ask.at, Block::AIR);
    bags.get_mut(ask.player)?.add(block.drops());
    Reply::yes()
}

#[guess(Dig)]                                // optional: show it before the answer
fn dig_guess(ask: &Dig, ground: &mut Guess<Ground>) { ground.set(ask.at, Block::AIR); }

// ---- Aimed hits: targets are put back where the player saw them. ----

#[derive(Request)]
#[request(per_second = 4, rewind)]
pub struct Swing { pub aim: Look }

// ---- One-off effects: may be lost, never state. ----

#[derive(Event)]
#[event(near = 40.0)]
pub struct Sparks { pub at: WorldPos }

// ---- Server-only systems choose a rate and how to catch up after sleep. ----

#[server(every = "100ms", catch_up = hunger_after)]
fn hunger(mut moods: Query<&mut Mood>, step: Step) { /* ... */ }
```

The words an author must learn:

| Word | Meaning |
|---|---|
| `near`, `owner`, `all` | Who is sent it. With none of these, it stays on the server |
| `predict` | The owner's client runs it ahead |
| `save` | It survives a restart |
| `#[predicted]`, `#[server]` | Where a function runs |
| `Input`, `Request`, `Event` | Held down; asked once; happened once |

Compile errors that teach, rather than bugs at run time:

- A `#[predicted]` function writes a component without `predict`.
- A `#[predicted]` function reads a component the owner is not sent.
- A saved struct changed without a new version.
- A `Request` has no rate limit.

Randomness in predicted functions comes only from `step.rng`, which gives the same numbers on both sides.

**TypeScript** gets generated types for reading replicated state and sending requests. Use it for menus and overlays. Predicted gameplay is Rust, because it must be the same code on both sides. If authors must write gameplay in TypeScript, the server has to run TypeScript too. That is a separate, large decision.

### F.4 Build order

Each step ends in a test. Do not start the next until it passes.

| # | Step | Done when |
|---|---|---|
| 1 | Transport interface with three versions: in-process with simulated bad network, WebTransport, WebSocket | The same echo test passes on all three, in three browsers |
| 2 | **Two browser tabs in one world.** Positions sent whole at 20 Hz, others interpolated | Two tabs see each other walk. Killing the server and restarting it reconnects both |
| 3 | Input, prediction, replay, clock sync, smoothing | At 150 ms and 5% loss, walking feels local. Mispredictions near zero when walking alone |
| 4 | The `Net` derive: masks, quantising, acks, owner-only | Adding a component needs one attribute. Fuzzing finds no crash |
| 5 | Grid interest, priority, byte budget | 200 bots in one spot never exceed the budget |
| 6 | Requests, guesses, terrain edits and terrain streaming | Two players dig one block at once. Both end with the same world |
| 7 | Saving, upgrades, resume token, restart | Restart under 5 s with 50 bots digging. No item lost or doubled |
| 8 | Bots, per-component panel, replays, metrics | One command starts 300 bots and prints a report |
| 9 | Accounts, connect tokens, rate limits, admin tools, text chat | Hostile bot cannot slow others |
| 10 | Creature levels: live, coarse, asleep, with catch-up | 10,000 creatures exist, 500 are live, the tick holds |
| 11 | Rewind for hits, predicted projectiles, driven vehicles | Tests at 0, 80 and 200 ms |
| 12 | **1,000 bots**, spread and crowded, on the chosen host, for 24 hours | 99% of ticks on time. Budget held. No memory growth |
| 13 | Public test with real people | Fallback share and round trips measured |
| 14 | Only if 12 fails: connection layer in its own process, then fixed regions | The failing number improves |

Steps 1 to 4 are the riskiest to change later. Steps 5 to 8 make it real.

### F.5 Main risks

| Risk | Likelihood | Response |
|---|---|---|
| WebTransport draft changes break Rust servers | Medium | Own interface, nightly browser tests, WebSocket fallback |
| Simulation, not networking, fails at 1,000 | Medium | Experiment E1 early, before content is built on 60 Hz |
| A crowd looks poor at 3 to 5 updates/s for far players | Medium | E2. Then simpler data for far players |
| Authors find `predict` confusing | Medium | Only the built-in character needs it at first. Most games never write one |
| Few hosts pass QUIC cheaply | Known | Bare metal. Do not promise one-click cloud hosting yet |
| Catch-up differs from live simulation | High | E8, and author-visible tests |
| Splitting regions later proves hard | Medium | The three rules in D.2 |

### F.6 Experiments that must settle open choices

No outside source decides these for our case.

| Name | Question | Method | Pass mark |
|---|---|---|---|
| **E1 Tick** | 60 or 30 Hz? | 1,000 bots walking with real collision on diggable terrain, plus 500 live creatures | Under 8 ms per tick at 60 Hz, else use 30 |
| **E2 Crowd** | Is 20 Hz and 256 kbit/s enough? | 1,000 bots in 200 m. People compare 10, 20, 30 Hz and one or two datagrams | Viewers do not notice near players stutter |
| **E3 Terrain** | Size of terrain and edits on the wire | Record real digging. Compare edit lists, whole sections, zstd and lz4 | New area visible in 2 s at 10 Mbit/s |
| **E4 Fallback** | How many need WebSocket, and how does it feel? | Log on the first public page. Bots with 2% loss on TCP | Share known. Playable at 2% loss |
| **E5 Delta** | Is baseline delta coding worth its memory? | Same recorded session, with and without | Over 25% smaller |
| **E6 Restart** | How long is the pause? | Restart under load with a large world | Under 5 s |
| **E7 Yardstick** | Is our own layer better than bevy_replicon? | Same world and bots on both | Fewer bytes or less CPU by a clear margin. If not, adopt replicon |
| **E8 Catch-up** | Does sleeping equal living? | Run a settlement live for a day and asleep for a day | Stock within 5% |
| **E9 Save load** | Does SQLite keep up? | 1,000 bots digging and trading for an hour. Kill the process at random | No late ticks from saving. No item lost or doubled. At most 5 s of digging lost |

E1 and E2 come first. They can be done with step 5's code.

---

## What could not be verified

- Deadlock's netcode beyond a reported 60 Hz tick.
- Current share of networks that block UDP. The figures are from 2016 and 2017.
- Bandwidth per player in shipped survival games.
- Overwatch's numbers from the talk itself. We used a write-up.
- Star Citizen's current live player cap. Reports of 700 to 800 exist.
- Hytale's networking. Its support site refused our fetch.
- Hetzner's current server prices, and AWS egress prices from AWS's own page.
- Whether OVH's game DDoS filters pass custom QUIC traffic.
- Whether a page served from a LAN server avoids Chrome's local network prompt.
- The web search allowance ran out partway through. After that, only known pages could be opened. So Rust (the game), Minecraft player records and Photon bandwidth were not pursued further.
- Valve's developer wiki, Hytale's support site and the UK regulator's site refused automated reading. Valve's published source code was used instead of its wiki.

## Appendix 1: what was measured here

Machine: Intel i7-10700K, 8 cores and 16 threads, Linux under WSL2, Rust 1.100.1, release build. The programs were throwaway and are not in this repo.

**Packet filling.** 1,000 clients. 20 Hz. Things move at random. Each changed thing is encoded once as 12 bytes. Things are sorted into 32 m cells. Each client collects things within 128 m, adds to a priority accumulator, picks the top ones that fit in 1,100 bytes, and copies them. Median over 100 sends. It leaves out loss handling, visibility rules and real component data, so real costs will be higher.

| World side | Creatures | In range | 1 thread | 8 threads |
|---|---|---|---|---|
| 8 km | 5,000 | 5 | 0.7 ms | 0.7 ms |
| 2 km | 5,000 | 74 | 3.0 ms | 1.2 ms |
| 200 m | 0 | 665 | 6.2 ms | 2.8 ms |
| 200 m | 5,000 | 3,999 | 46 ms | 8 to 10 ms |

**QUIC.** quinn 0.11, 1,000 real connections over loopback. The server sends each 20 datagrams/s of 1,100 bytes and receives 30/s of 60 bytes. Server CPU over four runs: 0.82, 0.83, 0.91 and 1.14 cores. Memory: about 60 MB. This is plain QUIC without the WebTransport layer, on loopback, with no real network card or loss. Treat it as a lower bound.
