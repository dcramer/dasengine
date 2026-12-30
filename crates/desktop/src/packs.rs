//! Files of imported models, which arrive from the disk while the game is already running. Other threads read and unpack them,
//! and this one hands them to the graphics card, a little after each picture.

use crate::{
    AssetStore,
    assets::{Lost, cut, unpack},
    clock,
    queue::Queue,
};
use das_client::{
    allowance::{Allowance, Urgent},
    batches::{Batch, Wish, batches},
};
use das_render::{Card, Finer, Pack, SkinNumber};
use std::{
    collections::BTreeSet,
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{Receiver, SyncSender, sync_channel},
    },
};

/// Threads that read. More only wait for the same disk.
const READERS: usize = 2;
/// Parts of files that may wait in memory. Then the readers wait too.
const MOST_WAITING: usize = 64;
/// About as much as one part of a file has.
const PART: usize = 1 << 20;
/// So many batches of finer parts are read at the same time. A few more than readers, so that none of those has to wait.
const AT_ONCE: usize = 4;

enum Load {
    /// All of a file, from its beginning.
    Whole(usize, PathBuf),
    /// Finer parts, out of the second file.
    Cut(Batch, PathBuf),
}

enum Arrival {
    Part(usize, Vec<u8>),
    End(usize, Result<(), String>),
    Cut(Batch, Result<Vec<Vec<u8>>, Lost>),
}

fn read(load: Load, to: &SyncSender<Arrival>) {
    // If nobody takes it, the game is over.
    let _ = match load {
        Load::Whole(file, path) => {
            let done = unpack(&path, |part| to.send(Arrival::Part(file, part)).is_ok());
            to.send(Arrival::End(file, done))
        }
        Load::Cut(batch, path) => {
            let parts = cut(&path, &batch);
            to.send(Arrival::Cut(batch, parts))
        }
    };
}

/// All files of imported models of a game.
pub struct Packs {
    store: AssetStore,
    all: Vec<(String, Pack)>,
    readers: Arc<Queue<Load>>,
    from: Receiver<Arrival>,
    /// Files that have not come to their end, and those that never will.
    reading: usize,
    broken: BTreeSet<usize>,
    /// Files whose finer parts are not there.
    gone: BTreeSet<usize>,
    /// How many batches of finer parts are on their way.
    asking: usize,
}

impl Packs {
    /// Starts to read them. What is missing is added to `problems`, and its shapes never come.
    pub fn load(store: &AssetStore, all: Vec<(String, Pack)>, problems: &mut Vec<String>) -> Self {
        let (to, from) = sync_channel(MOST_WAITING);
        let readers = Queue::start("reads models", READERS, move |load| read(load, &to));
        let mut packs = Self {
            store: store.clone(),
            all,
            readers,
            from,
            reading: 0,
            broken: BTreeSet::new(),
            gone: BTreeSet::new(),
            asking: 0,
        };
        for (file, (name, _)) in packs.all.iter().enumerate() {
            match store.path(&format!("{name}.pack")) {
                Ok(path) => {
                    packs.reading += 1;
                    packs.readers.push(Urgent::Better, Load::Whole(file, path));
                }
                Err(problem) => {
                    packs.broken.insert(file);
                    problems.push(problem);
                }
            }
        }
        packs
    }

    /// Whether all that is needed now has arrived and is on the graphics card, except for what never will.
    pub fn are_there(&self) -> bool {
        let there =
            |(file, (_, pack)): (usize, &(String, Pack))| self.broken.contains(&file) || !pack.has_waiting();
        self.reading == 0 && self.asking == 0 && self.all.iter().enumerate().all(there)
    }

    /// How many files there are, and how many of them never came.
    pub fn count(&self) -> [usize; 2] {
        [self.all.len(), self.broken.len()]
    }

    fn arrive(&mut self, arrival: Arrival, problems: &mut Vec<String>) {
        match arrival {
            Arrival::Part(file, bytes) => {
                let (name, pack) = &self.all[file];
                if !self.broken.contains(&file)
                    && let Err(problem) = pack.more(&bytes)
                {
                    self.broken.insert(file);
                    problems.push(format!("{name}.pack: {problem}. Make it again with: cargo das import"));
                }
            }
            Arrival::End(file, done) => {
                self.reading -= 1;
                let (name, pack) = &self.all[file];
                let whole = || {
                    let short = format!("{name}.pack ended too early. Make it again with: cargo das import");
                    if pack.is_whole() { Ok(()) } else { Err(short) }
                };
                // What was broken before has been said.
                if !self.broken.contains(&file)
                    && let Err(problem) = done.and_then(|()| whole())
                {
                    self.broken.insert(file);
                    problems.push(problem);
                }
            }
            Arrival::Cut(batch, parts) => {
                self.asking -= 1;
                let Some(file) = batch.0.first().map(|wish| wish.file) else { return };
                let (name, pack) = &self.all[file];
                let brought = parts.and_then(|parts| {
                    let mut pieces = batch.0.iter().zip(parts);
                    pieces.try_for_each(|(wish, part)| pack.brought(wish.piece, &part)).map_err(Lost::Broken)
                });
                // Others of the same file may be under way, and once is enough to say it.
                if let Err(lost) = brought
                    && self.gone.insert(file)
                {
                    let why = match lost {
                        Lost::Gone => {
                            "The file with them has to lie beside it, and both have to be from the same build"
                                .to_owned()
                        }
                        Lost::Broken(why) => why,
                    };
                    problems.push(format!("the finer models in {name}.pack cannot be read. {why}"));
                }
            }
        }
    }

