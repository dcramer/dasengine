// The map: what is in a place, seen from above. Every change is an ordinary `edit`, as in a terminal.
"use strict";
const $ = (id) => document.getElementById(id);
const canvas = $("map"), draw = canvas.getContext("2d");
const world = (location.search.match(/world=(\d+)/) || [0, "1"])[1];
let things = new Map(), place = "", chosen = null, view = { x: 0, z: 0, scale: 20 }, fitted = "", drag = null;
// Each: the thing, a line for people and agents, and the number that undoes it.
let made = [];

async function ask(command) {
  const answer = await fetch("/map/command", { method: "POST", body: `@${world} ${command}` });
  const words = await answer.text();
  if (!answer.ok || words.startsWith("FAILED")) throw new Error(words.replace(/^FAILED:? ?/, ""));
  return words;
}

function yaw(q) { return Math.atan2(2 * (q[3] * q[1] + q[0] * q[2]), 1 - 2 * (q[1] * q[1] + q[0] * q[0])); }
function times(a, b) {
  return [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
    a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]];
}
function turned(q, v) {
  const [x, y, z, w] = q, [a, b, c] = v;
  const tx = 2 * (y * c - z * b), ty = 2 * (z * a - x * c), tz = 2 * (x * b - y * a);
  return [a + w * tx + y * tz - z * ty, b + w * ty + z * tx - x * tz, c + w * tz + x * ty - y * tx];
}

// The outline of a box from above: the hull of its eight corners.
function outline(t) {
  const half = t.size.map((s) => Math.max(s, 0.3) / 2), points = [];
  let top = -Infinity;
  for (let i = 0; i < 8; i++) {
    const corner = half.map((h, k) => t.middle[k] + (i >> k & 1 ? h : -h));
    const [x, y, z] = turned(t.turn, corner);
    points.push([t.at[0] + x, t.at[2] + z]);
    top = Math.max(top, t.at[1] + y);
  }
  points.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const side = (all) => {
    const out = [];
    for (const p of all) {
      while (out.length > 1) {
        const [a, b] = out.slice(-2);
        if ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) > 0) break;
        out.pop();
      }
      out.push(p);
    }
    return out.slice(0, -1);
  };
  t.hull = side(points).concat(side(points.reverse()));
  t.top = top;
}

async function refresh() {
  if (drag && drag.thing) return;
  const asked = place;
  try {
    const lines = (await ask(`look above ${place}`)).replace(/^tick \d+: /, "").split("\n");
    if (asked !== place || (drag && drag.thing)) return;
    const all = new Map(), places = [];
    for (const line of lines) {
      const w = line.split(" ");
      if (w[0] === "place") place = w[1];
      else if (w[0] === "places") places.push(w);
      else if (w.length > 17) {
        const n = w.slice(1, 17).map(Number);
        const t = { id: w[0], at: n.slice(0, 3), turn: n.slice(3, 7), size: n.slice(7, 10), middle: n.slice(10, 13), color: n.slice(13, 16), kind: w.slice(17).join(" ") };
        outline(t);
        all.set(t.id, t);
      }
    }
    things = all;
    const list = places.map(([, id, count]) => `${id} (${count} things)`).join("|");
    if ($("place").dataset.list !== list) {
      $("place").dataset.list = list;
      $("place").replaceChildren(...places.map(([, id, count]) => new Option(`${id} (${count} things)`, id)));
    }
    $("place").value = place;
    if (chosen && !things.has(chosen)) choose(null);
    if (fitted !== place) fit();
    if (!document.activeElement || !$("fields").contains(document.activeElement)) show();
    problem("");
  } catch (e) { problem(e.message); }
  paint();
}

// In a building most things are under a roof. Then the map starts without the roofs.
function lift_roofs() {
  const all = [...things.values()], roofs = all.filter((t) => t.size[0] * t.size[2] > 9), lowest = [];
  for (const t of all) {
    const over = roofs.filter((r) => r.at[1] > t.top + 1.5 && Math.hypot(r.at[0] - t.at[0], r.at[2] - t.at[2]) < Math.min(r.size[0], r.size[2]) / 2);
    if (over.length) lowest.push(Math.min(...over.map((r) => r.top)));
  }
  lowest.sort((a, b) => a - b);
  // Rooms have different heights. This one shows most of them.
  const roof = lowest.length > all.length * 0.1 ? lowest[Math.floor(lowest.length / 4)] : Infinity;
  $("roof").value = Math.floor(100 * all.filter((t) => t.top < roof - 0.01).length / Math.max(all.length, 1));
}

function fit() {
  fitted = place;
  lift_roofs();
  const xs = [], zs = [];
  for (const t of things.values()) for (const [x, z] of t.hull) { xs.push(x); zs.push(z); }
  if (!xs.length) return;
  xs.sort((a, b) => a - b); zs.sort((a, b) => a - b);
  // One thing far away must not make all the others tiny.
  const from = (all, part) => all[Math.floor((all.length - 1) * part)];
  const [l, r, n, f] = [from(xs, 0.03), from(xs, 0.97), from(zs, 0.03), from(zs, 0.97)];
  view = { x: (l + r) / 2, z: (n + f) / 2, scale: 0.9 * Math.min(canvas.clientWidth / Math.max(r - l, 1), canvas.clientHeight / Math.max(f - n, 1)) };
}

