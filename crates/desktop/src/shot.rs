//! Plays without a window, for tests and tools. The clock is the game's own, so the same words give the same game.

use crate::{
    AssetStore, NoopUi, SilentAudio, clock, folders,
    inside::World,
    player::{Drawn, Player},
    settings::Settings,
    wish::Wish,
};
use das_client::{Page, View};
use das_game::seconds_per_tick;
use das_render::{Detail, Gpu, Picture, Renderer, Scene, Sheet, wait};
use das_server::Rules;
use std::{path::Path, sync::mpsc::channel};

/// Ticks in which the world has to let the player in.
const PATIENCE: u32 = 1200;
/// Pictures in a row that lack nothing, until light and eyes have settled too, and the seconds that it may take.
const SETTLES: u32 = 16;
const MOST_SECONDS: f64 = 300.0;

struct Table {
    renderer: Renderer,
    sheet: Sheet,
}

impl Table {
    /// Draws one, waits until the card is done with it, and returns the milliseconds.
    fn draw<V: View>(&mut self, player: &mut Player<V>, scene: &mut Scene) -> Result<f64, String> {
        let start = clock();
        self.renderer.draw(scene, &self.sheet.view);
        self.renderer.wait_for_card()?;
        let took = (clock() - start) * 1000.0;
        player.after_picture(&mut self.renderer, scene, Drawn { start, period: took, work: took });
        Ok(took)
    }

    /// The world stands still until nothing is missing in the picture, however long that takes.
    fn settle<V: View>(&mut self, player: &mut Player<V>, now: f64) -> Result<(), String> {
        let (start, mut calm) = (clock(), 0);
        while calm < SETTLES {
            if clock() - start > MOST_SECONDS {
                return Err(format!("after {MOST_SECONDS} seconds there are still models or sounds missing"));
            }
            let mut scene = player.think(now).ok_or("the player was thrown out of the world")?;
            self.draw(player, &mut scene)?;
            calm = if player.has_everything() && player.has_all_sounds() { calm + 1 } else { 0 };
        }
        Ok(())
    }
}

pub fn play<V: View, R: Rules<Game = V::Game>>(
    name: &str,
    wish: &Wish,
    store: &AssetStore,
) -> Result<(), String> {
    play_with::<V, R>(name, wish, store, &folders::pipelines(name)?)
}

fn play_with<V: View, R: Rules<Game = V::Game>>(
    name: &str,
    wish: &Wish,
    store: &AssetStore,
    pipelines: &Path,
) -> Result<(), String> {
    let (width, height) = wish.size.unwrap_or((1280, 720));
    let detail = if wish.quick { Detail::Quick } else { Detail::Full };
    let mut gpu = wait(Gpu::without_screen())?;
    gpu.keep_pipelines(pipelines);
    let card = gpu.device.adapter_info().name;
    let renderer = Renderer::with_detail(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, width, height, detail);
    let shaders = clock();
    let mut table = Table { sheet: renderer.sheet(), renderer };

    let keep = wish.keep.as_ref().map(|file| folders::world(name, file.as_deref())).transpose()?;
    let (door, arrivals) = channel();
    let mut world = World::<R>::open(keep.as_ref(), arrivals)?;
    // Nobody's settings, so that every computer gets the same.
    let mut player = Player::<V>::begin(
        store,
        Settings::default(),
        Page::default(),
        Box::new(NoopUi),
        Box::new(SilentAudio),
        door,
    )?;
    player.resize(width, height, 1.0);
    player.furnish(&mut table.renderer);
    player.session.key = [1; 16];
    player.connect();

    let tick = f64::from(seconds_per_tick::<R::Game>());
    let mut now = 0.0;
    let mut next = |player: &mut Player<V>| {
        now += tick;
        world.step();
        player.hear(now);
        (now, player.think(now))
    };
    let mut waited = 0;
    let mut now = loop {
        let (now, scene) = next(&mut player);
        if scene.is_some() {
            break now;
        }
        waited += 1;
        if waited == PATIENCE {
            let why = player.session.refused.clone();
            return Err(why.unwrap_or("the world does not let the player in".to_owned()));
        }
    };
    let loading = clock();
    table.settle(&mut player, now)?;
    let loading = clock() - loading;

    player.plays(true, true);
    wish.hold.iter().for_each(|key| player.controls.push(key, 1.0));
    wish.ask.iter().for_each(|words| _ = player.command(words));
    let frames = wish.frames.unwrap_or(120);
    let mut times = Vec::new();
    for _ in 0..frames {
        let scene;
        (now, scene) = next(&mut player);
        let mut scene = scene.ok_or("the player was thrown out of the world")?;
        times.push(table.draw(&mut player, &mut scene)?);
    }
    table.settle(&mut player, now)?;

    let [all, lost] = player.count_packs();
    println!("{width}x{height} on {card}");
    println!(
        "{} of {all} files of models are there. Shaders took {shaders:.1} s and loading {loading:.1} s",
        all - lost
    );
    println!("{frames} pictures: {}", summary(&mut times));
    let seen = table.renderer.read(&table.sheet)?;
    if let Some(file) = &wish.shot {
        let folder = file.parent().filter(|folder| !folder.as_os_str().is_empty());
        let write = || {
            folder.map_or(Ok(()), std::fs::create_dir_all)?;
            std::fs::write(file, seen.to_png())
        };
        write().map_err(|error| {
            format!("cannot write {} ({error}). Is the folder writable, and is there room?", file.display())
        })?;
        println!("{} is there", file.display());
    }
    table.renderer.gpu().save_pipelines().unwrap_or_else(|problem| eprintln!("PROBLEM: {problem}"));
    let problems = std::mem::take(&mut player.problems);
    drop(player);
    world.finish()?;
    look(&seen)?;
    if problems.is_empty() { Ok(()) } else { Err(problems.join("\nFAILED: ")) }
}

