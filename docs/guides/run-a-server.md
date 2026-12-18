# Run a server

## Put it online

```sh
cargo das release sky_race
```

makes `releases/sky_race` with one program and one folder. Copy it to a Linux machine with a processor of the same kind, and glibc 2.34 or newer, such as Ubuntu 22.04 or Debian 12. It needs nothing else.

```sh
./server --address 127.0.0.1:7000 --files web --name play.example.com
```

Browsers only allow the graphics and threads that the engine needs on pages with `https`. The server does not do that itself. Put a web server such as Caddy or nginx before it, which passes on everything to port 7000, also WebSockets, and keeps the `Host` header. `--name` is the name that people type. Other names are refused.

| Setting | Does |
|---|---|
| `--address 127.0.0.1:7000` | Where it listens. Keep it on this address when a web server is before it |
| `--quick 0.0.0.0:443` | Where players also come in by WebTransport, over UDP. See below |
| `--certificate chain.pem --key key.pem` | The certificate for that, the same as your web server has |
| `--name play.example.com` | A name it may be opened under. May be given more than once |
| `--worlds 4` | Up to four worlds. A new one starts when the others are full |
| `--people my.people` | Remembers how good each player is, for the next match and the next start. Works together with `--worlds` |
| `--keep my.world` | Keeps the world in this file, every 5 seconds and at the end. For one world that lives on, so not together with `--worlds` |
| `--finish 1800` | After an update, seconds that a match of the old version may still take |
| `--tools` | Lets programs on this machine look at the world and change it. **Never on a public server** |

## No waiting for lost packets

By WebSocket, one packet that gets lost holds up everything after it. That is seen as a stutter on a poor connection. With `--quick`, pages use WebTransport instead, where news that is late is left out. Nothing in a game changes.

- A web server cannot pass this on, so players reach the server itself: open the port for **UDP** in the firewall. The web server keeps the same port for TCP, but switch off its own HTTP/3, which wants that UDP port too. For Caddy that is `servers { protocols h1 h2 }`. Or choose another port, such as `--quick 0.0.0.0:7443`.
- It needs a certificate that browsers trust. When the files change, the server takes the new ones within an hour, and nobody is disconnected.
- About 1 in 10 networks may not let UDP through. Pages there take a WebSocket after two seconds at the most, by themselves. The numbers on the page (`F3`) say which one it is.
- During an update the old version keeps the UDP port until its last match ends. New players use WebSockets until then.
- The encryption is good, but not yet one that a future quantum computer could not break.

`cargo das play` switches it on with a certificate of its own, for this computer only.

## Update while people play

1. Put the new program and page in place. `cargo das release` does that without disturbing a server that runs from the same folder. When you copy it yourself, copy to a new name and rename.
2. Send the running one the signal `HUP` right after that: `kill -HUP <its number>`. Until then, whoever opens the page gets the new page from the old server.

New players go to the new version. Matches of the old one end first. When `Rules::may_end_now` says yes, or after `--finish`, their players move over. A kept world closes for a moment, and its players reconnect by themselves. If the new version does not start, the old one goes on and says why.

## Kept worlds

- A field that a kept world does not have gets its starting value. New and removed fields need no work. A renamed one counts as new, so its old value is lost unless you do something about it.
- To move old values, raise `Rules::VERSION` and write `Rules::upgrade`. A copy of the old world is made first.
- Beside the file is a folder with copies: one an hour for a day, one a day for two weeks. Copy them to another machine too. To go back, stop the server and put a copy in place of the file.
- Try an update with a copy of the real world before you do it for everyone.

## People's data

- A player is a random number in their browser. The server keeps no name, address or password.
- With `--people` it also keeps one guess of how good they are, for up to two years after their last visit.
- `data-do="forget-me"` deletes the account from the world, its file and the file of people at once. Copies may still hold it for up to 14 days. Say so in your privacy policy.
- What your own rules keep about somebody goes in `Rules::forget`. The server names what you forgot.

### Only for people of a certain age

Put this into `page.html`. Nothing is sent before they answer, and only yes or no is kept, in their browser.

