"""Checks numbers.toml, fights every kind against every other at the same price, and writes NUMBERS.md and ABILITIES.md.

    python3 -I games/claimfall/numbers.py          check, and write NUMBERS.md and ABILITIES.md
    python3 -I games/claimfall/numbers.py openings  each opening of the AI against the clock
    python3 -I games/claimfall/numbers.py duel anvil_planted roughneck     one pair, told step by step

A fight here is a line, not a land: two groups walk at each other and shoot. It knows reach, speed, armour, shields, splash and
who can hit whom. It does not know cover, skill, abilities or height. So it finds numbers that cannot be right. It does not prove
that a game is fair.
"""
import math, pathlib, re, sys, tomllib
from concurrent.futures import ProcessPoolExecutor

HERE = pathlib.Path(__file__).parent
CLASSES = ("light", "armoured", "hull", "huge", "building")
RULES = tomllib.loads((HERE / "rules.toml").read_text())
HARM, POINT, MONEY = RULES["harm"], RULES["harm"]["armour_point_percent"] / 100, RULES["economy"]
SPENT = 1500       # What each side of a fight may cost
STEP = 0.25        # Seconds
LONGEST = 240      # Seconds until a fight counts as undecided
CROWD = {"light": 1.0, "armoured": 0.8, "hull": 0.35, "huge": 0.2}  # How densely they stand, for what hits several
AROUND = {"light": 4, "armoured": 6, "hull": 12, "huge": 16}  # How many can bite one at the same time


def load():
    file = tomllib.loads((HERE / "numbers.toml").read_text())
    return {key: dict(row, key=key, side=side) for side, rows in file.items() for key, row in rows.items()}


def value(unit):
    return unit["price"][0] + 1.5 * unit["price"][1]


def harm(weapon, unit):
    return weapon[2] * HARM[weapon[1]][CLASSES.index(unit["class"])] / 100 * (1 - POINT * unit["armour"])


def pace(unit, weapon):
    """Seconds from shot to shot, with loading spread over them."""
    return weapon[3] + (unit["load"][1] / unit["load"][0] if unit.get("load") else 0)


def weapon_for(unit, foe):
    fit = [w for w in unit["weapons"] if w[0] == "both" or foe["moves"] in ("tall", w[0])]
    return max(fit, key=lambda w: harm(w, foe) / w[3]) if fit else None


def hits(weapon, foe):
    """The part of its shots that a bot of the level Foreman lands. Small and fast ones are harder to hit."""
    if weapon[4] <= 5:
        return 0.85
    if weapon[5] > 1 or weapon[1] in ("beams", "siege"):
        return 0.6
    small = foe["class"] in ("light", "armoured") and foe["moves"] == "ground"
    return 0.34 * (min(1.0, 7 / max(foe["speed"], 1)) if small else 1.0)