function roof() {
  const tops = [...things.values()].map((t) => t.top).sort((a, b) => a - b);
  const part = Number($("roof").value) / 100;
  const at = part >= 1 || !tops.length ? Infinity : tops[Math.max(0, Math.floor(tops.length * part) - 1)];
  $("roof-at").textContent = at === Infinity ? "nothing" : `${at.toFixed(1)} m`;
  return at;
}
const visible = () => { const at = roof(); return [...things.values()].filter((t) => t.top <= at).sort((a, b) => a.top - b.top); };
const screen = ([x, z]) => [(x - view.x) * view.scale + canvas.clientWidth / 2, (z - view.z) * view.scale + canvas.clientHeight / 2];
const ground = (x, y) => [(x - canvas.clientWidth / 2) / view.scale + view.x, (y - canvas.clientHeight / 2) / view.scale + view.z];

function paint() {
  const sharp = devicePixelRatio || 1, [w, h] = [canvas.clientWidth, canvas.clientHeight];
  if (canvas.width !== Math.round(w * sharp)) canvas.width = Math.round(w * sharp);
  if (canvas.height !== Math.round(h * sharp)) canvas.height = Math.round(h * sharp);
  draw.setTransform(sharp, 0, 0, sharp, 0, 0);
  draw.fillStyle = "#14181c"; draw.fillRect(0, 0, w, h);
  let gap = 1; while (gap * view.scale < 24) gap *= gap * view.scale < 5 ? 10 : 5;
  const [left, back] = ground(0, 0), [right, front] = ground(w, h);
  draw.strokeStyle = "#222a31"; draw.lineWidth = 1; draw.beginPath();
  for (let x = Math.ceil(left / gap) * gap; x < right; x += gap) { const s = screen([x, 0])[0]; draw.moveTo(s, 0); draw.lineTo(s, h); }
  for (let z = Math.ceil(back / gap) * gap; z < front; z += gap) { const s = screen([0, z])[1]; draw.moveTo(0, s); draw.lineTo(w, s); }
  draw.stroke();
  for (const t of visible()) {
    draw.beginPath();
    t.hull.forEach((p, i) => { const [x, y] = screen(p); if (i) draw.lineTo(x, y); else draw.moveTo(x, y); });
    draw.closePath();
    // Dark colours would vanish on the dark ground.
    const c = t.color.map((v) => Math.round(255 * Math.min(1, 0.18 + 0.82 * Math.max(0, v))));
    draw.globalAlpha = 0.8; draw.fillStyle = `rgb(${c})`; draw.fill(); draw.globalAlpha = 1;
    draw.strokeStyle = t.id === chosen ? "#ffd166" : "rgba(0,0,0,.55)"; draw.lineWidth = t.id === chosen ? 3 : 1; draw.stroke();
  }
  draw.fillStyle = "#93a0aa"; draw.font = "12px system-ui"; draw.fillText(`one square is ${gap} m`, 12, h - 12);
}

function under(x, y) {
  const [px, pz] = ground(x, y);
  return visible().reverse().find((t) => t.hull.every((a, i) => {
    const b = t.hull[(i + 1) % t.hull.length];
    return (b[0] - a[0]) * (pz - a[1]) - (b[1] - a[1]) * (px - a[0]) >= 0;
  }));
}

function choose(id) { chosen = id; show(); paint(); }
function show() {
  const t = things.get(chosen);
  $("fields").hidden = !t;
  $("name").textContent = t ? `${t.id} ${t.kind}` : "Nothing chosen";
  if (!t) return;
  ["x", "y", "z"].forEach((axis, i) => { $(axis).value = Number(t.at[i].toFixed(3)); });
  $("turn").value = Number((yaw(t.turn) * 180 / Math.PI).toFixed(1));
}
function problem(words) { $("problem").textContent = words; }

async function change(command, id) {
  try {
    const answer = await ask(command);
    const number = (answer.match(/edit (\d+)/) || [])[1];
    // Pushing the same thing around ten times is one change to whoever reads the list.
    const last = made[made.length - 1];
    const same = last && id && last.id === id && last.what === command.replace(/=.*/, "").split(" ").slice(2).join();
    const one = { id, what: command.replace(/=.*/, "").split(" ").slice(2).join(), line: command, undo: [number] };
    if (same) one.undo = [number, ...made.pop().undo];
    made.push(one);
    list();
    const made_id = (answer.match(/made (e[\d.]+)/) || answer.match(/\b(e\d[\d.]*)\b/) || [])[1];
    if (!id && made_id) chosen = made_id;
    await refresh();
  } catch (e) { problem(e.message); drag = null; await refresh(); }
}
function list() {
  $("changes").value = made.map((one) => one.line).join("\n");
  $("undo").disabled = $("take").disabled = !made.length;
}

