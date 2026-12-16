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
}

/// A line that many boxes are asked about. What a box needs of it is worked out once.
struct Line {
    from: [f64; 3],
    /// One divided by the way along each axis, or 0 where it does not go along it.
    per: [f64; 3],
    wider: f64,
}

impl Line {
    fn new(from: DVec3, way: DVec3, wider: f64) -> Self {
        let per = way.to_array().map(|part| if part.abs() < 1e-12 { 0.0 } else { 1.0 / part });
        Self { from: from.to_array(), per, wider }
    }

    /// The part of the way at which it enters a box, if it does so before `limit`.
    fn enters(&self, bounds: &Bounds, limit: f64) -> Option<f64> {
        let (low, high) = (bounds.low.to_array(), bounds.high.to_array());
        let (mut enter, mut leave) = (0.0_f64, limit);
        for i in 0..3 {
            let (low, high) = (low[i] - self.wider - self.from[i], high[i] + self.wider - self.from[i]);
            if self.per[i] == 0.0 {
                if low > 0.0 || high < 0.0 {
                    return None;
                }
                continue;
            }
            let (one, two) = (low * self.per[i], high * self.per[i]);
            let (near, far) = if one < two { (one, two) } else { (two, one) };
            enter = if near > enter { near } else { enter };
            leave = if far < leave { far } else { leave };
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
        let line = Line::new(from, way, wider);
        let mut limit = limit;
        // Nodes that the line enters, and where.
        let mut waiting = [(0_u32, 0.0_f64); DEEPEST];
        let mut count = 0;
        if let Some(enter) = self.nodes.first().and_then(|node| line.enters(&node.bounds, limit)) {
            (waiting[0], count) = ((0, enter), 1);
        }
        while count > 0 {
            count -= 1;
            let (at, enter) = waiting[count];
            // Something nearer may have been hit since.
            if enter > limit {
                continue;
            }
            let node = &self.nodes[at as usize];
            if node.count == 0 {
                let halves = [at + 1, node.index].map(|half| {
                    line.enters(&self.nodes[half as usize].bounds, limit).map(|enter| (half, enter))
                });
                // The nearer half first, because a hit there may rule out the other.
                let halves = match halves {
                    [Some(first), Some(second)] if second.1 < first.1 => [Some(first), Some(second)],
                    [first, second] => [second, first],
                };
                #[cfg(fault = "rays_forget_the_farther_half")]
                let halves = [halves[1].or(halves[0])];
                for half in halves.into_iter().flatten() {
                    waiting[count] = half;
                    count += 1;
                }
                continue;
            }
            for (thing, bounds) in &self.things[node.index as usize..][..node.count as usize] {
                if line.enters(bounds, limit).is_some() {
                    limit = limit.min(visit(*thing));
                }
            }
        }
    }
}

/// Halving a tree of four billion things takes 32 steps, so no more nodes than this are ever waiting.
const DEEPEST: usize = 64;

/// Nodes still to look at. Halving a tree of four billion things takes 32 steps, so this never fills up.
struct Waiting {
    nodes: [u32; DEEPEST],
    count: usize,
}

impl Waiting {
    fn start(tree: &Tree) -> Self {
        Self { nodes: [0; DEEPEST], count: usize::from(!tree.nodes.is_empty()) }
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