    /// Hands parts to the graphics card after a picture, as many as are allowed, so that a large file never holds one up. Reads
    /// what is missing for the next ones. `skins` are those that should be finer: see [`das_render::Renderer::wanted_skins`].
    /// Returns whether some of them got sharper, so that more of that may follow.
    pub fn take_some(
        &mut self,
        card: &mut impl Card,
        skins: &[((SkinNumber, bool), usize)],
        allowance: &mut Allowance,
        problems: &mut Vec<String>,
    ) -> bool {
        allowance.next_kind();
        while allowance.allows(clock() * 1000.0, 0) {
            let Ok(arrival) = self.from.try_recv() else { break };
            self.arrive(arrival, problems);
        }
        allowance.next_kind();
        self.give(card, skins, allowance).unwrap_or_else(|problem| {
            problems.push(problem);
            false
        })
    }

    fn give(
        &mut self,
        card: &mut impl Card,
        skins: &[((SkinNumber, bool), usize)],
        allowance: &mut Allowance,
    ) -> Result<bool, String> {
        for (_, pack) in self.all.iter().filter(|(_, pack)| pack.has_waiting()) {
            while allowance.allows(clock() * 1000.0, PART) && pack.take_one(card)? {}
        }
        // Then the finest sizes of what is near, and most of all of what looks worst. Shapes come before them.
        let shapes = self.all.iter().enumerate();
        let shapes =
            shapes.flat_map(|(file, (_, pack))| pack.wished().into_iter().map(move |one| (file, one)));
        let mut wishes: Vec<(usize, usize)> = shapes.collect();
        let (mut sharper, mut may) = (false, true);
        for &(material, there) in skins {
            for (file, (_, pack)) in self.all.iter().enumerate() {
                match pack.finer(card, material, there) {
                    Finer::No => continue,
                    Finer::Comes => {}
                    Finer::Lies(piece) => wishes.push((file, piece)),
                    Finer::Here => {
                        may = may && allowance.allows(clock() * 1000.0, PART);
                        sharper = true;
                        if may {
                            pack.sharpen(card, material, there)?;
                        }
                    }
                }
                break;
            }
        }
        self.ask_for(&wishes);
        Ok(sharper)
    }

    /// Reads some of these pieces, each with the number of its file. The first are the most urgent.
    fn ask_for(&mut self, wishes: &[(usize, usize)]) {
        let free = AT_ONCE.saturating_sub(self.asking);
        if free == 0 {
            return;
        }
        let wishes = wishes.iter().filter(|(file, _)| !self.gone.contains(file));
        let wishes = wishes.filter_map(|&(file, piece)| {
            let (_, das_asset::Piece { at, length, .. }) = self.all[file].1.piece(piece)?;
            Some(Wish { file, piece, at, length })
        });
        #[cfg(fault = "finer_models_never_come")]
        let wishes = wishes.filter(|_| false);
        for batch in batches(wishes.collect(), free) {
            let Wish { file, piece, .. } = batch.0[0];
            let (name, pack) = &self.all[file];
            let Some((sum, _)) = pack.piece(piece) else { continue };
            batch.0.iter().for_each(|wish| pack.fetches(wish.piece));
            self.asking += 1;
            // Somebody stands before it already, while whole files are for later.
            self.readers.push(Urgent::Now, Load::Cut(batch, self.store.later(name, sum)));
        }
    }
}

