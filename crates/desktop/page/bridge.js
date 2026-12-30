// The page's half of the talk between a game's page and the program around it. The other half is src/talk.rs.
// It does what crates/client/src/browser does in a browser, so that one page.html works in both.
(() => {
  "use strict";
  const root = document.documentElement;
  const picture = document.querySelector(".das-picture");
  const send = (kind, text = "") => window.ipc.postMessage(`${kind} ${text}`);
  const every = (within, name) => {
    const found = [...within.querySelectorAll(`[${name}]`)];
    if (within.hasAttribute(name)) found.unshift(within);
    return found.map((element) => [element, element.getAttribute(name)]);
  };

  // ---- Texts, in the language of the player ----------------------------------------------------------------------

  /** English texts of the page, and what they are now. */
  let said = new Map();
  const say = (text) => said.get(text) ?? text;

  /** Every text below a node, but not what games fill in and not what has translate="no". */
  const texts_below = (node, found = []) => {
    if (node.nodeType === Node.TEXT_NODE) {
      if (/\p{L}/u.test(node.data)) found.push([node, node.data]);
      return found;
    }
    const own = node.nodeType === Node.ELEMENT_NODE && node.getAttribute("translate") === "no";
    if (own || ["SCRIPT", "STYLE", "TEMPLATE"].includes(node.nodeName)) return found;
    node.childNodes.forEach((child) => texts_below(child, found));
    return found;
  };
  /** Says a text of the page, and leaves the spaces around it. */
  const say_node = ([node, text]) => {
    const inner = text.trim();
    const now = text.replace(inner, () => say(inner));
    if (node.data !== now) node.data = now;
  };

  // ---- What shows which value ------------------------------------------------------------------------------------

  const hooks = new Map();
  const add = (name, give) => hooks.set(name, [...(hooks.get(name) ?? []), give]);
  const problems = [];

  // Only touches the page if something is different, because every touch costs work.
  const set_text = (element, value, translated) => {
    const text = translated === value || element.closest("[translate=no]") ? value : translated;
    if (element.textContent !== text) element.textContent = text;
  };
  const set_attribute = (element, name, value) => {
    if (element.getAttribute(name) !== value) element.setAttribute(name, value);
  };
  const set_style = (element, name, value) => {
    if (element.style.getPropertyValue(name) !== value) element.style.setProperty(name, value);
  };
  const pairs = (rules) => rules.split(";").filter((rule) => rule.includes(":")).map((rule) => {
    const at = rule.indexOf(":");
    return [rule.slice(0, at).trim(), rule.slice(at + 1).trim()];
  });

  const fill = (list, template, value, translated) => {
    const rows = value === "" ? [] : value.split("\n");
    const others = translated.split("\n");
    while (list.childElementCount > rows.length) list.lastElementChild.remove();
    while (list.childElementCount < rows.length) {
      const row = template.cloneNode(true);
      texts_below(row).forEach(say_node);
      list.append(row);
    }
    rows.forEach((row, i) => {
      const element = list.children[i];
      const [fields, own] = [row.split("\t"), (others[i] ?? row).split("\t")];
      const field = (index) => fields[Number(index)] ?? "";
      for (const [part, index] of every(element, "data-field")) set_text(part, field(index), own[Number(index)] ?? "");
      for (const [part, index] of every(element, "data-field-mark")) set_attribute(part, "data-is", field(index));
      for (const [part, index] of every(element, "data-field-do")) set_attribute(part, "data-do", field(index));
      for (const [part, rules] of every(element, "data-field-style")) {
        for (const [name, index] of pairs(rules)) set_style(part, name, field(index));
      }
    });
  };

  for (const [element, name] of every(root, "data-text")) {
    add(name, (value, translated) => set_text(element, value, translated));
  }
  for (const [element, rule] of every(root, "data-show")) {
    // Nothing has a value yet. `name=` is for what is there until it has one.
    element.hidden = !rule.endsWith("=");
    const at = rule.indexOf("=");
    const [name, wanted] = at < 0 ? [rule] : [rule.slice(0, at), rule.slice(at + 1)];
    add(name, (value) => {
      const hidden = wanted === undefined ? value === "" || value === "0" : value !== wanted;
      if (element.hidden !== hidden) element.hidden = hidden;
    });
  }
  for (const [element, name] of every(root, "data-mark")) {
    add(name, (value) => set_attribute(element, "data-is", value));
  }
  for (const [element, rules] of every(root, "data-style")) {
    for (const [style, name] of pairs(rules)) add(name, (value) => set_style(element, style, value));
  }
  const lists = [];
  const templates = [];
  for (const [element, name] of every(root, "data-list")) {
    const row = element.querySelector("template")?.content.firstElementChild;
    if (!row) {
      problems.push(`the element with data-list="${name}" needs a <template> with one element inside it`);
      continue;
    }
    element.textContent = "";
    lists.push([element, name]);
    templates.push(row);
    add(name, (value, translated) => fill(element, row, value, translated));
  }
  const texts = texts_below(document.body);

  /** A film shows the picture, and nothing that a page lays over it. Also what a game adds to its page later. */
  const only_the_picture = (filmed) => {
    const there = document.getElementById("das-filmed");
    if (!filmed) return there?.remove();
    if (there) return;
    const style = document.createElement("style");
    style.id = "das-filmed";
    style.textContent = "* { visibility: hidden !important; cursor: none !important }";
    root.append(style);
  };

  // ---- What the player chose -------------------------------------------------------------------------------------

  const inputs = every(root, "data-keep").filter(([element]) => element instanceof HTMLInputElement);
  const value_of = (input) => (input.type === "checkbox" ? (input.checked ? "1" : "0") : input.value);
  /** For CSS. */
  const mirror = (name, value) => {
    set_attribute(root, `data-kept-${name}`, value);
    set_style(root, `--kept-${name}`, value);
  };
  const keep = (input) => {
    const [name, value] = [input.getAttribute("data-keep"), value_of(input)];
    mirror(name, value);
    send("keep", `${name}=${value}`);
  };
  const was_kept = (name, value) => {
    mirror(name, value);
    for (const [input] of inputs.filter(([, own]) => own === name)) {
      if (input.type === "checkbox") input.checked = value === "1";
      else input.value = value;
    }
  };
  document.addEventListener("input", ({ target }) => {
    if (target instanceof HTMLInputElement && target.hasAttribute("data-keep")) keep(target);
  });

  // ---- What the program says -------------------------------------------------------------------------------------

  /** The next key or button goes to an action, whoever has the mouse. */
  let waits = false;
  const own = {
    filmed: (value) => only_the_picture(value !== ""),
    "keys-wait": (value) => { waits = value !== ""; },
    // So that a tool can find this player in the running game.
    me: (value) => set_attribute(root, "data-me", value),
    hands: (value) => set_attribute(root, "data-hands", value),
  };
  const give = (name, value, translated = value) => {
    if (Object.hasOwn(own, name)) own[name](value);
    if (name.startsWith("kept-")) was_kept(name.slice(5), value);
    hooks.get(name)?.forEach((one) => one(value, translated));
  };

  let begun = false;
  const orders = {
    value: give,
    /** Another language: `[English, said]` for each text of the page. All values come again after it. */
    speak: (code, back, all) => {
      set_attribute(root, "lang", code);
      set_attribute(root, "dir", back ? "rtl" : "ltr");
      said = new Map(all);
      texts.forEach(say_node);
      // Rows have texts of their own, so they are made again.
      lists.forEach(([list]) => { list.textContent = ""; });
    },
    /** Everything is there that the page has to know at its start. Now it says what its inputs are set to. */
    begin: () => {
      if (begun) return;
      begun = true;
      inputs.forEach(([input]) => keep(input));
    },
    /** All clicks and keys go through the page to the game. */
    through: (on) => {
      root.toggleAttribute("data-through", on);
      if (on) document.activeElement?.blur();
    },
    /** The player does something, and the page cannot hear it. Parts that fade while nobody does anything come back. */
    stir: () => document.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, movementX: 1 })),
    pad: (key) => in_menu(key),
  };
  window.das = Object.freeze({
    hear: (all) => {
      for (const [order, ...rest] of all) {
        // A mistake in one must not lose the others.
        try { orders[order](...rest); } catch (problem) { send("problem", `the page: ${order} ${rest[0]}: ${problem}`); }
      }
    },
  });

  // ---- What the player does --------------------------------------------------------------------------------------

  const forget = (button) => {
    // The second click means it.
    if (button.getAttribute("data-is") === "sure") {
      give("problem", "Deleting everything about you.", say("Deleting everything about you."));
      return send("do", "forget-me");
    }
    button.textContent = say(button.getAttribute("data-sure") ?? "Click again to delete. This cannot be undone");
    button.setAttribute("data-is", "sure");
  };
  document.addEventListener("click", ({ target }) => {
    const button = target.closest?.("[data-do]");
    if (!button) return;
    const asked = button.getAttribute("data-do");
    if (asked === "forget-me") forget(button);
    else send("do", asked);
  });

  /** Somebody writes in it, so keys are letters and not orders. */
  const is_written_in = (element) =>
    element instanceof HTMLTextAreaElement
    || (element instanceof HTMLInputElement && !["range", "checkbox", "radio", "button"].includes(element.type));
  for (const [name, down] of [["keydown", 1], ["keyup", 0]]) {
    window.addEventListener(name, (event) => {
      if (!event.isTrusted) return;
      const of_the_window = event.code === "Escape" || /^F\d+$/.test(event.code);
      const on = document.activeElement;
      if (is_written_in(on)) {
        if (!of_the_window) return;
        if (event.code === "Escape") on.blur();
      }
      // Alt and F4 closes the window. An arrow moves a slider, and is still told.
      const slides = on instanceof HTMLInputElement && on.type === "range" && event.code.startsWith("Arrow");
      if (!event.altKey && !slides) event.preventDefault();
      if (!event.repeat && event.code) send("key", `${down} ${event.code}`);
    }, { capture: true });
  }

  /** Every finger or button that holds an action. */
  const holds = new Map();
  window.addEventListener("pointerdown", (event) => {
    const action = event.target.closest?.("[data-hold]")?.getAttribute("data-hold");
    if (!action) return;
    // Otherwise it also clicks.
    event.preventDefault();
    holds.set(event.pointerId, action);
    send("key", `1 ${action}`);
  });
  const let_go = (event) => {
    const action = holds.get(event.pointerId);
    if (holds.delete(event.pointerId)) send("key", `0 ${action}`);
  };
  window.addEventListener("pointerup", let_go);
  window.addEventListener("pointercancel", let_go);

  window.addEventListener("mousedown", ({ target, button }) => {
    // While a new key is chosen, a button of the page is still a button.
    if (target === picture || (waits && !target.closest?.("[data-do]"))) send("button", `1 ${button}`);
  });
  window.addEventListener("mouseup", ({ button }) => send("button", `0 ${button}`));
  let point;
  window.addEventListener("mousemove", (event) => {
    if (!event.isTrusted) return;
    // One for each picture is enough.
    if (!point) requestAnimationFrame(() => {
      send("point", `${(point[0] / innerWidth) * 2 - 1} ${1 - (point[1] / innerHeight) * 2}`);
      point = undefined;
    });
    point = [event.clientX, event.clientY];
  });
  let [gathered, turned] = [0, 0];
  window.addEventListener("wheel", (event) => {
    // A list on the page scrolls, and the game does nothing.
    if (event.target.closest?.(".menu, .sheet, details")) return;
    // A notch of a wheel is about 100. A trackpad sends many small moves, which together make one.
    const whole = (event.timeStamp - turned > 250 ? 0 : gathered) + event.deltaY * (event.deltaMode === 0 ? 1 : 34);
    const notches = Math.max(-1, Math.min(1, Math.trunc(whole / 60)));
    [gathered, turned] = [notches ? 0 : whole, event.timeStamp];
    if (notches) send("wheel", String(-notches));
  }, { passive: true });
  window.addEventListener("contextmenu", (event) => event.preventDefault());
  // Another window is in front, and hears it when keys are let go.
  window.addEventListener("blur", () => { holds.clear(); send("left"); });

  /** A pad moves from button to button, and presses them. */
  const in_menu = (key) => {
    const buttons = [...document.querySelectorAll("[data-do], [data-keep]")]
      .filter((element) => element.offsetWidth > 0 && element.offsetHeight > 0);
    const at = buttons.indexOf(document.activeElement);
    if (key === "PadA") {
      if (at >= 0) buttons[at].click();
      else if (buttons.length) buttons[0].focus();
      else send("nothing");
      return;
    }
    const on = ["PadDown", "PadRight", "StickDown", "StickRight"].includes(key);
    const back = ["PadUp", "PadLeft", "StickUp", "StickLeft"].includes(key);
    if (!buttons.length || !(on || back)) return;
    buttons[at < 0 ? 0 : (at + (on ? 1 : buttons.length - 1)) % buttons.length].focus();
  };

  // ---- The start -------------------------------------------------------------------------------------------------

  const english = new Set(["Deleting everything about you.", "Click again to delete. This cannot be undone"]);
  [...texts, ...templates.flatMap((row) => texts_below(row))].forEach(([, text]) => english.add(text.trim()));
  every(root, "data-sure").forEach(([, text]) => english.add(text));
  // The world is in this program, so there is nobody to invite.
  every(root, "data-do").filter(([, asked]) => asked === "invite").forEach(([button]) => { button.hidden = true; });
  set_attribute(root, "data-hands", "keys");
  problems.forEach((problem) => send("problem", problem));
  send("ready", [navigator.language, lists.map(([, name]) => name).join("\x1e"), [...english].join("\x1e")].join("\x1f"));
})();
