use crate::{Kind, Layer, Shape, Sound, Stuff};

const KEYS: &str = "at, for, loud, rise, fade, from, to, low, high, wobble, drive, shape, stuff, size, hard, many, rough, mouth and speed";
const LONGEST: f32 = 30.0;
const KINDS: [&str; 10] =
    ["tone", "noise", "ring", "struck", "grains", "scrape", "blast", "voice", "air", "recorded"];
const STUFFS: [(&str, Stuff); 10] = [
    ("steel", Stuff::Steel),
    ("sheet", Stuff::Sheet),
    ("glass", Stuff::Glass),
    ("wood", Stuff::Wood),
    ("plastic", Stuff::Plastic),
    ("stone", Stuff::Stone),
    ("concrete", Stuff::Concrete),
    ("earth", Stuff::Earth),
    ("flesh", Stuff::Flesh),
    ("bone", Stuff::Bone),
];

fn layer(kind: &str, words: &[&str]) -> Result<Layer, String> {
    let mut layer = Layer {
        kind: match kind {
            "tone" => Kind::Tone(Shape::Sine),
            "noise" => Kind::Noise,
            "struck" => Kind::Struck,
            "grains" => Kind::Grains,
            "scrape" => Kind::Scrape,
            "blast" => Kind::Blast,
            "voice" => Kind::Voice,
            "air" => Kind::Air,
            "recorded" => Kind::Recorded(0),
            _ => Kind::Ring,
        },
        at: 0.0,
        // A recording lasts as long as it does.
        lasts: if kind == "recorded" { 0.0 } else { 0.3 },
        loud: 0.5,
        rise: 0.0,
        fade: 0.0,
        pitch: [440.0, 440.0],
        low: None,
        high: None,
        wobble: [0.0, 0.0],
        drive: 0.0,
        stuff: Stuff::Steel,
        size: if kind == "voice" { 1.0 } else { 0.2 },
        hard: 0.7,
        many: if kind == "grains" { 30.0 } else { 0.0 },
        rough: 0.3,
        mouth: [0.5, 0.5],
        speed: [1.0, 1.0],
    };
    let mut to = None;
    let mut i = 0;
    while i < words.len() {
        let key = words[i];
        i += 1;
        if key == "shape" {
            let shape = match words.get(i).copied() {
                Some("sine") => Shape::Sine,
                Some("triangle") => Shape::Triangle,
                Some("saw") => Shape::Saw,
                Some("square") => Shape::Square,
                _ => return Err("after \"shape\" comes sine, triangle, saw or square".to_owned()),
            };
            if !matches!(layer.kind, Kind::Tone(_)) {
                return Err("only a tone has a shape".to_owned());
            }
            layer.kind = Kind::Tone(shape);
            i += 1;
            continue;
        }
        if key == "stuff" {
            let known = |word: &&str| STUFFS.iter().find(|(name, _)| name == word).map(|(_, stuff)| *stuff);
            layer.stuff = words.get(i).and_then(known).ok_or_else(|| {
                format!("after \"stuff\" comes one of {}", STUFFS.map(|(name, _)| name).join(", "))
            })?;
            i += 1;
            continue;
        }
        let mut numbers = Vec::new();
        while let Some(number) = words.get(i).and_then(|word| word.parse::<f32>().ok()) {
            if !number.is_finite() || number < 0.0 {
                return Err(format!("after \"{key}\" comes a number of 0 or more"));
            }
            numbers.push(number);
            i += 1;
        }
        let one = || match numbers[..] {
            [one] => Ok(one),
            _ => Err(format!("after \"{key}\" comes one number")),
        };
        let two = || match numbers[..] {
            [one] => Ok([one, one]),
            [a, b] => Ok([a, b]),
            _ => Err(format!("after \"{key}\" come one or two numbers")),
        };
        match key {
            "at" => layer.at = one()?,
            "for" => layer.lasts = one()?,
            "loud" => layer.loud = one()?,
            "rise" => layer.rise = one()?,
            "fade" => layer.fade = one()?,
            "from" => layer.pitch = [one()?; 2],
            "to" => to = Some(one()?),
            "low" => layer.low = Some(two()?),
            "high" => layer.high = Some(two()?),
            "wobble" => layer.wobble = two()?,
            "drive" => layer.drive = one()?,
            "size" => layer.size = one()?,
            "hard" => layer.hard = one()?.min(1.0),
            "many" => layer.many = one()?,
            "rough" => layer.rough = one()?.min(1.0),
            "speed" => layer.speed = two()?.map(|speed| speed.clamp(0.1, 10.0)),
            "mouth" => layer.mouth = two()?.map(|open| open.min(1.0)),
            _ => return Err(format!("\"{key}\" is nothing known. There is {KEYS}")),
        }
    }
    layer.pitch[1] = to.unwrap_or(layer.pitch[0]);
    if layer.at + layer.lasts > LONGEST {
        return Err(format!("a sound may last {LONGEST} seconds"));
    }
    Ok(layer)
}