const step = () => Number($("grid").value);
const snap = (v) => step() ? Math.round(v / step()) * step() : v;
const number = (v) => Number(v.toFixed(4));
// Shown at once, so that keys pressed quickly add up.
function move(t, at) {
  t.at = at; outline(t); show(); paint();
  return change(`edit ${t.id} Spot.at=${at.map(number).join(",")}`, t.id);
}
function turn(t, degrees) {
  const half = degrees * Math.PI / 360;
  t.turn = times([0, Math.sin(half), 0, Math.cos(half)], t.turn);
  outline(t); show(); paint();
  return change(`edit ${t.id} Spot.turn=${t.turn.map((v) => Number(v.toFixed(6))).join(",")}`, t.id);
}

canvas.addEventListener("pointerdown", (e) => {
  canvas.focus(); canvas.setPointerCapture(e.pointerId);
  const t = under(e.offsetX, e.offsetY);
  choose(t ? t.id : null);
  drag = { x: e.offsetX, y: e.offsetY, view: { ...view }, thing: t, at: t && [...t.at], moved: false };
});
canvas.addEventListener("pointermove", (e) => {
  if (!drag) { canvas.style.cursor = under(e.offsetX, e.offsetY) ? "move" : "grab"; return; }
  const dx = (e.offsetX - drag.x) / view.scale, dz = (e.offsetY - drag.y) / view.scale;
  if (Math.hypot(e.offsetX - drag.x, e.offsetY - drag.y) > 3) drag.moved = true;
  if (!drag.moved) return;
  if (drag.thing) {
    drag.thing.at = [snap(drag.at[0] + dx), drag.at[1], snap(drag.at[2] + dz)];
    outline(drag.thing); show();
  } else { view.x = drag.view.x - dx; view.z = drag.view.z - dz; }
  paint();
});
canvas.addEventListener("pointerup", async () => {
  const { thing, moved } = drag || {};
  drag = null;
  if (thing && moved) await move(thing, thing.at);
});
canvas.addEventListener("wheel", (e) => {
  e.preventDefault();
  const [x, z] = ground(e.offsetX, e.offsetY);
  view.scale = Math.min(2000, Math.max(0.05, view.scale * Math.exp(-e.deltaY * 0.0012)));
  const [nx, nz] = ground(e.offsetX, e.offsetY);
  view.x += x - nx; view.z += z - nz;
  paint();
}, { passive: false });
canvas.addEventListener("keydown", (e) => {
  const t = things.get(chosen), by = step() || 0.05;
  const ways = { ArrowLeft: [-by, 0, 0], ArrowRight: [by, 0, 0], ArrowUp: [0, 0, -by], ArrowDown: [0, 0, by], PageUp: [0, by, 0], PageDown: [0, -by, 0] };
  if (e.key === "Tab" && !e.shiftKey) {
    const all = visible(), next = all[all.findIndex((one) => one.id === chosen) + 1];
    // After the last one, Tab goes on to the rest of the page.
    if (next) { e.preventDefault(); choose(next.id); } else choose(null);
  } else if (t && ways[e.code]) { e.preventDefault(); move(t, t.at.map((v, i) => v + ways[e.code][i])); }
  else if (t && (e.code === "KeyQ" || e.code === "KeyE")) turn(t, e.code === "KeyQ" ? 15 : -15);
});
["x", "y", "z"].forEach((axis) => $(axis).addEventListener("change", () => {
  const t = things.get(chosen);
  if (t) move(t, ["x", "y", "z"].map((a) => Number($(a).value) || 0));
}));
$("turn").addEventListener("change", () => { const t = things.get(chosen); if (t) turn(t, Number($("turn").value) - yaw(t.turn) * 180 / Math.PI); });
$("copy").addEventListener("click", () => {
  const t = things.get(chosen);
  if (t) change(`edit new like ${t.id} Spot.at=${[t.at[0] + (step() || 0.5) * 2, t.at[1], t.at[2]].map(number).join(",")}`, null);
});
$("end").addEventListener("click", () => { if (chosen) change(`edit end ${chosen}`, null); });
$("undo").addEventListener("click", async () => {
  const last = made.pop();
  try { for (const one of last.undo) await ask(`edit undo ${one}`); } catch (e) { problem(e.message); }
  list(); await refresh();
});
$("take").addEventListener("click", async () => {
  try { await navigator.clipboard.writeText($("changes").value); $("take").textContent = "Copied"; setTimeout(() => { $("take").textContent = "Copy these lines"; }, 1500); }
  catch { $("changes").select(); problem("The browser does not allow it. Press Ctrl and C"); }
});
$("place").addEventListener("change", () => { place = $("place").value; choose(null); refresh(); });
$("roof").addEventListener("input", paint);
addEventListener("resize", paint);
refresh();
setInterval(() => { if (!document.hidden) refresh(); }, 1000);
