//! What a server remembers about people from one world to the next: how good they are. A world ends, and this stays.
//!
//! Nothing else is in it, and nobody can tell from it who somebody is. Whoever has not come for two years is forgotten.

use crate::explain;
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// "dasp".
const MARK: i32 = 0x6461_7370;
const TABLE: &str =
    "create table if not exists people (account integer primary key, guess real, unsure real, day integer)";
/// Days until somebody who does not come is forgotten.
const REMEMBERS: i64 = 730;

/// A guess, and how unsure it is.
pub type Known = [f32; 2];

/// Two servers may have the same file open, as in the moment of an update.
pub struct People(Mutex<Connection>);

fn today() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| (since.as_secs() / 86_400) as i64)
}

impl People {
    /// Without a file it remembers until the server ends.
    pub fn open(path: Option<&Path>) -> Result<Self, String> {
        let name = path.map_or("memory".to_owned(), |path| path.display().to_string());
        let problem = |what: String| format!("cannot remember people in {name}: {what}");
        if let Some(folder) = path.and_then(Path::parent) {
            std::fs::create_dir_all(folder).map_err(|error| problem(error.to_string()))?;
        }
        let base = path.map_or_else(Connection::open_in_memory, Connection::open);
        let base = base.map_err(|error| problem(explain(&error)))?;
        let prepare = || -> rusqlite::Result<i32> {
            base.busy_timeout(Duration::from_secs(5))?;
            let mark = base.pragma_query_value(None, "application_id", |row| row.get(0))?;
            let tables: i64 = base.query_row("select count(*) from sqlite_master", [], |row| row.get(0))?;
            if mark == 0 && tables == 0 {
                base.pragma_update(None, "application_id", MARK)?;
                return Ok(MARK);
            }
            Ok(mark)
        };
        if prepare().map_err(|error| problem(explain(&error)))? != MARK {
            return Err(problem("it is something else. Give another name to --people".to_owned()));
        }
        let start = || {
            base.pragma_update(None, "journal_mode", "wal")?;
            base.pragma_update(None, "synchronous", "normal")?;
            // What is deleted is written over.
            base.pragma_update(None, "secure_delete", "on")?;
            base.execute(TABLE, [])?;
            base.execute("delete from people where day < ?1", [today() - REMEMBERS])
        };
        start().map_err(|error| problem(explain(&error)))?;
        Ok(Self(Mutex::new(base)))
    }

    fn base(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn of(&self, account: u64) -> Option<Known> {
        let base = self.base();
        let row = base.query_row(
            "select guess, unsure from people where account = ?1",
            [account.cast_signed()],
            |row| Ok([row.get(0)?, row.get(1)?]),
        );
        row.optional().ok().flatten().filter(|known: &Known| known.iter().all(|number| number.is_finite()))
    }

    /// All of them or none.
    pub fn learn(&self, all: &[(u64, Known)]) -> Result<(), String> {
        let mut base = self.base();
        let mut write = || {
            let all_at_once = base.transaction()?;
            for (account, [guess, unsure]) in all {
                all_at_once.execute(
                    "insert or replace into people values (?1, ?2, ?3, ?4)",
                    params![account.cast_signed(), guess, unsure, today()],
                )?;
            }
            all_at_once.commit()
        };
        write().map_err(|error| format!("cannot remember how good people are: {}", explain(&error)))
    }

    /// Gone from the disk when this returns.
    pub fn forget(&self, account: u64) -> Result<(), String> {
        let base = self.base();
        let clear = || {
            #[cfg(not(fault = "a_deleted_account_stays_known"))]
            base.execute("delete from people where account = ?1", [account.cast_signed()])?;
            // The journal still has older pages. This writes them out and empties it.
            base.query_row("pragma wal_checkpoint(truncate)", [], |_| Ok(()))
        };
        clear().map_err(|error| format!("cannot forget somebody: {}", explain(&error)))
    }
}