def fight(a, b, tell=None, begins=None):
    """What is left of each side, as a part of what it cost."""
    kinds, arms = (a, b), (weapon_for(a, b), weapon_for(b, a))
    if not arms[0] and not arms[1]:
        return 1.0, 1.0
    count = [max(1, round(SPENT / value(k))) for k in kinds]
    full = [k["health"] + k["shield"] for k in kinds]
    # Both cost the same exactly, although nobody buys half a ship.
    share = [SPENT / (n * value(k)) for n, k in zip(count, kinds)]
    life = [[full[i] * share[i]] * count[i] for i in (0, 1)]
    wait = [[0.0] * count[i] for i in (0, 1)]
    # Land hides people. Whoever reaches far seldom sees that far.
    furthest = max([w[4] for w in arms if w] + [30])
    apart = 10 + min(furthest, 45 + (furthest - 45) / 2)
    apart = begins or apart
    near = [0.0, 0.0]
    once = [bool(w) and w[3] >= 90 for w in arms]
    for step in range(int(LONGEST / STEP)):
        gap = apart - near[0] - near[1]
        for i in (0, 1):
            mine, theirs = arms[i], arms[1 - i]
            wants = mine[4] * 0.95 if mine else 1e9
            if mine and gap > wants:
                near[i] += min(kinds[i]["speed"] * STEP, gap - wants)
            elif mine and theirs and mine[4] > theirs[4] * 1.3 and gap < theirs[4] * 1.4 and kinds[i]["speed"] > kinds[1 - i]["speed"] * 1.1:
                near[i] -= kinds[i]["speed"] * STEP * 0.6  # Steps back while it reloads
        gap = max(0.0, apart - near[0] - near[1])
        done = [[0.0] * len(life[0]), [0.0] * len(life[1])]
        for i in (0, 1):
            arm, foes = arms[i], life[1 - i]
            if not arm or gap > arm[4] or not foes:
                continue
            every = pace(kinds[i], arm)
            one = harm(arm, kinds[1 - i]) * hits(arm, kinds[1 - i]) * share[i]
            many = max(1, round(1 + (arm[5] - 1) * CROWD[kinds[1 - i]["class"]]))
            at, on = 0, 0
            most = AROUND[kinds[1 - i]["class"]] if arm[4] <= 5 else 10**6
            busy = most * len(foes)
            for n in range(len(life[i])):
                wait[i][n] -= STEP
                if wait[i][n] > 0 or life[i][n] <= 0:
                    continue
                if busy <= 0 or done[1 - i][-1] >= foes[-1] and at == len(foes) - 1:
                    break  # Nobody is left for this one, so it keeps its shot, and a popper its life
                shots = 0
                while wait[i][n] <= 0:
                    wait[i][n] += every
                    shots += 1
                busy -= 1
                while at < len(foes) - 1 and (done[1 - i][at] >= foes[at] or on >= most):
                    at, on = at + 1, 0
                for other in range(at, min(at + many, len(foes))):
                    done[1 - i][other] += one * shots
                on += 1
                if once[i]:
                    done[i][n] = 1e9
        for i in (0, 1):
            left = [(l - d, w) for l, d, w in zip(life[i], done[i], wait[i]) if l - d > 0]
            life[i], wait[i] = [l for l, _ in left], [w for _, w in left]
        if tell and step % 8 == 0:
            tell(f"{step * STEP:5.1f} s  {gap:5.0f} m  {len(life[0]):3} {a['name']}, {len(life[1]):3} {b['name']}")
        if not life[0] or not life[1]:
            break
    return tuple(sum(life[i]) / (full[i] * share[i] * count[i]) for i in (0, 1))


def _row(pair):
    return pair, fight(*(ALL[k] for k in pair))


ALL = load()
BUILT = {k: dict(r, key=k, side=s) for s, rows in tomllib.loads((HERE / "buildings.toml").read_text()).items() for k, r in rows.items()}
OPENINGS = tomllib.loads((HERE / "openings.toml").read_text())
ORE, VAPOUR = MONEY["ore_a_worker_minute"], MONEY["vapour_a_worker_minute"]
ON_ORE, ON_VAPOUR = MONEY["ore_workers_a_claim"], MONEY["vapour_workers_a_claim"]
PLAN = 0.6        # The part of the income that the plan gets, as long as it has steps. The rest is for bodies
LOST = 0.07       # The part of the army that dies in each minute from the fifth on, as a guess
LEARNS = 0.25     # The part of the income that goes to studies and mending from minute 6 on
WORKERS, SUPPLY, ARMY = MONEY["most_workers"], MONEY["most_supply"], MONEY["most_army_bodies"]
FIRST = {"outfit": ("site_office", "rigger", "bunkhouse"), "glut": ("nest", "nibbler", "drifter"), "halcyon": ("sanctum", "votive", "spindle")}
RIGS = {"gas_rig", "siphon", "still"}
MAKES = {"outfit": ("muster_hall", "motor_works", "lift_pad"), "glut": ("nest", "deep_nest", "great_nest"), "halcyon": ("threshold", "foundry", "sky_arch")}


