//! What changed since the last check that passed, whether it was committed or not. A commit proves nothing: whoever commits
//! as they go would otherwise have less and less tested.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    process::Command,
};

/// What every file was like when a check passed. Whoever deletes it only gets more tested.
const PASSED: &str = "target/passed.txt";

/// Every file of the project, with a number that changes when the file does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State(BTreeMap<String, u64>);

impl State {
    /// How the files are now, without those that git ignores.
    pub fn now(root: &Path) -> Self {
        let listed = git(root, &["ls-files", "-z", "--cached", "--others", "--exclude-standard"]);
        let listed = listed.unwrap_or_default();
        let files = listed.split('\0').filter(|name| !name.is_empty()).filter_map(|name| {
            let mut sum = DefaultHasher::new();
            // One that is listed but gone has no number, so it differs from when it was there.
            fs::read(root.join(name)).ok()?.hash(&mut sum);
            Some((name.to_owned(), sum.finish()))
        });
        Self(files.collect())
    }

    /// Remembers it as one that passed.
    pub fn passed(&self, root: &Path) {
        let lines: String = self.0.iter().map(|(name, sum)| format!("{sum:016x} {name}\n")).collect();
        let file = root.join(PASSED);
        let folder = file.parent().map_or(Ok(()), fs::create_dir_all);
        if let Err(error) = folder.and_then(|()| fs::write(&file, lines)) {
            println!(
                "        cannot write {PASSED}: {error}. The next quick check will test more than it has to"
            );
        }
    }

    fn last(root: &Path) -> Option<Self> {
        let text = fs::read_to_string(root.join(PASSED)).ok()?;
        let line = |line: &str| {
            let (sum, name) = line.split_once(' ')?;
            Some((name.to_owned(), u64::from_str_radix(sum, 16).ok()?))
        };
        text.lines().map(line).collect::<Option<_>>().map(Self)
    }

    /// The files that came, went or changed, and since when.
    pub fn changed(&self, root: &Path) -> (BTreeSet<String>, String) {
        if let Some(before) = Self::last(root) {
            let names = before.0.keys().chain(self.0.keys());
            let changed = names.filter(|name| before.0.get(*name) != self.0.get(*name)).cloned();
            return (changed.collect(), "since the last check that passed".to_owned());
        }
        let Some(base) = base(root) else {
            return (
                self.0.keys().cloned().collect(),
                "in all, because there is no main to compare with".to_owned(),
            );
        };
        let tracked = git(root, &["diff", "--name-only", "--no-renames", "-z", &base]).unwrap_or_default();
        let new = git(root, &["ls-files", "-z", "--others", "--exclude-standard"]).unwrap_or_default();
        let names = tracked.split('\0').chain(new.split('\0'));
        let names = names.filter(|name| !name.is_empty()).map(str::to_owned).collect();
        (names, "since main, because no check has passed here yet".to_owned())
    }
}

/// The last commit that this work shares with the main branch, as far as this computer knows.
pub fn base(root: &Path) -> Option<String> {
    let shared = |main| git(root, &["merge-base", "HEAD", main]);
    let base = shared("refs/remotes/origin/main").or_else(|| shared("refs/heads/main"))?;
    Some(base.trim().to_owned())
}

/// What git says, or nothing if it has nothing to say to that.
pub fn git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).current_dir(root).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_commit_hides_nothing_that_was_not_checked() {
        let root = std::env::temp_dir().join(format!("das-since-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let run = |args: &[&str]| {
            let who =
                ["-c", "user.name=test", "-c", "user.email=test@example.org", "-c", "commit.gpgsign=false"];
            git(&root, &[&who, args].concat()).unwrap_or_else(|| panic!("git {args:?} failed"));
        };
        let write = |name: &str, text: &str| fs::write(root.join(name), text).unwrap();
        let commit = || {
            run(&["add", "-A"]);
            run(&["commit", "-q", "-m", "more"]);
        };
        let changed = || {
            let (names, since) = State::now(&root).changed(&root);
            (names.into_iter().collect::<Vec<_>>().join(" "), since)
        };
        run(&["init", "-q", "-b", "main"]);
        write(".gitignore", "/target\n");
        ["a", "b", "c d"].iter().for_each(|name| write(name, "1"));
        assert!(changed().1.contains("no main"), "nothing is committed, so all of it counts");
        commit();
        run(&["checkout", "-q", "-b", "work"]);
        assert_eq!(changed().0, "");

        // Committed, only staged, and not known to git at all.
        write("a", "2");
        commit();
        write("c d", "2");
        run(&["add", "-A"]);
        write("new", "1");
        let (names, since) = changed();
        assert_eq!(names, "a c d new");
        assert!(since.contains("since main"), "{since}");

        // After a check that passed, only what is done to the files counts, and not what is done with git.
        State::now(&root).passed(&root);
        assert_eq!(changed().0, "");
        commit();
        assert_eq!(changed().0, "");
        write("b", "2");
        fs::remove_file(root.join("a")).unwrap();
        commit();
        let (names, since) = changed();
        assert_eq!(names, "a b");
        assert!(since.contains("passed"), "{since}");
        // Back to how it was when the check passed.
        write("a", "2");
        write("b", "1");
        assert_eq!(changed().0, "");
        // A list that was cut off is not believed.
        fs::write(root.join(PASSED), "12 a\nnonsense").unwrap();
        assert!(changed().1.contains("since main"));
        fs::remove_dir_all(&root).unwrap();
    }
}
