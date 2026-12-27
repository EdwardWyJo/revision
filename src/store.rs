//! Keeps the student's progress as one JSON file in `data`.

pub use crate::state::*;
use chrono::{Local, NaiveDate};
use std::fs;
use std::path::{Path, PathBuf};

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// The saved state and where it lives.
pub struct Store {
    pub state: State,
    pub dir: PathBuf,
    /// Something the student should know about loading or saving.
    pub notice: Option<String>,
    writable: bool,
    _lock: Option<fs::File>,
}

/// `data` inside the Revision folder, wherever that has been put.
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("REVISION_DATA_DIR") {
        return d.into();
    }
    root().join("data")
}

/// Where the exam boards' own formula booklets are kept.
pub fn booklets_dir() -> PathBuf {
    root().join("booklets")
}

fn root() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let beside = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    let root = exe.ancestors().skip(1).take(4).find(|d| d.join("Cargo.toml").is_file()).map(Path::to_path_buf);
    root.unwrap_or(beside)
}

impl Store {
    pub fn open(dir: PathBuf) -> Store {
        let mut s = Store { state: State::default(), dir, notice: None, writable: true, _lock: None };
        if let Err(e) = fs::create_dir_all(s.dir.join("backups")) {
            s.writable = false;
            s.notice = Some(format!("Progress can’t be saved in {}: {e}", s.dir.display()));
            return s;
        }
        if let Ok(f) = fs::File::create(s.dir.join(".lock")) {
            if matches!(f.try_lock(), Err(fs::TryLockError::WouldBlock)) {
                s.writable = false;
                s.notice = Some("Revision is already open in another window. Nothing you do in this one will be saved.".into());
            }
            s._lock = Some(f);
        }
        let file = s.file();
        match fs::read_to_string(&file) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(st) => s.state = st,
                Err(e) => s.recover(&format!("{e}")),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                s.writable = false;
                s.notice = Some(format!("Your progress file can’t be read, so nothing will be saved: {e}"));
            }
        }
        s
    }

    fn file(&self) -> PathBuf {
        self.dir.join("progress.json")
    }

    fn backups(&self) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = fs::read_dir(self.dir.join("backups"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        v.sort();
        v
    }

    /// Sets a damaged file aside, never deleting it, and uses the newest good backup.
    fn recover(&mut self, why: &str) {
        if !self.writable {
            return;
        }
        let aside = self.dir.join(format!("damaged-{}.json", Local::now().format("%Y%m%d-%H%M%S")));
        if fs::rename(self.file(), &aside).is_err() {
            self.writable = false;
        }
        let good = self.backups().into_iter().rev().find_map(|p| {
            let st = serde_json::from_str(&fs::read_to_string(&p).ok()?).ok()?;
            Some((p, st))
        });
        self.notice = Some(match good {
            Some((p, st)) => {
                self.state = st;
                let day = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                format!("Your progress file was damaged ({why}). The backup from {day} is in use, and the damaged file is kept as {}.", aside.display())
            }
            None => format!("Your progress file was damaged ({why}) and there is no backup yet. It is kept as {}.", aside.display()),
        });
    }

    pub fn save(&mut self) {
        if !self.writable {
            return;
        }
        if let Err(e) = self.try_save() {
            self.notice = Some(format!("Couldn’t save your progress: {e}"));
        }
    }

    fn try_save(&self) -> std::io::Result<()> {
        let file = self.file();
        let backup = self.dir.join("backups").join(format!("{}.json", today()));
        if file.exists() && !backup.exists() {
            fs::copy(&file, &backup)?;
            let all = self.backups();
            for old in &all[..all.len().saturating_sub(21)] {
                let _ = fs::remove_file(old);
            }
        }
        let tmp = self.dir.join("progress.tmp");
        {
            use std::io::Write;
            let mut f = fs::File::create(&tmp)?;
            f.write_all(serde_json::to_string(&self.state)?.as_bytes())?;
            f.sync_all()?;
        }
        fs::rename(tmp, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsrs::Grade;
    use crate::syllabus;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("revision-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn saves_loads_and_survives_damage() {
        let d = scratch("store");
        {
            let mut s = Store::open(d.clone());
            assert!(s.notice.is_none());
            s.state.record("s:m.alg.surds", syllabus::topic("m.alg").unwrap(), Grade::Good, 3.0, 3.0, 40, today());
            s.save();
            s.save(); // makes today's backup
            // a second copy must not overwrite the first
            let mut other = Store::open(d.clone());
            assert!(other.notice.as_ref().unwrap().contains("already open"));
            other.state = State::default();
            other.save();
        }
        {
            let s = Store::open(d.clone());
            assert_eq!(s.state.items.len(), 1);
            assert_eq!(s.state.log[0].secs, 40);
        }
        fs::write(d.join("progress.json"), "{ not json").unwrap();
        let s = Store::open(d.clone());
        assert_eq!(s.state.items.len(), 1, "backup used");
        assert!(s.notice.is_some());
        assert!(fs::read_dir(&d).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("damaged")));
        drop(s);
        fs::remove_dir_all(d).unwrap();
    }

}