/// Sorts them.
fn summary(times: &mut [f64]) -> String {
    times.sort_by(f64::total_cmp);
    let at = |part: f64| times[((times.len() - 1) as f64 * part) as usize];
    format!(
        "usually {:.1} ms, 95 of 100 at most {:.1} ms, slowest {:.1} ms, with the graphics card's work",
        at(0.5),
        at(0.95),
        at(1.0)
    )
}

/// Says how bright a picture is, and fails if there is nothing in it.
fn look(picture: &Picture) -> Result<(), String> {
    let light =
        picture.pixels.as_chunks::<4>().0.iter().map(|[red, green, blue, _]| {
            (u32::from(*red) * 2 + u32::from(*green) * 5 + u32::from(*blue)) / 8
        });
    let (mut counts, mut sum) = ([0_u32; 256], 0_u64);
    for light in light {
        counts[light as usize] += 1;
        sum += u64::from(light);
    }
    let pixels: u32 = counts.iter().sum();
    let shades = counts.iter().filter(|count| **count > 0).count();
    let most = counts.iter().max().copied().unwrap_or_default();
    println!("{shades} of 256 shades, {:.1} on average", sum as f64 / f64::from(pixels.max(1)));
    // A sky at night has few of them, but never only one.
    if shades < 8 || f64::from(most) > f64::from(pixels) * 0.999 {
        return Err(
            "the picture is empty. Is the camera in a wall? Try --ask 'camera at 0 2 6 to 0 1 0'".to_owned()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::{Stroll, WalkRules};

    #[test]
    fn an_empty_picture_is_noticed() {
        let mut picture = Picture { width: 64, height: 64, pixels: [0, 0, 0, 255].repeat(64 * 64) };
        assert!(look(&picture).unwrap_err().contains("empty"));
        for (i, pixel) in picture.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            *pixel = [i as u8, (i / 64) as u8, 9, 255];
        }
        assert_eq!(look(&picture), Ok(()));
        assert_eq!(summary(&mut [3.0, 1.0, 2.0]).split(',').next(), Some("usually 2.0 ms"));
    }

    /// The whole way: a world, a player in it, what they do, and what they see.
    #[test]
    fn a_game_is_played_without_a_window() {
        let folder = std::env::temp_dir().join(format!("das_desktop-shot-{}", std::process::id()));
        let picture = |name: &str, more: &[&str]| {
            let file = folder.join(name);
            let path = file.to_string_lossy();
            let words = [&["--shot", &*path, "--size", "96x64", "--quick", "--frames", "12"], more].concat();
            let wish = Wish::read(&words.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>()).unwrap();
            let store = AssetStore::find("nothing", None).unwrap();
            play_with::<Stroll, WalkRules>("nothing", &wish, &store, &folder).unwrap();
            std::fs::read(&file).unwrap()
        };
        let stands = picture("stands.png", &[]);
        assert!(stands.starts_with(b"\x89PNG"));
        let walks = picture("walks.png", &["--hold", "KeyW", "--ask", "keep hints=1"]);
        assert_ne!(walks, stands, "whoever walks sees something else");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
