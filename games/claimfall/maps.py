"""Draws the maps of maps.toml, and checks them.

    python3 -I games/claimfall/maps.py              all maps: checks, pictures and MAPS-CHECKED.md
    python3 -I games/claimfall/maps.py dry_quarry   one map, without writing the table

A map is written for one side. The other side is the same, turned by half around the middle, so nobody can draw it unfair.
Needs Python 3.11 and Pillow. The land here is flat steps and ramps. It knows no props, so sight lines are the longest possible.
"""
import heapq, math, pathlib, random, sys, tomllib
from concurrent.futures import ProcessPoolExecutor
from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).parent
CELL = 2.0         # Metres
STEP = 1.3         # A step of land higher than this from one cell to the next is a cliff
RUN = 8.8          # Metres a second of somebody on foot who runs
DRIVE = 17.0       # A Scorcher
WHEELS = 5.0       # Room to each side that a vehicle needs, metres
FOOT = 1.0
WALL = 60.0        # How high rock stands
SCALE = 2          # Pixels for a metre in the picture

MOVES = [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.414), (1, -1, 1.414), (-1, 1, 1.414), (-1, -1, 1.414)]


class Land:
    """The ground as cells: how high, and what is in the way."""

    def __init__(self, key, row):
        self.key, self.row, self.half = key, row, row["half"]
        self.wide, self.deep = (int(2 * h / CELL) for h in self.half)
        self.size = self.wide * self.deep
        self.high = [float(row.get("floor", 0))] * self.size
        self.kind = [""] * self.size   # "", rock, void, broken (closed until somebody breaks it), ore
        for level in row.get("levels", []):
            for cell in self.both(level["at"]):
                self.high[cell] = float(level["high"])
        for name in ("void", "rock"):
            for shape in row.get(name, []):
                for cell in self.both(shape):
                    self.kind[cell] = name
        for island in row.get("islands", []):  # Land inside a void
            for cell in self.both(island["at"]):
                self.kind[cell], self.high[cell] = "", float(island["high"])
        for ramp in row.get("ramps", []):
            self.ramp(ramp)
        for block in row.get("breaks", []):
            for cell in self.both(block["at"]):
                if self.kind[cell] in ("rock", "void"):
                    continue
                self.kind[cell] = block.get("kind", "broken")
        for i in range(self.size):
            x, y = i % self.wide, i // self.wide
            if x in (0, self.wide - 1) or y in (0, self.deep - 1):
                self.kind[i] = "rock"
        self.tunnel = set()
        for way in row.get("tunnels", []):
            for turned in (1, -1):
                points = [self.pixel(turned * x, turned * y) for x, y in way["way"]]
                self.tunnel |= self.drawn(lambda d: d.line(points, fill=1, width=max(1, round(way.get("wide", 5) / CELL))))
        self.doors = {self.cell(s * x, s * y) for way in row.get("tunnels", []) for x, y in (way["way"][0], way["way"][-1]) for s in (1, -1)}

    def pixel(self, x, y):
        return (x + self.half[0]) / CELL - 0.5, (self.half[1] - y) / CELL - 0.5

    def cell(self, x, y):
        a, b = self.pixel(x, y)
        return min(self.deep - 1, max(0, round(b))) * self.wide + min(self.wide - 1, max(0, round(a)))

    def place(self, cell):
        return (cell % self.wide + 0.5) * CELL - self.half[0], self.half[1] - (cell // self.wide + 0.5) * CELL

    def drawn(self, how):
        image = Image.new("L", (self.wide, self.deep))
        how(ImageDraw.Draw(image))
        return {i for i, v in enumerate(image.tobytes()) if v}

    def rough(self, points):
        """Edges as nature leaves them: up to 4 m to each side. The same points always give the same edge."""
        out = []
        for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
            turned = (ax, ay) > (bx, by)
            if turned:
                (ax, ay), (bx, by) = (bx, by), (ax, ay)
            length, dice = math.hypot(bx - ax, by - ay), random.Random(f"{ax} {ay} {bx} {by}")
            parts = max(1, int(length / 14))
            side = [(ax + (bx - ax) * i / parts, ay + (by - ay) * i / parts) for i in range(parts + 1)]
            for i in range(1, parts):
                off = dice.uniform(-4, 4)
                side[i] = side[i][0] - (by - ay) / length * off, side[i][1] + (bx - ax) / length * off
            out += side[:0:-1] if turned else side[:-1]
        return out

    def shape(self, points):
        return self.drawn(lambda d: d.polygon([self.pixel(*p) for p in points], fill=1))

    def both(self, points):
        points = self.rough([tuple(p) for p in points])
        return self.shape(points) | self.shape([(-x, -y) for x, y in points])

    def ramp(self, ramp):
        """From the lower end to the upper end. Its ends take the height of the land there."""
        for turned in (1, -1):
            (ax, ay), (bx, by) = ([turned * v for v in ramp[k]] for k in ("low", "top"))
            length = math.hypot(bx - ax, by - ay)
            ux, uy = (bx - ax) / length, (by - ay) / length
            wide = ramp["wide"] / 2
            low, top = ramp.get("heights") or (self.high[self.cell(ax - ux * 6, ay - uy * 6)], self.high[self.cell(bx + ux * 6, by + uy * 6)])
            corners = [(ax - uy * wide, ay + ux * wide), (ax + uy * wide, ay - ux * wide), (bx + uy * wide, by - ux * wide), (bx - uy * wide, by + ux * wide)]
            cells = self.shape(corners)
            for cell in cells:
                x, y = self.place(cell)
                along = max(0, min(1, ((x - ax) * ux + (y - ay) * uy) / length))
                self.high[cell] = low + (top - low) * along
                self.kind[cell] = ""
            ramp.setdefault("steep", (top - low) / length)

    def next_to(self, cell, opened=False):
        for dx, dy, far in MOVES:
            other = cell + dx + dy * self.wide
            if self.kind[other] and not (opened and self.kind[other] in ("broken", "ore")):
                continue
            if abs(self.high[other] - self.high[cell]) > STEP * far:
                continue
            yield other, far * CELL

    def room(self, opened=False):
        """How far the nearest wall, edge or gap is from each cell."""
        far, queue = [math.inf] * self.size, []
        for cell in range(self.size):
            if self.kind[cell] and not (opened and self.kind[cell] in ("broken", "ore")):
                far[cell] = 0.0
            elif sum(1 for _ in self.next_to(cell, opened)) < 8:
                far[cell] = CELL / 2
            else:
                continue
            queue.append((far[cell], cell))
        heapq.heapify(queue)
        while queue:
            d, cell = heapq.heappop(queue)
            if d > far[cell]:
                continue
            x = cell % self.wide
            for dx, dy, step in MOVES:
                other = cell + dx + dy * self.wide
                if 0 <= other < self.size and 0 <= x + dx < self.wide and d + step * CELL < far[other]:
                    far[other] = d + step * CELL
                    heapq.heappush(queue, (far[other], other))
        return far

    def walks(self, start, room, least, tunnels=False, opened=False):
        """The way from start to each cell for a body that needs `least` metres to each side."""
        begin = self.cell(*start)
        far, back, queue = {begin: 0.0}, {}, [(0.0, begin)]
        doors = {c for c in self.tunnel for door in self.doors if self.near(c, door, 6)} if tunnels else set()
        while queue:
            d, cell = heapq.heappop(queue)
            if d > far[cell]:
                continue
            if cell >= self.size:  # Under the ground nothing is in the way, and one gets in and out only at the ends
                ways = [(cell + dx + dy * self.wide, s * CELL) for dx, dy, s in MOVES if cell - self.size + dx + dy * self.wide in self.tunnel]
                ways += [(cell - self.size, CELL)] if cell - self.size in doors and not self.kind[cell - self.size] else []
            else:
                ways = [(o, s) for o, s in self.next_to(cell, opened) if room[o] >= least]
                ways += [(cell + self.size, CELL)] if cell in doors else []
            for other, step in ways:
                if d + step < far.get(other, math.inf):
                    far[other], back[other] = d + step, cell
                    heapq.heappush(queue, (d + step, other))
        return far, back

    def near(self, a, b, metres):
        (ax, ay), (bx, by) = self.place(a), self.place(b)
        return math.hypot(ax - bx, ay - by) <= metres

    def narrowest(self, start, end, room, opened=False):
        """How wide the narrowest place is, on the way that is widest there."""
        begin, goal = self.cell(*start), self.cell(*end)
        best, back, queue = {begin: room[begin]}, {}, [(-room[begin], begin)]
        while queue:
            d, cell = heapq.heappop(queue)
            if cell == goal:
                way = [cell]
                while way[-1] in back:
                    way.append(back[way[-1]])
                return 2 * -d, self.place(min(way, key=lambda c: room[c]))
            for other, _ in self.next_to(cell, opened):
                wide = min(-d, room[other])
                if wide > best.get(other, -1):
                    best[other], back[other] = wide, cell
                    heapq.heappush(queue, (-wide, other))
        return 0.0, start

    def lanes(self, room, reached):
        """The ways across the line in the middle between both homes, each with its width."""
        hx, hy = self.row["claims"][0]["at"]
        length = math.hypot(hx, hy)
        ux, uy = -hy / length, hx / length
        out, begun = [], None
        reach = math.hypot(*self.half)
        for i in range(int(-reach / CELL) - 2, int(reach / CELL) + 3):
            x, y = ux * i * CELL, uy * i * CELL
            inside = abs(x) < self.half[0] and abs(y) < self.half[1]
            free = inside and self.cell(x, y) in reached
            if free and begun is None:
                begun = i
            if not free and begun is not None:
                if (i - begun) * CELL >= 6:
                    out.append(round((i - begun) * CELL))
                begun = None
        return out

    def seen(self, cells, count=5000):
        """How far one can see from an eye at 1.7 m, looking level, on open land without props."""
        dice, out = random.Random(1), []
        for _ in range(count):
            cell, turn = dice.choice(cells), dice.random() * math.tau
            x, y = self.place(cell)
            eye, far = self.high[cell] + 1.7, 0.0
            while far < 400:
                far += 2 * CELL
                a, b = x + math.cos(turn) * far, y + math.sin(turn) * far
                if abs(a) >= self.half[0] or abs(b) >= self.half[1]:
                    break
                there = self.cell(a, b)
                if self.kind[there] in ("rock", "broken", "ore") or self.high[there] > eye:
                    break
            out.append(far)
        out.sort()
        return out[count // 2], out[count * 95 // 100]


def path(back, cell):
    way = [cell]
    while way[-1] in back:
        way.append(back[way[-1]])
    return way


def check(key, row):
    land = Land(key, row)
    claims = row["claims"]
    home, natural = claims[0]["at"], claims[1]["at"]
    enemy = [-home[0], -home[1]]
    room, room_open = land.room(), land.room(True)
    foot, foot_back = land.walks(home, room, FOOT)
    wheels, wheels_back = land.walks(home, room, WHEELS)
    secret, secret_back = land.walks(home, room, FOOT, tunnels=True)
    broken, broken_back = land.walks(home, room_open, WHEELS, opened=True)
    from_natural, _ = land.walks(natural, room, FOOT)
    goal = land.cell(*enemy)
    wrong, facts = [], {}

    def way(field, name):
        if goal not in field:
            wrong.append(f"no way from home to home {name}")
            return None
        return round(field[goal])

    facts["foot"], facts["wheels"] = way(foot, "on foot"), way(wheels, "on wheels")
    facts["tunnels"], facts["broken"] = way(secret, "through tunnels"), way(broken, "when all is broken")
    facts["air"] = round(2 * math.hypot(*home))
    facts["ramp"] = round(land.narrowest(home, natural, room)[0])
    facts["door"] = round(land.narrowest(natural, row["front"], room)[0])
    facts["middle"], facts["middle_at"] = land.narrowest(row["front"], [-v for v in row["front"]], room)
    facts["middle"] = round(facts["middle"])
    facts["lanes"] = land.lanes(room, foot)
    plateau = [c for c in foot if abs(land.high[c] - land.high[land.cell(*home)]) < 0.1 and room[c] >= 10 and foot[c] < 260]
    facts["build"] = round(len(plateau) * CELL * CELL)
    facts["sight"] = land.seen([c for c in foot])
    rows = []
    for claim in claims:
        at = land.cell(*claim["at"])
        other = land.cell(-claim["at"][0], -claim["at"][1])
        if claim.get("closed"):
            if at in foot:
                wrong.append(f"{claim['name']} says closed = true, but one can walk there before anything is broken")
            mine, theirs = broken.get(at), broken.get(other)
        else:
            mine, theirs = foot.get(at), foot.get(other)
        rows.append((claim["name"] + (" (rich)" if claim.get("rich") else "") + (", closed at first" if claim.get("closed") else ""), at in from_natural, mine and round(mine), theirs and round(theirs), from_natural.get(at) and round(from_natural[at])))
        if mine is None and not claim.get("island"):
            wrong.append(f"nobody can walk to {claim['name']}. Give it a ramp, or say island = true")
        if mine is not None and claim.get("island"):
            wrong.append(f"{claim['name']} says island = true, but one can walk there")
        if room[at] < 18:
            wrong.append(f"{claim['name']} has {room[at]:.0f} m of room around its hall, and needs 18")
        if mine and theirs and mine >= theirs:
            wrong.append(f"{claim['name']} is nearer to the enemy: {mine:.0f} m against {theirs:.0f}")
    for a in range(len(claims)):
        for b, sign in [(b, s) for b in range(len(claims)) for s in (1, -1)]:
            if (a, 1) < (b, sign) or sign == -1:
                (ax, ay), (bx, by) = claims[a]["at"], claims[b]["at"]
                gap = math.hypot(ax - sign * bx, ay - sign * by)
                if (a != b or sign == -1) and gap < 100:
                    wrong.append(f"{claims[a]['name']} and {claims[b]['name']}{' of the enemy' if sign == -1 else ''} are only {gap:.0f} m apart. 100 is the least")
    for ramp in row.get("ramps", []):
        if abs(ramp["steep"]) > 0.45:
            wrong.append(f"the ramp at {ramp['low']} is too steep: {ramp['steep']:.2f}, and 0.45 is the most")
        if abs(ramp["steep"]) < 0.02:
            wrong.append(f"the ramp at {ramp['low']} goes nowhere: both of its ends are at the same height")
    for name, (least, most) in row["wants"].items():
        got = len(facts["lanes"]) if name == "lanes" else facts[name]
        if got is not None and not least <= got <= most:
            wrong.append(f"{name} is {got}, and should be from {least} to {most}")
    draw(land, [path(foot_back, goal) if goal in foot else [], path(wheels_back, goal) if goal in wheels else []])
    return key, row, facts, rows, wrong


COLOURS = [(0, (118, 92, 70)), (8, (156, 126, 94)), (16, (192, 164, 124)), (24, (222, 200, 162))]


def draw(land, ways):
    row, k = land.row, SCALE
    small = Image.new("RGB", (land.wide, land.deep))
    dots = []
    for cell in range(land.size):
        kind, high = land.kind[cell], land.high[cell]
        if kind == "void":
            dots.append((24, 32, 48))
        elif kind == "rock":
            dots.append((52, 44, 42))
        else:
            lower = max((c for c in COLOURS if c[0] <= high + 1e-6), key=lambda c: c[0], default=COLOURS[0])
            upper = min((c for c in COLOURS if c[0] >= high - 1e-6), key=lambda c: c[0], default=COLOURS[-1])
            part = 0 if upper[0] == lower[0] else (high - lower[0]) / (upper[0] - lower[0])
            colour = [round(a + (b - a) * part) for a, b in zip(lower[1], upper[1])]
            x, y = cell % land.wide, cell // land.wide
            if 0 < x < land.wide - 1 and 0 < y < land.deep - 1:
                if any(abs(land.high[cell + dx + dy * land.wide] - high) > STEP * f for dx, dy, f in MOVES):
                    colour = [int(c * 0.45) for c in colour]
            if kind == "broken":
                colour = [214, 120, 40] if (x + y) % 6 < 3 else [150, 78, 30]
            if kind == "ore":
                colour = [70, 170, 200] if (x + y) % 6 < 3 else [40, 110, 150]
            dots.append(tuple(colour))
    small.putdata(dots)
    image = small.resize((round(land.half[0] * 2 * k), round(land.half[1] * 2 * k)), Image.NEAREST)
    d = ImageDraw.Draw(image, "RGBA")
    at = lambda x, y: ((x + land.half[0]) * k, (land.half[1] - y) * k)
    font = lambda size: ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", size)

    def ring(x, y, r, **how):
        px, py = at(x, y)
        d.ellipse([px - r * k, py - r * k, px + r * k, py + r * k], **how)

    for s in (1, -1):
        for shape in row.get("grass", []):
            d.polygon([at(s * x, s * y) for x, y in shape], fill=(70, 140, 60, 110))
        for way in row.get("tunnels", []):
            points = [at(s * x, s * y) for x, y in way["way"]]
            d.line(points, fill=(80, 220, 230, 230), width=3 * k)
            for x, y in (way["way"][0], way["way"][-1]):
                ring(s * x, s * y, 5, fill=(80, 220, 230, 255), outline=(0, 0, 0, 255))
    for way, colour in zip(ways, ((240, 60, 50, 230), (60, 110, 250, 230))):
        if way:
            d.line([at(*land.place(c)) for c in way[::4]], fill=colour, width=2 * k)
    for s, colour in ((1, (250, 200, 40)), (-1, (210, 90, 170))):
        for i, claim in enumerate(row["claims"]):
            x, y = s * claim["at"][0], s * claim["at"][1]
            ring(x, y, 15, fill=colour + (235,), outline=(0, 0, 0, 255), width=3)
            mines = claim.get("ore")
            if mines:
                turn = math.atan2(s * mines[1], s * mines[0])
                for n in range(5):  # Four veins, and the vent at one end
                    a = turn + (n - 2) * 0.36
                    ring(x + math.cos(a) * 30, y + math.sin(a) * 30, 3.4 if not claim.get("rich") else 4.6, fill=(120, 230, 120, 255) if n == 4 else (240, 220, 60, 255) if claim.get("rich") else (90, 190, 230, 255), outline=(0, 0, 0, 255))
            d.text(at(x, y), str(i + 1), font=font(15 * k), fill=(0, 0, 0, 255), anchor="mm")
        for x, y in row.get("posts", []):
            ring(s * x, s * y, 9, outline=(255, 255, 255, 255), width=4)
            d.text(at(s * x, s * y), "W", font=font(9 * k), fill=(255, 255, 255, 255), anchor="mm")
    d.line([at(-land.half[0] + 14, -land.half[1] + 14), at(-land.half[0] + 114, -land.half[1] + 14)], fill=(255, 255, 255, 255), width=6)
    d.text(at(-land.half[0] + 120, -land.half[1] + 14), "100 m", font=font(9 * k), fill=(255, 255, 255, 255), anchor="lm")
    image.resize((image.width // 2 * 3 // 2, image.height // 2 * 3 // 2), Image.LANCZOS).quantize(96).save(HERE / f"map-{land.key.replace('_', '-')}.png", optimize=True)


def table(results):
    clock = lambda metres, pace: "-" if metres is None else f"{metres} m, {metres / pace:.0f} s"
    out = ["# The maps, measured", "", "Written by `python3 -I games/claimfall/maps.py` from `maps.toml`. Do not edit. What each map is for is in [MAPS](MAPS.md).", ""]
    out += ["- On foot means a run of 8.8 m a second, on wheels a Scorcher at 17.", "- Sight is how far an eye at 1.7 m can look on bare land, before any prop stands on it.", ""]
    out += ["| | " + " | ".join(row["name"] for _, row, *_ in results) + " |", "|---|" + "---|" * len(results)]
    lines = {
        "Size, metres": lambda r, f: f"{2 * r['half'][0]} x {2 * r['half'][1]}",
        "Home to home on foot": lambda r, f: clock(f["foot"], RUN),
        "Through tunnels": lambda r, f: clock(f["tunnels"], RUN) if f["tunnels"] != f["foot"] else "The same",
        "On wheels": lambda r, f: clock(f["wheels"], DRIVE),
        "On wheels, all rocks broken": lambda r, f: clock(f["broken"], DRIVE),
        "Through the air": lambda r, f: f"{f['air']} m",
        "Narrowest place from home to the second claim": lambda r, f: f"{f['ramp']} m",
        "Narrowest place from the second claim outwards": lambda r, f: f"{f['door']} m",
        "Narrowest place on the widest way across": lambda r, f: f"{f['middle']} m",
        "Lanes across the middle, width": lambda r, f: ", ".join(map(str, f["lanes"])) + " m",
        "Room to build at home": lambda r, f: f"{f['build']:,} m²",
        "Sight: half of all looks, and 1 in 20": lambda r, f: f"{f['sight'][0]:.0f} m, {f['sight'][1]:.0f} m",
    }
    for name, how in lines.items():
        out.append(f"| {name} | " + " | ".join(how(row, facts) for _, row, facts, *_ in results) + " |")
    for key, row, facts, rows, wrong in results:
        out += ["", f"## {row['name']}", "", "| # | Claim | From home | From the second claim | From the enemy's home |", "|---|---|---|---|---|"]
        for i, (name, _, mine, theirs, near) in enumerate(rows):
            walk = lambda v: "-" if v is None else f"{v} m"
            out.append(f"| {i + 1} | {name} | {'-' if i == 0 else walk(mine)} | {'-' if i == 1 else walk(near)} | {walk(theirs)} |")
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    maps = tomllib.loads((HERE / "maps.toml").read_text())
    only = sys.argv[1:]
    todo = {k: v for k, v in maps.items() if not only or k in only}
    if not todo:
        sys.exit(f"There is no map {only[0]}. There are: {', '.join(maps)}")
    with ProcessPoolExecutor(4) as pool:
        results = list(pool.map(check, todo, todo.values()))
    for key, row, facts, rows, wrong in results:
        print(f"{row['name']}: {facts}")
        for r in rows:
            print("  ", r)
        for w in wrong:
            print("   WRONG:", w)
    if not only:
        (HERE / "MAPS-CHECKED.md").write_text(table(results))
    sys.exit(any(wrong for *_, wrong in results))