def opening(side, plan, minutes=25):
    """Plays the money and the time of one opening, second by second. Nobody attacks. Gives when each thing stood, and the army."""
    hall, worker, room = FIRST[side]
    stands, begun, army = {hall: 1}, [], []
    ore, vapour, workers = MONEY["start_ore"], MONEY["start_vapour"], MONEY["start_workers"]  # The purse of the plan
    army_ore, army_vapour = 0.0, 0.0
    supply = BUILT[hall]["gives"] + (8 if side == "glut" else 0)
    when, spent, steps, claims, rigs = {}, 0.0, list(plan["steps"]), 1, 0
    making, curve, fallen = [], {}, 0.0
    likes = plan["likes"]

    def used():
        return workers + sum(ALL[k]["supply"] for k in army) + sum(ALL[k]["supply"] for _, k in making)

    def price(name):
        row = BUILT.get(hall if name == "claim" else name) or ALL[name]
        return row["price"], row["seconds"]

    for second in range(minutes * 60):
        on_vapour = min(rigs, claims) * ON_VAPOUR
        on_vapour = min(on_vapour, max(0, workers - 3))
        on_ore = min(workers - on_vapour, claims * ON_ORE)
        part = 1 - LEARNS if second > 360 else 1
        share = PLAN if steps else 0.15
        came = on_ore * ORE / 60 * part, on_vapour * VAPOUR / 60 * part
        ore, vapour = ore + came[0] * share, vapour + came[1] * share
        army_ore, army_vapour = army_ore + came[0] * (1 - share), army_vapour + came[1] * (1 - share)
        # What the plan does not need for its next step goes to bodies, and before the first hall for bodies all goes to the plan
        makers = sum(stands.get(h, 0) for h in MAKES[side])
        if not any(possible(k, stands) for k in likes):
            ore, army_ore = ore + army_ore, 0.0
        elif steps:
            need = price(steps[0])[0]
            over = max(0, ore - need[0] - 100), max(0, vapour - need[1])
            ore, army_ore = ore - over[0], army_ore + over[0]
            vapour, army_vapour = vapour - over[1], army_vapour + over[1]
        else:
            over = max(0, ore - 200), vapour
            ore, army_ore = ore - over[0], army_ore + over[0]
            vapour, army_vapour = 0.0, army_vapour + over[1]
        if second > 300 and second % 60 == 0:
            fallen += len(army) * LOST
            while fallen >= 1 and army:
                fallen -= 1
                army.pop(0)
        for done, name in [b for b in begun if b[0] <= second]:
            begun.remove((done, name))
            when.setdefault(name if name != "claim" else f"claim {claims + 1}", done)
            if name == "claim":
                claims, name = claims + 1, hall
            if name in RIGS:
                rigs += 1
            stands[name] = stands.get(name, 0) + 1
            supply += BUILT[name]["gives"] if name in BUILT else 8 if name == "drifter" else 0
            if name in BUILT and BUILT[name]["grows_from"]:
                stands[BUILT[name]["grows_from"]] -= 1
                supply -= BUILT[BUILT[name]["grows_from"]]["gives"]
        for done, name in [m for m in making if m[0] <= second]:
            making.remove((done, name))
            workers, army = (workers + 1, army) if name == worker else (workers, army + [name])
            when.setdefault(name, done)
        # Workers first, one at a time at each hall
        wanted = min(WORKERS, claims * (ON_ORE + ON_VAPOUR))
        coming = sum(name == worker for _, name in making)
        if workers + coming < wanted and coming < claims and ore >= 50 and used() < supply:
            ore -= 50
            making.append((second + ALL[worker]["seconds"], worker))
        # Room before it is needed
        building = sum(name == room for _, name in begun)
        if used() + 6 > supply and not building and second > 45 and supply < SUPPLY and room not in steps[:1]:
            cost, seconds = price(room)
            if ore >= cost[0]:
                ore -= cost[0]
                begun.append((second + seconds, room))
        if steps:
            name = steps[0]
            cost, seconds = price(name)
            row = BUILT.get(hall if name == "claim" else name, {"needs": [], "grows_from": ""})
            grown = lambda need: stands.get(need, 0) > 0 or any(b["grows_from"] == need and grown(k) for k, b in BUILT.items())
            old = row["grows_from"]
            if name == "workshop" or name == "double_shift":
                old = ""
            ready = all(grown(n) for n in row["needs"]) and (not old or stands.get(old, 0) > 0)
            if name == "paragon":
                ready = stands.get("high_observatory", 0) > 0
            if ready and ore >= cost[0] and vapour >= cost[1]:
                ore, vapour = ore - cost[0], vapour - cost[1]
                steps.pop(0)
                if side == "glut" and (name == "claim" or name in BUILT and not row["grows_from"]):
                    workers -= 1  # The nibbler becomes it
                begun.append((second + seconds, name))
        if not steps and claims < 4 and claims + sum(n == "claim" for _, n in begun) < 1 + second // 420 and claims < 3:
            steps.append("claim")
        # More rigs as claims come, without asking
        rig = next(r for r in RIGS if BUILT[r]["side"] == side)
        coming = sum(name == rig for _, name in begun)
        if rig not in steps and rigs + coming < claims and ore >= 75 and workers > 3:
            ore -= 75
            workers -= side == "glut"
            begun.append((second + 30, rig))
        # What is left goes to the army, two in each hall that makes bodies
        places = makers * (4 if side == "glut" else 2) - sum(n != worker for _, n in making)
        best = sorted((k for k in likes if possible(k, stands)), key=lambda k: (army + [n for _, n in making]).count(k) / likes[k])
        for k in best:
            cost = ALL[k]["price"]
            if k != best[0] and army_ore < 1.5 * ALL[best[0]]["price"][0]:
                break  # Saves for what it wants, and takes something else only when ore piles up
            if places > 0 and army_ore >= cost[0] and army_vapour >= cost[1] and used() + ALL[k]["supply"] <= min(supply, SUPPLY - 60) and len(army) + len(making) < ARMY:
                army_ore, army_vapour = army_ore - cost[0], army_vapour - cost[1]
                making.append((second + price(k)[1], k))
                break
        if second % 300 == 0 and second:
            curve[second // 60] = sum(ALL[k]["supply"] for k in army)
    return when, curve, steps, (round(ore + army_ore), round(vapour + army_vapour)), claims


def possible(unit, stands):
    row = ALL[unit]
    grown = lambda need: stands.get(need, 0) > 0 or any(b["grows_from"] == need and grown(k) for k, b in BUILT.items())
    return all(grown(n) for n in row["needs"]) and (not row["from"] or any(grown(n) for n in row["from"]))


def openings():
    clock = lambda s: f"{s // 60}:{s % 60:02}"
    rows = []
    for side, plans in OPENINGS.items():
        for plan in plans.values():
            when, curve, left, purse, claims = opening(side, plan)
            rows.append((side, plan["name"], {k: clock(v) for k, v in sorted(when.items(), key=lambda x: x[1])}, curve, left, purse))
    return rows


def matrix():
    keys = [k for k, u in ALL.items() if u["weapons"]]
    pairs = [(a, b) for i, a in enumerate(keys) for b in keys[i + 1:]]
    with ProcessPoolExecutor(4) as pool:
        out = {}
        for (a, b), (left, right) in pool.map(_row, pairs, chunksize=20):
            out[a, b], out[b, a] = left - right, right - left
    return keys, out


def faults():
    """What the files say about each other and cannot be true."""
    wrong = []
    skills = {k: dict(a, side=s) for s, rows in tomllib.loads((HERE / "abilities.toml").read_text()).items() for k, a in rows.items()}
    studies = {k: dict(a, side=s) for s, rows in tomllib.loads((HERE / "studies.toml").read_text()).items() for k, a in rows.items()}
    things = set(ALL) | set(BUILT)
    for k, a in skills.items():
        wrong += [f"abilities.toml: {k} belongs to {w}, which does not exist" for w in a["who"] if w not in things]
        if a["needs"] and a["needs"] not in studies and not a["needs"].startswith("a "):
            wrong.append(f"abilities.toml: {k} needs the study {a['needs']}, which does not exist")
        if not a["answer"]:
            wrong.append(f"abilities.toml: {k} has no answer. Everything needs one")
    asked = {a["needs"] for a in skills.values()}
    keys = {"self", "leader", "left", "hold left", "hold right", "Q", "E", "V", "F", "X", "hold F", "hold X"}
    for k, a in skills.items():
        for one in re.split(r", | \(", a["key"].replace(")", "")):
            if one not in keys and not re.match(r"space|a dead player|a player who buys|or |captain|guns|helm|swifts", one):
                wrong.append(f"abilities.toml: {k} lies on the key {one}, which SCREENS.md does not give to abilities")
    taken = {}
    for k, a in skills.items():
        for w in a["who"]:
            if a["key"] not in ("self", "leader"):
                wrong += [f"abilities.toml: {k} and {taken[w, a['key']]} lie on the same key of {w}"] if (w, a["key"]) in taken else []
                taken[w, a["key"]] = k
    grows = {u["grows_from"] for u in ALL.values() if u.get("grows_from")}
    if grows != set(skills["grow"]["who"]):
        wrong.append(f"abilities.toml: grow is for {sorted(skills['grow']['who'])}, and numbers.toml says {sorted(grows)}")
    for k, u in ALL.items():
        if not u.get("form_of"):
            wrong += [f"numbers.toml: {k} comes from or needs {n}, which does not exist" for n in u["from"] + u["needs"] if n not in BUILT]
    # Nobody who cost pay dies from one hit that he was not warned of
    # The Unseen is the one exception. The others are heard or seen for more than a second before it lands
    back = RULES["harm"]["back_of_a_hull_percent"] / 100
    warned = {"unseen", "bellringer", "clause", "popper", "anvil_planted", "picket_planted", "downpour", "longbow"}
    for a in ALL.values():
        for w in a["weapons"]:
            for b in ALL.values():
                cheap = value(b) <= 75 or b["key"] in ("confluence", "popper", "clause")  # Made to die, or already dying
                if a["key"] not in warned and not cheap and (w[0] == "both" or b["moves"] in ("tall", w[0])) and harm(w, b) * (back if b["class"] == "hull" and w[1] in ("shells", "beams", "rounds") else 1) >= b["health"] + b["shield"]:
                    wrong.append(f"{a['key']} kills {b['key']} with one hit" + (", in the back" if b["class"] == "hull" else ""))
    wrong += [f"studies.toml: {k} opens an ability, and none in abilities.toml needs it" for k, s in studies.items() if s["effect"].startswith("Opens the") and k not in asked]
    for k, b in BUILT.items():
        wrong += [f"buildings.toml: {k} needs {n}, which does not exist" for n in b["needs"] if n not in BUILT and n not in studies]
    for side, plans in OPENINGS.items():
        for plan in plans.values():
            wrong += [f"openings.toml: {plan['name']} builds {n}, which does not exist" for n in plan["steps"] if n != "claim" and n not in things]
            wrong += [f"openings.toml: {plan['name']} likes {n}, which does not exist" for n in plan["likes"] if n not in ALL]
    # The tables of TREE.md
    tree = (HERE / "TREE.md").read_text()
    names = {u["name"]: u for u in ALL.values() if not u.get("form_of")}
    for name, price, supply, seconds in re.findall(r"^\| \*\*([^*]+)\*\* \| (\d+, \d+) \| ([\d.]+) \| (\d+|-) \|", tree, re.M):
        if name in {b["name"] for b in BUILT.values()}:
            continue
        u = names.pop(name, None)
        if not u:
            wrong.append(f"TREE.md has the unit {name}, and numbers.toml does not")
        elif [int(v) for v in price.split(", ")] != u["price"] or float(supply) != u["supply"] or (seconds != "-" and int(seconds) != u["seconds"]):
            wrong.append(f"TREE.md and numbers.toml differ about {name}")
    wrong += [f"TREE.md has no unit {n}" for n in names]
    whole = lambda b, i: b["price"][i] + (whole(BUILT[b["grows_from"]], i) if b["grows_from"] else 0)
    built = {b["name"]: b for b in BUILT.values()}
    hatched = lambda b: b["side"] == "glut" and b["key"] not in ("mouth", "mulch_bulb")  # The nibbler that becomes it
    for name, price, seconds in re.findall(r"^\| \*\*([^*]+)\*\* \| (\d+, \d+) \| (\d+) \| [^|]*[A-Za-z-][^|]* \|", tree, re.M):
        b = built.pop(name, None)
        if b and ([int(v) for v in price.split(", ")] != [whole(b, 0) + 50 * hatched(b), whole(b, 1)] or int(seconds) != b["seconds"]):
            wrong.append(f"TREE.md and buildings.toml differ about {name}: {price} against {whole(b, 0) + 50 * hatched(b)}, {whole(b, 1)}")
    wrong += [f"TREE.md has no building {n}" for n in built]
    return wrong, skills, studies


def kills(a, b):
    """Seconds until one a has killed one b, if every shot hits."""
    arm = weapon_for(a, b)
    if not arm:
        return None
    shots = math.ceil((b["health"] + b["shield"]) / harm(arm, b))
    return (shots - 1) * arm[3] + (a["load"][1] * ((shots - 1) // a["load"][0]) if a.get("load") else 0)


def falls(a, hall, inside, many=8):
    """Seconds in which so many of one kind bring down a hall, if nobody stops them. No hall falls faster than the rules allow."""
    arms = [w for w in a["weapons"] if w[0] in ("ground", "both") and w[3] < 90]
    if not arms:
        return None
    rows, life = RULES["buildings"], hall["health"] + hall["shield"]
    second = max(w[2] * HARM[w[1]][4] / 100 * (1 - POINT * hall["armour"]) / pace(a, w) for w in arms) * many
    if inside:
        second *= rows["works_harm_percent"] / 100
    return life / min(second, life * rows["works_most_percent_a_second" if inside else "hall_most_percent_a_second"] / 100)


def book(keys, won, plans, skills, studies):
    """NUMBERS.md and ABILITIES.md, for people. Nobody edits them."""
    side_name = {"outfit": "The Outfit", "glut": "The Glut", "halcyon": "The Halcyon", "calls": "Calls of the leader"}
    head = lambda *names: ["| " + " | ".join(names) + " |", "|" + "---|" * len(names)]
    out = ["# The numbers", "", "Written by `python3 -I games/claimfall/numbers.py` from the `.toml` files next to it. Do not edit. What they mean is in [RULES](RULES.md), and how we change them in [BALANCE](BALANCE.md).", ""]
    out += ["## Units", "", "Health and damage as in the game. A second line is the other form. *Loses to* is a promise: the script lets them fight at the same price, without skill, cover or abilities, and fails if it is not so. *Close by* means from 12 metres.", ""]
    for side in ("outfit", "glut", "halcyon"):
        out += [f"### {side_name[side]}", ""] + head("Unit", "Class", "Health", "Armour", "Speed", "Sight", "Weapon: harm, damage, every, reach", "Loses to")
        for k, u in ALL.items():
            if u["side"] != side:
                continue
            arms = "<br>".join(f"{ {'ground': 'Ground', 'air': 'Air', 'both': 'Both'}[w[0]]}: {w[1]}, {w[2]:g}, " + ("once" if w[3] >= 90 else f"{w[3]:g} s") + f", {w[4]:g} m" + (f", up to {w[5]}" if w[5] > 1 else "") for w in u["weapons"]) or "-"
            best = ", ".join([ALL[o]["name"] for o in u["loses_to"]] + [ALL[o]["name"] + " (close by)" for o in u["loses_close_to"]]) or "-"
            health = f"{u['health']}" + (f" + {u['shield']}" if u["shield"] else "")
            loads = f"<br>Loads after {u['load'][0]} shots, {u['load'][1]:g} s" if u.get("load") else ""
            out.append(f"| **{u['name']}** | {u['class'].capitalize()} | {health} | {u['armour']} | {u['speed']:g} | {u['sight']} | {arms}{loads} | {best} |")
        out.append("")
    out += ["## Seconds until it is dead", "", "One against one, each shot hits, no armour studies. The row shoots.", ""]
    show = ["roughneck", "breaker", "scorcher", "anvil", "overtime", "nipper", "gritback", "needler", "old_hunger", "duelist", "strider", "bulwark", "pilgrim"]
    out += head("", *(ALL[k]["name"] for k in show))
    for a in show:
        cells = [kills(ALL[a], ALL[b]) for b in show]
        out.append(f"| **{ALL[a]['name']}** | " + " | ".join("-" if c is None else f"{c:.1f}" if c < 10 else f"{c:.0f}" for c in cells) + " |")
    out += ["", "## Seconds until a hall falls", "", "Eight of one kind, each shot hits, nobody mends. A charge does 2,800 on top.", ""]
    halls = ["muster_hall", "site_office", "nest", "sanctum"]
    out += head("", *(f"{BUILT[h]['name']}, {where}" for h in halls for where in ("from outside", "at the works")))
    for a in ("roughneck", "breaker", "anvil", "anvil_planted", "nipper", "gritback", "needler", "old_hunger", "duelist", "strider", "bulwark", "pilgrim"):
        far = a in ("anvil", "anvil_planted", "old_hunger", "bulwark", "pilgrim")
        cells = ["-" if inside and far else f"{falls(ALL[a], BUILT[h], inside):.0f}" for h in halls for inside in (False, True)]
        out.append(f"| **{ALL[a]['name']}** | " + " | ".join(cells) + " |")
    out += ["", "## Buildings", ""] + head("Building", "Side", "Health", "Armour", "Wide, deep, high", "Supply", "Weapon")
    for b in BUILT.values():
        arms = "<br>".join(f"{w[0]}: {w[1]}, {w[2]:g}, {w[3]:g} s, {w[4]} m" for w in b["weapons"]) or "-"
        out.append(f"| **{b['name']}** | {side_name[b['side']]} | {b['health']}" + (f" + {b['shield']}" if b["shield"] else "") + f" | {b['armour']} | {', '.join(map(str, b['size']))} m | {b['gives'] or '-'} | {arms} |")
    out += ["", "## The openings of the AI against the clock", "", "Played by the script, with nobody attacking. Losses and studies are guesses in it.", ""]
    out += head("Opening", "Side", "Second claim", "Last step stands", "Army supply at minute 5, 10, 15, 20", "What stood when")
    for side, name, when, curve, left, purse in plans:
        steps = [f"{(ALL.get(k) or BUILT.get(k) or {'name': k})['name']} {v}" for k, v in when.items() if k in BUILT]
        out.append(f"| **{name}** | {side_name[side]} | {when.get('claim 2', '-')} | {max((v for k, v in when.items() if k in BUILT or k == 'claim 2'), key=lambda v: int(v.split(':')[0]) * 60 + int(v.split(':')[1]))} | {', '.join(f'{v:g}' for v in curve.values())} | {', '.join(steps)} |")
    out += ["", "## Rules of the whole game", ""] + head("Part", "Name", "Value")
    for part, rows in RULES.items():
        for name, v in rows.items():
            text = ", ".join(f"{a.replace('_', ' ')} {b}" for a, b in v.items()) if isinstance(v, dict) else ", ".join(map(str, v)) if isinstance(v, list) else v
            out.append(f"| {part.capitalize()} | {name.replace('_', ' ')} | {text} |")
    (HERE / "NUMBERS.md").write_text("\n".join(out) + "\n")

    out = ["# Abilities and studies", "", "Written by `python3 -I games/claimfall/numbers.py` from `abilities.toml` and `studies.toml`. Do not edit.", "", "- **Takes** is how long everybody can see or hear it coming. **Wait** is until the next one.", "- Every ability has an answer that needs no other ability. The script refuses one without.", "- Energy: 200 at most, 50 at birth, 0.8 a second.", ""]
    for side in ("outfit", "glut", "halcyon", "calls"):
        out += [f"## {side_name[side]}", ""] + head("Ability", "Who, and the key", "Price", "Wait", "Reach", "Takes, lasts", "What it does", "What to do against it")
        for a in (a for a in skills.values() if a["side"] == side):
            who = ", ".join((ALL.get(w) or BUILT[w])["name"] for w in a["who"])
            who = "All of the Glut that walks" if len(a["who"]) > 6 else who
            needs = f"<br>*Needs {studies[a['needs']]['name'] if a['needs'] in studies else a['needs']}*" if a["needs"] else ""
            number = lambda v, unit: f"{v:g}{unit}" if v else "-"
            out.append(f"| **{a['name']}**{needs} | {who}: {a['key']} | {a['price']} | {number(a['wait'], ' s')} | {number(a['reach'], ' m')} | {number(a['takes'], ' s')}, {number(a['lasts'], ' s')} | {a['effect']} | {a['answer']} |")
        out.append("")
        if side != "calls":
            out += [f"### Studies of {side_name[side].lower().replace('the ', 'the ')}", ""] + head("Study", "Where, and what it needs", "Ore, vapour", "Seconds", "What it does exactly")
            for s in (s for s in studies.values() if s["side"] == side):
                name = s["name"] + (" I to III" if len(s["price"]) == 3 else "")
                out.append(f"| **{name}** | {s['at']} | {' / '.join(', '.join(map(str, p)) for p in s['price'])} | {' / '.join(map(str, s['seconds']))} | {s['effect']} |")
            out.append("")
    (HERE / "ABILITIES.md").write_text("\n".join(out))


if __name__ == "__main__":
    if sys.argv[1:2] == ["openings"]:
        for side, name, when, curve, left, purse in openings():
            print(f"{side}, {name}: army supply at minute {curve}, unspent {purse}" + (f", NEVER BUILT {left}" if left else ""))
            print("   " + ", ".join(f"{k} {v}" for k, v in when.items()))
        sys.exit()
    if sys.argv[1:2] == ["duel"]:
        left = fight(ALL[sys.argv[2]], ALL[sys.argv[3]], print)
        print(f"left: {left[0]:.0%} and {left[1]:.0%}")
        sys.exit()
    keys, won = matrix()
    wrong = []
    for k, u in ALL.items():
        for by in u["loses_to"]:
            if by not in ALL:
                sys.exit(f"{k} loses to {by}, which does not exist")
            score = won.get((by, k)) if u["weapons"] else (1 if weapon_for(ALL[by], u) else -1)
            if score is None or score < 0.1:
                wrong.append(f"{by} should beat {k}, and gets {score if score is None else round(score, 2)}")
        for by in u["loses_close_to"]:
            left = fight(ALL[by], u, begins=12)
            if left[0] - left[1] < 0.1:
                wrong.append(f"{by} should beat {k} from close by, and gets {left[0] - left[1]:.2f}")
    more, skills, studies = faults()
    wrong += more
    if not wrong:
        book(keys, won, openings(), skills, studies)
    print(f"{len(keys)} kinds with weapons, {len(won) // 2} fights, {len(skills)} abilities, {sum(len(s['price']) for s in studies.values())} steps of study, {len(BUILT)} buildings")
    print("\n".join(wrong) or "Everyone loses to whom they should, and the files agree. NUMBERS.md and ABILITIES.md are written")
    print("\nwins of those that could hit each other or be hit:")
    for k in sorted(keys, key=lambda k: -sum(won.get((k, o), 0) > 0.1 for o in keys)):
        w = [o for o in keys if won.get((k, o), 0) > 0.1]
        l = [o for o in keys if won.get((k, o), 0) < -0.1]
        print(f"{k:17} {len(w):2} : {len(l):2}  loses to {', '.join(l)[:150]}")
    sys.exit(bool(wrong))