pub fn read(text: &str) -> Result<Vec<Sound>, String> {
    let mut sounds: Vec<Sound> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        let words: Vec<&str> = line.split_whitespace().collect();
        let wrong = |what: String| format!("line {}: {what}\n  {line}", number + 1);
        match &words[..] {
            [] => {}
            ["sound", name, rest @ ..] => {
                if sounds.iter().any(|sound| sound.name == *name) {
                    return Err(wrong(format!("there are two sounds called \"{name}\"")));
                }
                let mut sound = Sound {
                    name: (*name).to_owned(),
                    vary: 0.0,
                    loops: false,
                    says: String::new(),
                    clips: Vec::new(),
                    layers: Vec::new(),
                };
                match rest {
                    [] => {}
                    ["loop"] => sound.loops = true,
                    ["vary", part] if part.parse::<f32>().is_ok_and(|part| (0.0..1.0).contains(&part)) => {
                        sound.vary = part.parse().unwrap_or(0.0);
                    }
                    _ => {
                        return Err(wrong(
                            "after the name comes nothing, loop, or vary and a part of 1".to_owned(),
                        ));
                    }
                }
                sounds.push(sound);
            }
            ["says", said @ ..] => {
                let Some(sound) = sounds.last_mut().filter(|_| !said.is_empty()) else {
                    return Err(wrong(
                        "after a sound comes says and what people read who do not hear it".to_owned(),
                    ));
                };
                sound.says = said.join(" ");
            }
            ["recorded", name, rest @ ..] if name.parse::<f32>().is_err() => {
                let Some(sound) = sounds.last_mut() else {
                    return Err(wrong("a layer comes after a line with sound and a name".to_owned()));
                };
                let mut layer = layer("recorded", rest).map_err(wrong)?;
                layer.kind = Kind::Recorded(sound.clips.len() as u16);
                sound.clips.push((*name).to_owned());
                sound.layers.push(layer);
            }
            ["recorded", ..] => {
                return Err(wrong("after \"recorded\" comes the name of a recording".to_owned()));
            }
            [kind, rest @ ..] if KINDS.contains(kind) => {
                let Some(sound) = sounds.last_mut() else {
                    return Err(wrong("a layer comes after a line with sound and a name".to_owned()));
                };
                sound.layers.push(layer(kind, rest).map_err(wrong)?);
            }
            [other, ..] => {
                return Err(wrong(format!(
                    "\"{other}\" is nothing known. A line starts with sound, says, {}",
                    KINDS.join(", ")
                )));
            }
        }
    }
    match sounds.iter().find(|sound| sound.layers.is_empty()) {
        Some(sound) => {
            Err(format!("the sound \"{}\" has no layers. Add a tone, a noise or a ring", sound.name))
        }
        None => Ok(sounds),
    }
}
