//! What somebody wants when they start the program.

use std::path::PathBuf;

pub const USE: &str = "\
Without any words it opens a window.
--keep [FILE]       go on with the world that was there last time, and keep it. Without a file it is where this computer keeps such things
--assets DIR        take models and recordings from this folder
--page FILE.html    take the game's page from this file, and again whenever it is saved
--query debug=1     what a browser has after the ? of its address, for the scripts of the page
--silent            play no sound
--behind            open the window behind all others, and leave the mouse alone. For tools
--shot FILE.png     play without a window, and write a picture of the end
--frames N          so many ticks, with a picture for each. 120 if only a picture is asked for
--size 1280x720     how large those pictures are
--quick             draw them with the shaders for slow graphics cards
--hold KeyW,ShiftLeft   keys that are down all the time, for --shot
--ask 'camera at 0 2 6 to 0 1 0'   what a button of the page would say, for --shot. Can be there more than once";

/// Pictures larger than this are a mistake.
const MOST: u32 = 8192;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wish {
    pub help: bool,
    /// Keep the world, and in which file if they said so.
    pub keep: Option<Option<PathBuf>>,
    pub assets: Option<PathBuf>,
    pub page: Option<PathBuf>,
    pub query: String,
    pub silent: bool,
    pub behind: bool,
    pub shot: Option<PathBuf>,
    pub frames: Option<u32>,
    pub size: Option<(u32, u32)>,
    pub quick: bool,
    pub hold: Vec<String>,
    pub ask: Vec<String>,
}

impl Wish {
    pub fn read(words: &[String]) -> Result<Self, String> {
        let mut wish = Self::default();
        let mut words = words.iter().map(String::as_str).peekable();
        while let Some(word) = words.next() {
            let own = |what: &str| format!("{word} needs {what} after it");
            let mut next = |what: &str| {
                words.next_if(|next| !next.starts_with("--")).map(str::to_owned).ok_or_else(|| own(what))
            };
            match word {
                "--help" | "-h" => wish.help = true,
                "--keep" => wish.keep = Some(next("a file").ok().map(PathBuf::from)),
                "--assets" => wish.assets = Some(next("a folder")?.into()),
                "--page" => wish.page = Some(next("a file, such as page.html")?.into()),
                "--query" => wish.query = next("words, such as debug=1")?,
                "--silent" => wish.silent = true,
                "--behind" => wish.behind = true,
                "--shot" => wish.shot = Some(next("a file, such as a.png")?.into()),
                "--frames" => {
                    let count = next("a number")?;
                    let count = count.parse().ok().filter(|count| *count > 0);
                    wish.frames = Some(count.ok_or("--frames is a number from 1, such as 120")?);
                }
                "--size" => {
                    let size = next("a size, such as 1280x720")?;
                    let size =
                        size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
                    let size = size.filter(|(w, h)| (1..=MOST).contains(w) && (1..=MOST).contains(h));
                    wish.size = Some(size.ok_or("--size is a width and a height, such as 1280x720")?);
                }
                "--quick" => wish.quick = true,
                "--hold" => wish.hold = next("keys, such as KeyW")?.split(',').map(str::to_owned).collect(),
                "--ask" => wish.ask.push(next("words")?),
                _ => return Err(format!("nobody knows {word}. There is:\n{USE}")),
            }
        }
        let without = wish.shot.is_some() || wish.frames.is_some();
        if without && (wish.page.is_some() || !wish.query.is_empty() || wish.silent || wish.behind) {
            return Err(
                "--page, --query, --silent and --behind are for the window. A picture without one has no page and no sound. \
                        Leave them out, or leave out --shot and --frames"
                    .to_owned(),
            );
        }
        let alone = wish.size.is_some() || wish.quick || !wish.hold.is_empty() || !wish.ask.is_empty();
        if alone && !without && !wish.help {
            return Err("--size, --quick, --hold and --ask are for pictures. Add --shot a.png".to_owned());
        }
        Ok(wish)
    }
}

#[test]
fn words_are_understood_or_explained() {
    let read = |text: &str| Wish::read(&text.split_whitespace().map(str::to_owned).collect::<Vec<_>>());
    let wish = read("--shot a.png --frames 12 --size 640x360 --hold KeyW,KeyD --ask menu --keep").unwrap();
    assert_eq!((wish.shot, wish.frames, wish.size), (Some("a.png".into()), Some(12), Some((640, 360))));
    assert_eq!((wish.hold.len(), wish.ask, wish.keep), (2, vec!["menu".to_owned()], Some(None)));
    assert_eq!(read("--keep b.world").unwrap().keep, Some(Some("b.world".into())));
    let wish = read("--page a.html --query debug=1 --silent --behind").unwrap();
    assert_eq!((wish.page, wish.query), (Some("a.html".into()), "debug=1".to_owned()));
    assert!(wish.silent && wish.behind);
    assert_eq!(read("").unwrap(), Wish::default());
    for (wrong, says) in [
        ("--shot", "a.png"),
        ("--shot --frames 3", "a.png"),
        ("--frames 0 --shot a.png", "from 1"),
        ("--size 0x9 --shot a.png", "1280x720"),
        ("--size 640x360", "Add --shot"),
        ("--page", "page.html"),
        ("--shot a.png --page a.html", "has no page and no sound"),
        ("--shoot", "There is"),
    ] {
        let said = read(wrong).unwrap_err();
        assert!(said.contains(says), "{wrong}: {said}");
    }
}
