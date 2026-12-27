//! Everything remembered between sessions, saved as one JSON file in `data`.

use crate::content;
use crate::fsrs::{self, Grade, Memory};
use crate::questions;
use crate::rng::Rng;
use crate::syllabus::{self, Subject, Topic};
use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Level {
    NotTaught,
    Weak,
    Okay,
    Strong,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub mem: Memory,
    pub last: NaiveDate,
    pub due: NaiveDate,
    pub reps: u32,
    pub lapses: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub day: NaiveDate,
    pub key: String,
    pub marks: f32,
    pub out_of: f32,
    pub secs: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mistake {
    pub skill: String,
    pub seed: u64,
    pub day: NaiveDate,
    pub typed: Vec<String>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub fixed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Score {
    pub paper: String,
    pub series: String,
    pub day: NaiveDate,
    pub marks: u32,
    pub out_of: u32,
    #[serde(default)]
    pub lost_on: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OwnCard {
    pub id: String,
    pub topic: String,
    pub front: String,
    pub back: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub dark: bool,
    pub zoom: f32,
    pub minutes: u32,
    pub new_cards: u32,
    pub target: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { dark: false, zoom: 1.0, minutes: 45, new_cards: 12, target: 0.9 }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub items: BTreeMap<String, Item>,
    pub log: Vec<Entry>,
    pub levels: BTreeMap<String, Level>,
    pub mistakes: Vec<Mistake>,
    pub scores: Vec<Score>,
    pub cards: Vec<OwnCard>,
    pub dates: BTreeMap<String, NaiveDate>,
    pub settings: Settings,
}

pub fn skill_key(id: &str) -> String {
    format!("s:{id}")
}
pub fn card_key(id: &str) -> String {
    format!("c:{id}")
}
pub fn written_key(id: &str) -> String {
    format!("w:{id}")
}

/// A flashcard from either source.
#[derive(Clone)]
pub struct Card {
    pub id: String,
    pub topic: &'static Topic,
    pub front: String,
    pub back: String,
    pub own: bool,
}

impl State {
    pub fn exam(&self, paper: &str) -> NaiveDate {
        self.dates.get(paper).copied().unwrap_or_else(|| {
            syllabus::paper(paper).and_then(|p| p.date.parse().ok()).unwrap_or(NaiveDate::MAX)
        })
    }

    /// Days until the next paper this topic can appear on.
    pub fn days_to_exam(&self, t: &Topic, now: NaiveDate) -> Option<i64> {
        t.papers.iter().map(|p| (self.exam(p) - now).num_days()).filter(|d| *d >= 0).min()
    }

    pub fn taught(&self, topic: &str) -> bool {
        self.levels.get(topic) != Some(&Level::NotTaught)
    }

    pub fn record(&mut self, key: &str, topic: &Topic, grade: Grade, marks: f32, out_of: f32, secs: u32, now: NaiveDate) {
        let old = self.items.get(key).cloned();
        let gap = old.as_ref().map_or(0, |i| (now - i.last).num_days());
        let mem = fsrs::review(old.as_ref().map(|i| i.mem), gap as f64, grade);
        let wait = fsrs::interval(&mem, self.settings.target, self.days_to_exam(topic, now));
        self.items.insert(key.to_owned(), Item {
            mem,
            last: now,
            due: now + chrono::Days::new(wait as u64),
            reps: old.as_ref().map_or(0, |i| i.reps) + 1,
            lapses: old.as_ref().map_or(0, |i| i.lapses) + (grade == Grade::Again) as u32,
        });
        self.log.push(Entry { day: now, key: key.to_owned(), marks, out_of, secs: secs.min(900) });
    }

    pub fn all_cards(&self) -> Vec<Card> {
        let own = self.cards.iter().filter_map(|c| {
            Some(Card { id: c.id.clone(), topic: syllabus::topic(&c.topic)?, front: c.front.clone(), back: c.back.clone(), own: true })
        });
        content::cards().iter().cloned().chain(own).collect()
    }

    pub fn due(&self, key: &str, now: NaiveDate) -> bool {
        self.items.get(key).is_some_and(|i| i.due <= now)
    }

    /// Cards to review now: those due, then new ones up to the daily limit,
    /// taking new cards from each subject in turn.
    pub fn card_queue(&self, subject: Option<Subject>, now: NaiveDate) -> Vec<Card> {
        let cards: Vec<Card> = self
            .all_cards()
            .into_iter()
            .filter(|c| self.taught(c.topic.id) && subject.is_none_or(|s| s == c.topic.subject))
            .collect();
        let mut due: Vec<Card> = cards.iter().filter(|c| self.due(&card_key(&c.id), now)).cloned().collect();
        due.sort_by_key(|c| self.items[&card_key(&c.id)].due);
        let first_seen_today =
            self.items.iter().filter(|(k, i)| k.starts_with("c:") && i.reps == 1 && i.last == now).count();
        let room = (self.settings.new_cards as usize).saturating_sub(first_seen_today);
        let mut by_subject: Vec<Vec<Card>> = Subject::ALL
            .iter()
            .map(|s| cards.iter().filter(|c| c.topic.subject == *s && !self.items.contains_key(&card_key(&c.id))).cloned().collect())
            .collect();
        for (i, v) in by_subject.iter_mut().enumerate() {
            // mix the topics, the same way all day, weakest first
            Rng::new(now.to_epoch_days() as u64 * 7 + i as u64).shuffle(v);
            v.sort_by_key(|c| match self.levels.get(c.topic.id) {
                Some(Level::Weak) => 0,
                Some(Level::Strong) => 2,
                _ => 1,
            });
            v.reverse();
        }
        let mut new = vec![];
        while new.len() < room {
            let before = new.len();
            for v in &mut by_subject {
                if new.len() < room {
                    new.extend(v.pop());
                }
            }
            if new.len() == before {
                break;
            }
        }
        due.extend(new);
        due
    }

    /// How much practising this skill would help today. Zero or less: not needed.
    fn need(&self, s: &questions::Skill, now: NaiveDate) -> f64 {
        let Some(t) = syllabus::topic(s.topic) else { return 0.0 };
        if !self.taught(t.id) {
            return 0.0;
        }
        let Some(days) = self.days_to_exam(t, now) else { return 0.0 };
        let soon = 1.0 + 30.0 / (days as f64 + 20.0);
        let level = match self.levels.get(t.id) {
            Some(Level::Weak) => 1.5,
            Some(Level::Strong) => 0.7,
            _ => 1.0,
        };
        let base = match self.items.get(&skill_key(s.id)) {
            Some(i) if i.last == now => return 0.0,
            Some(i) => {
                let r = fsrs::recall(&i.mem, (now - i.last).num_days() as f64);
                if i.due <= now { 1.0 + 2.0 * (1.0 - r) + 0.2 * i.lapses.min(4) as f64 } else { return 0.0 }
            }
            None => 0.8,
        };
        base * soon * level
    }

    /// A mixed set of skills for today, most useful first, with no topic
    /// taking over the set and neighbours from different topics.
    pub fn practice_set(&self, n: usize, subject: Option<Subject>, now: NaiveDate) -> Vec<&'static str> {
        let mut r = Rng::new(now.to_epoch_days() as u64 + self.log.len() as u64);
        let mut pool: Vec<(f64, &questions::Skill)> = questions::all()
            .iter()
            .filter(|s| subject.is_none_or(|x| syllabus::topic(s.topic).is_some_and(|t| t.subject == x)))
            .map(|s| (self.need(s, now) * (0.85 + 0.3 * r.int(0, 1000) as f64 / 1000.0), *s))
            .filter(|(v, _)| *v > 0.0)
            .collect();
        pool.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut out: Vec<&questions::Skill> = vec![];
        let cap = if subject.is_some() { 3 } else { 2 };
        let subject_cap = if subject.is_some() { n } else { n.div_ceil(3) };
        let subj = |s: &questions::Skill| syllabus::topic(s.topic).map(|t| t.subject);
        for (_, s) in &pool {
            if out.len() < n
                && out.iter().filter(|o| o.topic == s.topic).count() < cap
                && out.iter().filter(|o| subj(o) == subj(s)).count() < subject_cap
            {
                out.push(s);
            }
        }
        for (_, s) in &pool {
            if out.len() < n && !out.iter().any(|o| o.id == s.id) {
                out.push(s);
            }
        }
        r.shuffle(&mut out);
        for i in 1..out.len() {
            if out[i].topic == out[i - 1].topic {
                if let Some(j) = (i + 1..out.len()).find(|j| out[*j].topic != out[i - 1].topic) {
                    out.swap(i, j);
                }
            }
        }
        out.iter().map(|s| s.id).collect()
    }

    /// From 0 to 1: how firmly this is known now.
    pub fn strength(&self, key: &str, now: NaiveDate) -> f32 {
        self.items.get(key).map_or(0.0, |i| {
            let r = fsrs::recall(&i.mem, (now - i.last).num_days() as f64);
            (r * (1.0 - (-i.mem.stability / 15.0).exp())) as f32
        })
    }

    pub fn topic_strength(&self, t: &Topic, now: NaiveDate) -> f32 {
        let keys: Vec<String> = questions::all()
            .iter()
            .filter(|s| s.topic == t.id)
            .map(|s| skill_key(s.id))
            .chain(content::cards().iter().filter(|c| c.topic.id == t.id).map(|c| card_key(&c.id)))
            .collect();
        if keys.is_empty() { 0.0 } else { keys.iter().map(|k| self.strength(k, now)).sum::<f32>() / keys.len() as f32 }
    }

    /// Marks won out of marks available on the last few attempts at a topic.
    pub fn accuracy(&self, topic: &str) -> Option<f32> {
        let of = |k: &str| k.strip_prefix("s:").and_then(questions::skill).is_some_and(|s| s.topic == topic);
        let last: Vec<&Entry> = self.log.iter().rev().filter(|e| of(&e.key)).take(12).collect();
        let out: f32 = last.iter().map(|e| e.out_of).sum();
        (out > 0.0).then(|| last.iter().map(|e| e.marks).sum::<f32>() / out)
    }

    pub fn minutes_on(&self, day: NaiveDate) -> u32 {
        self.log.iter().rev().take_while(|e| e.day >= day).filter(|e| e.day == day).map(|e| e.secs).sum::<u32>().div_ceil(60)
    }

    pub fn streak(&self, now: NaiveDate) -> u32 {
        let days: HashSet<NaiveDate> = self.log.iter().map(|e| e.day).collect();
        let mut d = if days.contains(&now) { now } else { now.pred_opt().unwrap_or(now) };
        let mut n = 0;
        while days.contains(&d) {
            n += 1;
            d = d.pred_opt().unwrap_or(NaiveDate::MIN);
        }
        n
    }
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

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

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

    #[test]
    fn older_files_still_load() {
        let s: State = serde_json::from_str(r#"{"levels":{"m.alg":"Weak"},"settings":{"dark":true}}"#).unwrap();
        assert!(s.settings.dark && s.settings.minutes == 45);
    }

    #[test]
    fn queues_are_sensible() {
        let now = day("2027-01-10");
        let mut s = State::default();
        let q = s.card_queue(None, now);
        assert_eq!(q.len(), 12);
        for sub in Subject::ALL {
            assert_eq!(q.iter().filter(|c| c.topic.subject == sub).count(), 3);
        }
        let set = s.practice_set(12, None, now);
        assert_eq!(set.len(), 12);
        assert_eq!(set.iter().collect::<HashSet<_>>().len(), 12);
        // a failed skill comes back the next day, ahead of most new ones
        let t = syllabus::topic("p.mat").unwrap();
        s.record("s:p.mat.young", t, Grade::Again, 0.0, 3.0, 60, now);
        assert!(!s.practice_set(200, None, now).contains(&"p.mat.young"));
        let next = now + chrono::Days::new(1);
        assert!(s.practice_set(40, None, next).contains(&"p.mat.young"));
        // untaught topics never appear
        for t in syllabus::TOPICS {
            s.levels.insert(t.id.into(), Level::NotTaught);
        }
        assert!(s.practice_set(12, None, next).is_empty() && s.card_queue(None, next).is_empty());
        assert_eq!(s.streak(next), 1);
        assert_eq!(s.minutes_on(now), 1);
    }

    #[test]
    fn learned_cards_leave_the_queue() {
        let now = day("2027-01-10");
        let mut s = State::default();
        for c in s.card_queue(None, now) {
            s.record(&card_key(&c.id), c.topic, Grade::Good, 1.0, 1.0, 5, now);
        }
        assert!(s.card_queue(None, now).is_empty());
        let later = now + chrono::Days::new(3);
        assert_eq!(s.card_queue(None, later).len(), 24);
    }
}