```html crates/client/examples/age.html
<div class="age" data-least-age="13" hidden>
  <p class="ask">When were you born?</p>
  <input name="month" type="number" placeholder="Month"> <input name="year" type="number" placeholder="Year">
  <button data-do="my-age">Go on</button>
  <p class="what">That date cannot be right.</p>
  <p class="no">Sorry, you cannot play this.</p>
</div>
<style>
  .age { position: fixed; inset: 0; display: grid; place-content: center; gap: 12px; background: #14181d; z-index: 9; }
  .age[hidden], .age .no, .age .what, .age[data-is="too-young"] > * { display: none; }
  .age[data-is="too-young"] .no, .age[data-is="unclear"] .what { display: block; }
</style>
```

Do not say what the limit is, or people type what they need to. Anybody can lie or clear their browser, and which age is right depends on the country, so **ask a lawyer before children can find your game**.

## When something goes wrong

- Lines that begin with `PROBLEM` need somebody. The server goes on.
- `cargo das time save name`, on a server with `--tools`, writes the last minutes to a file. `./server --replay file` plays them again and says where they differ.

## One world over several servers

Each server runs a part of the world that cannot affect the others, such as a star. Ships go from one to another with everyone inside, and the page follows without loading again. Try it on your own computer:

```sh
cargo das play farreach 7000 near=sol,ember
```

On real machines, each server gets a name, its neighbours, and a secret that all of them know:

```sh
./server --address 10.0.0.1:7000 --files web --name sol.example.com --keep sol.world \
  --here sol --neighbour ember=10.0.0.2:7000,ember.example.com --secret secret.txt
```

After the name comes the address where this server reaches the neighbour, and then the one where browsers do.

- **What a game does:** it tells `Depart { what, to, with }` when something leaves, and gives it a new `Spot` in `Rules::arrive`. `games/farreach/server/src/stars.rs` does both. Components that hold a tick need `party.tick(..)`, because every world has its own clock.
- **Nothing is lost or doubled,** also when a server is killed on the way. That needs `--keep` on all of them.
- **If the neighbour is down,** the way is closed, and `Route.open` says so. A ship that was already leaving comes back after about 6 seconds, unless it may have arrived. Then it waits until the neighbour is back.
- **Use a private network between servers.** What they send each other is not encrypted.
- **Busy servers share their work.** Give a part of the world that nothing outside affects a `Movable { name }`, such as a star with its planets or an arena. When a server needs over 70% of its time for 10 seconds, and a neighbour has room, the part that helps most goes there with everyone inside. Then nothing else moves for a minute.
  - `Rules::may_move` can say no, such as in the middle of a match. `Rules::arrive` puts the part into its new world.
  - `whereabouts(world, name)` says where a part is. A server that never had it answers `Unknown`. The one where it started always knows the next step.
  - One part cannot be split. If a single fight is too much for one machine, this does not help.
  - It was tested with small worlds and made-up load. No sample uses it yet.
- **Take care with old copies.** If you go back to an older copy of one world, ships that left it since then are in both.
- **Deleting an account** reaches every server where that player has been, as soon as it runs.
- Whoever opens the page of one server is sent on to the one where they are. But somebody who opens the page of a server where they have never been starts there as somebody new.

## Measured so far

On an i7-10700K, one Lowlight world with 500 fighters takes 4.3 to 4.5 ms of the 16.7 ms that a tick has, and 5.8 to 7.1 ms in the slowest 1 in 100, and sends each player about 507 kbit/s. That is about 250 Mbit/s for all of them, so ask what your host charges for it. It spreads its work over up to 8 cores. Fewer make it slower: 9.3 ms in the slowest 1 in 100 with 3 cores, and 10.3 ms with 2. Four programs that only count, on this machine with its 16 threads, changed nothing. While others compiled, which also needs much memory, single steps took two or three times as long, so do not put such work next to a full world.

### What a player costs

Ask the running server, with the prices of your own host in dollars, for a GB that goes out and for an hour of the machine:

```sh
cargo das cost data=0.09 machine=0.20
```

It counts what players really got since the server started. Data is the larger part: at the full 507 kbit/s it is about 0.23 GB for each player and hour.

Not done yet: running under heavy load for days.
