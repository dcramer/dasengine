use das_math::DVec3;

/// A box in the axes of one place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub low: DVec3,
    pub high: DVec3,
}

impl Bounds {
    pub const NOTHING: Self = Self {
        low: DVec3::new(f64::MAX, f64::MAX, f64::MAX),
        high: DVec3::new(f64::MIN, f64::MIN, f64::MIN),
    };

    pub fn around(at: DVec3, reach: f64) -> Self {
        let reach = DVec3::new(reach, reach, reach);
        Self { low: at - reach, high: at + reach }
    }

    pub fn with(&self, other: &Self) -> Self {
        Self { low: self.low.min(other.low), high: self.high.max(other.high) }
    }

    pub fn meets(&self, other: &Self) -> bool {
        let (a, b) =
            ((self.low.to_array(), self.high.to_array()), (other.low.to_array(), other.high.to_array()));
        (0..3).all(|i| a.0[i] <= b.1[i] && b.0[i] <= a.1[i])
    }

    fn middle(&self) -> DVec3 {
        (self.low + self.high) * 0.5
    }

    /// The part of the way at which a line enters, if it does so before `limit`.
    fn entered(&self, from: DVec3, way: DVec3, wider: f64, limit: f64) -> Option<f64> {
        let (from, way) = (from.to_array(), way.to_array());
        let (low, high) = (self.low.to_array(), self.high.to_array());
        let (mut enter, mut leave) = (0.0_f64, limit);
        for i in 0..3 {
            let (low, high) = (low[i] - wider, high[i] + wider);
            if way[i].abs() < 1e-12 {
                if from[i] < low || from[i] > high {
                    return None;
                }
                continue;
            }
            let (one, two) = ((low - from[i]) / way[i], (high - from[i]) / way[i]);
            (enter, leave) = (enter.max(one.min(two)), leave.min(one.max(two)));
        }
        (enter <= leave).then_some(enter)
    }
}

#[derive(Clone, Copy, Debug)]
struct Node {
    bounds: Bounds,
    /// The first of its things, if `count` is above 0. Otherwise the second of its two halves. The first
    /// half always comes right after its parent.
    index: u32,
    count: u32,
}

/// Boxes within boxes, so that most of them never need to be looked at.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tree {
    nodes: Vec<Node>,
    things: Vec<(u32, Bounds)>,
}

const LEAF: usize = 4;

impl Tree {
    pub fn build(&mut self, things: impl Iterator<Item = (u32, Bounds)>) {
        self.nodes.clear();
        self.things.clear();
        self.things.extend(things);
        if !self.things.is_empty() {
            self.split(0, self.things.len());
        }
    }

    pub fn bounds(&self) -> Bounds {
        self.nodes.first().map_or(Bounds::NOTHING, |node| node.bounds)
    }

    fn split(&mut self, start: usize, end: usize) {
        let things = &mut self.things[start..end];
        let bounds = things.iter().fold(Bounds::NOTHING, |all, (_, one)| all.with(one));
        let place = self.nodes.len();
        self.nodes.push(Node { bounds, index: start as u32, count: (end - start) as u32 });
        if end - start <= LEAF {
            return;
        }
        let size = (bounds.high - bounds.low).to_array();
        let axis = (1..3).fold(0, |best, i| if size[i] > size[best] { i } else { best });
        let along = |bounds: &Bounds| bounds.middle().to_array()[axis];
        let half = things.len() / 2;
        things.select_nth_unstable_by(half, |a, b| along(&a.1).total_cmp(&along(&b.1)).then(a.0.cmp(&b.0)));
        self.split(start, start + half);
        (self.nodes[place].index, self.nodes[place].count) = (self.nodes.len() as u32, 0);
        self.split(start + half, end);
    }

    pub fn each_in(&self, bounds: &Bounds, mut visit: impl FnMut(u32)) {
        let mut waiting = Waiting::start(self);
        while let Some(at) = waiting.next() {
            let node = &self.nodes[at];
            if !node.bounds.meets(bounds) {
                continue;
            }
            if node.count == 0 {
                waiting.add(node.index as usize);
                waiting.add(at + 1);
                continue;
            }
            let things = &self.things[node.index as usize..][..node.count as usize];
            things.iter().filter(|(_, one)| one.meets(bounds)).for_each(|(thing, _)| visit(*thing));
        }
    }

    /// Visits what a line passes within `wider` of. `visit` returns how much of the way still matters, so
    /// that whatever lies behind the nearest hit is skipped.
    pub fn each_along(
        &self,
        from: DVec3,
        way: DVec3,
        wider: f64,
        limit: f64,
        mut visit: impl FnMut(u32) -> f64,
    ) {
        let mut limit = limit;
        let mut waiting = Waiting::start(self);
        while let Some(at) = waiting.next() {
            let node = &self.nodes[at];
            if node.bounds.entered(from, way, wider, limit).is_none() {
                continue;
            }
            if node.count == 0 {
                let enters = |at: usize| self.nodes[at].bounds.entered(from, way, wider, limit);
                let (first, second) = (at + 1, node.index as usize);
                // The nearer half first, because a hit there may rule out the other.
                let swap = enters(second).unwrap_or(f64::MAX) < enters(first).unwrap_or(f64::MAX);
                waiting.add(if swap { first } else { second });
                waiting.add(if swap { second } else { first });
                continue;
            }
            for (thing, bounds) in &self.things[node.index as usize..][..node.count as usize] {
                if bounds.entered(from, way, wider, limit).is_some() {
                    limit = limit.min(visit(*thing));
                }
            }
        }
    }
}

/// Nodes still to look at. Halving a tree of four billion things takes 32 steps, so this never fills up.
struct Waiting {
    nodes: [u32; 64],
    count: usize,
}

impl Waiting {
    fn start(tree: &Tree) -> Self {
        Self { nodes: [0; 64], count: usize::from(!tree.nodes.is_empty()) }
    }

    fn next(&mut self) -> Option<usize> {
        self.count = self.count.checked_sub(1)?;
        Some(self.nodes[self.count] as usize)
    }

    fn add(&mut self, node: usize) {
        self.nodes[self.count] = node as u32;
        self.count += 1;
    }
}
