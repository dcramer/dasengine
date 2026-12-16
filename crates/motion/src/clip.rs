use das_math::Vec3;

/// Movement told step by step, as text. Each line is a track: a name, and then a time and three numbers for
/// each step, with `|` between steps.
///
/// ```text
/// seconds 2.2
/// gun.turn   0 0 0 0 | 0.3 12 -8 20 | 1.8 12 -8 20 | 2.2 0 0 0
/// left.at    0 0 0 0 | 0.5 0 -0.2 0.1 | 1.4 0 0 0
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip {
    pub seconds: f32,
    tracks: Vec<(String, Vec<(f32, Vec3)>)>,
}

impl Clip {
    pub fn read(text: &str) -> Result<Self, String> {
        let mut clip = Self::default();
        for (number, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let wrong = |what: &str| format!("line {}: {what}\n  {line}", number + 1);
            let (name, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            if name == "seconds" {
                let seconds = rest.trim().parse::<f32>().ok().filter(|seconds| *seconds > 0.0);
                clip.seconds = seconds.ok_or_else(|| wrong("after \"seconds\" comes how long it takes"))?;
                continue;
            }
            let mut steps: Vec<(f32, Vec3)> = Vec::new();
            for step in rest.split('|') {
                let numbers: Vec<f32> =
                    step.split_whitespace().filter_map(|word| word.parse().ok()).collect();
                let [time, x, y, z] = numbers[..] else {
                    return Err(wrong("each step is a time and three numbers, with | between steps"));
                };
                if steps.last().is_some_and(|last| last.0 >= time) {
                    return Err(wrong("each time must be later than the one before"));
                }
                steps.push((time, Vec3::new(x, y, z)));
            }
            clip.seconds = clip.seconds.max(steps.last().map_or(0.0, |step| step.0));
            clip.tracks.push((name.to_owned(), steps));
        }
        Ok(clip)
    }

    /// The value of a track at a time. Zero if there is no such track.
    pub fn at(&self, track: &str, seconds: f32) -> Vec3 {
        let Some((_, steps)) = self.tracks.iter().find(|(name, _)| name == track) else { return Vec3::ZERO };
        let next = steps.partition_point(|step| step.0 <= seconds);
        match (next.checked_sub(1).map(|i| steps[i]), steps.get(next)) {
            (Some(from), Some(to)) => {
                let part = (seconds - from.0) / (to.0 - from.0);
                from.1.blend(to.1, part * part * (3.0 - 2.0 * part))
            }
            (Some(last), None) => last.1,
            (None, first) => first.map_or(Vec3::ZERO, |first| first.1),
        }
    }
}