impl Drop for Packs {
    fn drop(&mut self) {
        self.readers.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_asset::{Contents, Outline, POINT_BYTES, Packed, Part, apart, write};
    use das_math::Vec3;
    use das_render::NoCard;
    use std::{fs, io::Write, path::Path, time::Duration};

    fn squeeze(bytes: &[u8]) -> Vec<u8> {
        let mut out = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        out.write_all(bytes).unwrap();
        out.finish().unwrap()
    }

    /// A statue with three levels, of which the finest is large.
    fn statue() -> Vec<u8> {
        let level = |triangles: usize| Packed {
            points: vec![0; POINT_BYTES * 3],
            order: [0, 1, 2].repeat(triangles),
            ..Packed::default()
        };
        let one = Vec3::new(1.0, 1.0, 1.0);
        let outline =
            Outline { name: "statue".to_owned(), low: -one, high: one, errors: vec![0.0, 0.002, 0.01] };
        write(&[
            Part::Contents(Contents { skins: Vec::new(), shapes: vec![outline] }),
            Part::Level { shape: 0, level: 2, mesh: level(800) },
            Part::Level { shape: 0, level: 1, mesh: level(2_500) },
            Part::Level { shape: 0, level: 0, mesh: level(50_000) },
        ])
    }

    fn folder(name: &str) -> (PathBuf, AssetStore) {
        let folder = std::env::temp_dir().join(format!("das_desktop-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let store = AssetStore::find("nothing", Some(&folder)).unwrap();
        (folder, store)
    }

    /// Goes on until all is there that is needed from so far away.
    fn settle(packs: &mut Packs, pack: &Pack, far: f32, card: &mut NoCard, problems: &mut Vec<String>) {
        for _ in 0..2000 {
            pack.mesh("statue", far);
            let now = clock() * 1000.0;
            packs.take_some(card, &[], &mut Allowance::after_picture(now, now, 16.0, true), problems);
            if packs.are_there() && pack.wished().is_empty() {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("it never came: {problems:?}");
    }

    fn level(pack: &Pack, far: f32) -> u32 {
        pack.mesh("statue", far).unwrap().0
    }

    /// As it lies in the project: one file with everything.
    #[test]
    fn a_whole_file_comes_from_the_disk() {
        let (folder, store) = folder("whole");
        fs::write(folder.join("art.pack"), squeeze(&statue())).unwrap();
        let (pack, mut card, mut problems) = (Pack::default(), NoCard::default(), Vec::new());
        let mut packs = Packs::load(&store, vec![("art".to_owned(), pack.clone())], &mut problems);
        assert!(!packs.are_there());
        settle(&mut packs, &pack, 0.1, &mut card, &mut problems);
        assert!(pack.is_whole() && level(&pack, 0.1) != level(&pack, 100.0));
        assert_eq!((problems, pack.lies_later()), (Vec::<String>::new(), 0));
        fs::remove_dir_all(folder).unwrap();
    }

    fn write_apart(folder: &Path) -> PathBuf {
        let (first, later, sum) = apart(&statue(), squeeze).unwrap();
        fs::write(folder.join("art.pack"), squeeze(&first)).unwrap();
        let path = folder.join(format!("art.{sum:016x}.later"));
        fs::write(&path, later).unwrap();
        path
    }

    /// As it lies in a release: what is only seen from near is in a second file.
    #[test]
    fn finer_parts_are_read_when_somebody_comes_near() {
        let (folder, store) = folder("apart");
        write_apart(&folder);
        let (pack, mut card, mut problems) = (Pack::default(), NoCard::default(), Vec::new());
        let mut packs = Packs::load(&store, vec![("art".to_owned(), pack.clone())], &mut problems);
        settle(&mut packs, &pack, 100.0, &mut card, &mut problems);
        assert!(pack.lies_later() > 0);
        let far = level(&pack, 100.0);
        settle(&mut packs, &pack, 0.1, &mut card, &mut problems);
        assert_ne!(level(&pack, 0.1), far, "the finest level is there");
        assert_eq!(problems, Vec::<String>::new());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn whoever_misses_a_file_hears_it_once_and_plays_on() {
        let (folder, store) = folder("missing");
        fs::remove_file(write_apart(&folder)).unwrap();
        fs::write(folder.join("half.pack"), squeeze(&statue()[..5000])).unwrap();
        fs::write(folder.join("noise.pack"), "this is no pack").unwrap();
        let packs = ["art", "half", "noise", "nowhere"].map(|name| (name.to_owned(), Pack::default()));
        let (pack, mut card, mut problems) = (packs[0].1.clone(), NoCard::default(), Vec::new());
        let mut packs = Packs::load(&store, packs.to_vec(), &mut problems);
        settle(&mut packs, &pack, 100.0, &mut card, &mut problems);
        assert_eq!(packs.count(), [4, 3]);
        for _ in 0..200 {
            pack.mesh("statue", 0.1);
            packs.take_some(
                &mut card,
                &[],
                &mut Allowance::after_picture(0.0, 0.0, 16.0, true),
                &mut problems,
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(pack.mesh("statue", 0.1).is_some(), "the coarse level stays");
        let says = |what: &str| problems.iter().filter(|problem| problem.contains(what)).count();
        let said = [
            "there is no nowhere.pack",
            "half.pack ended too early",
            "noise.pack",
            "finer models in art.pack",
        ];
        assert_eq!((said.map(says), problems.len()), ([1; 4], 4), "{problems:?}");
        fs::remove_dir_all(folder).unwrap();
    }
}
