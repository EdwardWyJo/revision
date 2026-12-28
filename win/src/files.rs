//! Everything the program keeps, in plain files beside it.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows::Win32::System::Com::Urlmon::URLDownloadToFileW;
use windows::core::HSTRING;

type Res<T> = Result<T, Box<dyn std::error::Error>>;
const KEEP: usize = 21;

/// The Revision folder: where the program is, or the project it was built in.
pub fn root() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let beside = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    exe.ancestors().skip(1).take(5).find(|d| d.join("content/papers.txt").is_file()).map_or(beside, Path::to_path_buf)
}

pub fn data() -> PathBuf {
    std::env::var_os("REVISION_DATA_DIR").map_or_else(|| root().join("data"), Into::into)
}

fn good(text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(text).is_ok_and(|v| v.is_object())
}

fn backups(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir.join("backups")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    v.sort();
    v
}

/// The saved progress, or the newest good backup if that file is damaged.
pub fn progress(dir: &Path) -> Option<String> {
    let file = dir.join("progress.json");
    let text = fs::read_to_string(&file).ok();
    if let Some(t) = text.filter(|t| good(t)) {
        return Some(t);
    }
    if file.exists() {
        let _ = fs::copy(&file, dir.join(format!("damaged-{}.json", chrono::Local::now().format("%Y-%m-%d-%H%M%S"))));
    }
    backups(dir).into_iter().rev().find_map(|p| fs::read_to_string(p).ok().filter(|t| good(t)))
}

/// Saves progress, first keeping a copy of how the day began.
pub fn save(dir: &Path, text: &str) -> Res<()> {
    if !good(text) {
        return Err("that isn’t progress".into());
    }
    fs::create_dir_all(dir.join("backups"))?;
    let file = dir.join("progress.json");
    let backup = dir.join("backups").join(format!("{}.json", chrono::Local::now().format("%Y-%m-%d")));
    if !backup.exists() && fs::read_to_string(&file).is_ok_and(|t| good(&t)) {
        fs::copy(&file, &backup)?;
        let all = backups(dir);
        for old in &all[..all.len().saturating_sub(KEEP)] {
            let _ = fs::remove_file(old);
        }
    }
    let tmp = dir.join("progress.tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    drop(f);
    Ok(fs::rename(tmp, file)?)
}

/// Edexcel's large data set, on Pearson's site.
const LDS: &str = "https://qualifications.pearson.com/content/dam/pdf/A%20Level/Mathematics/2017/specification-and-sample-assesment/Pearson%20Edexcel%20GCE%20AS%20and%20AL%20Mathematics%20data%20set%20-%20Issue%201%20(1).xls";

/// Where a paper is kept, for a name such as ma1-2306-q.
pub fn paper(key: &str) -> Option<(PathBuf, Option<String>)> {
    if key == "lds" {
        return Some((root().join("booklets").join("lds.xls"), Some(LDS.into())));
    }
    if let Some(b) = crate::books::BOOKS.iter().find(|b| b.0 == key) {
        return Some((root().join("booklets").join(key.replace("-book", ".pdf")), Some(b.2.into())));
    }
    let (id, end) = key.rsplit_once('-')?;
    let p = crate::papers::find(id)?;
    let url = match end {
        "q" => &p.question,
        "m" => &p.scheme,
        _ => return None,
    };
    Some((root().join("papers").join(format!("{key}.pdf")), url.clone()))
}

/// A paper from the folder, or from the exam board if it isn't there yet.
pub fn read_paper(key: &str) -> Res<Vec<u8>> {
    let (path, url) = paper(key).ok_or("no such paper")?;
    if !path.is_file() {
        // opening a deleted paper is asking for it back
        mark(&data(), |gone| gone.retain(|k| k != key))?;
        fetch(&url.ok_or("the exam board doesn’t publish this one")?, &path)?;
    }
    Ok(fs::read(path)?)
}

/// Downloads a file, keeping it only if it really is a PDF, or a spreadsheet for the data set.
fn fetch(url: &str, path: &Path) -> Res<()> {
    if let Some(d) = path.parent() {
        fs::create_dir_all(d)?;
    }
    let part = path.with_extension(format!("{:?}.part", std::thread::current().id()).replace(['(', ')'], ""));
    let got = unsafe { URLDownloadToFileW(None, &HSTRING::from(url), &HSTRING::from(part.as_path()), 0, None) };
    let start: &[u8] = if path.extension().is_some_and(|e| e == "xls") { &[0xd0, 0xcf, 0x11, 0xe0] } else { b"%PDF" };
    let ok = got.is_ok() && fs::read(&part).is_ok_and(|b| b.starts_with(start));
    if !ok {
        let _ = fs::remove_file(&part);
        return Err("the website didn’t send a PDF".into());
    }
    Ok(fs::rename(part, path)?)
}

/// Opens a web page in the usual browser.
pub fn browse(url: &str) {
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    if url.starts_with("https://") {
        unsafe { ShellExecuteW(None, windows::core::w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL) };
    }
}

/// Shows a message when there is no window to show it in.
pub fn say(text: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
    unsafe { MessageBoxW(None, &HSTRING::from(text), windows::core::w!("Revision"), MB_OK | MB_ICONWARNING) };
}

fn downloads() -> Option<PathBuf> {
    use windows::Win32::UI::Shell::{FOLDERID_Downloads, KNOWN_FOLDER_FLAG, SHGetKnownFolderPath};
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Downloads, KNOWN_FOLDER_FLAG(0), None).ok()?;
        let s = p.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
        s.map(PathBuf::from)
    }
}

/// Copies one paper from a folder, if it has been saved there under the name
/// it has on the board's site. No other file is opened.
fn pick_up(key: &str, from: &Path, to: &Path) -> bool {
    fs::read_dir(from).into_iter().flatten().flatten().any(|e| {
        let name = e.file_name().to_string_lossy().to_lowercase();
        name.ends_with(".pdf")
            && crate::papers::recognise(&name).as_deref() == Some(key)
            && fs::read(e.path()).is_ok_and(|b| {
                let whole = b.starts_with(b"%PDF") && b[b.len().saturating_sub(2048)..].windows(5).any(|w| w == b"%%EOF");
                whole && to.parent().is_some_and(|d| fs::create_dir_all(d).is_ok()) && fs::write(to, b).is_ok()
            })
    })
}

/// OCR's site only gives papers to a person using a browser, so this opens the
/// paper there and collects it from Downloads once it has been saved.
pub fn by_hand(key: &str) -> Res<()> {
    let (path, url) = paper(key).ok_or("no such paper")?;
    let url = url.ok_or("there is no link to this one")?;
    let from = downloads().ok_or("the Downloads folder wasn’t found")?;
    if pick_up(key, &from, &path) {
        return Ok(());
    }
    browse(&url);
    let key = key.to_string();
    std::thread::spawn(move || {
        for _ in 0..600 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            if path.is_file() || pick_up(&key, &from, &path) {
                return;
            }
        }
    });
    Ok(())
}

/// Whether a paper or booklet is for the science not being studied. The name
/// starts with its subject, and `alfie.txt` is there when that's Chemistry.
fn unstudied(dir: &Path, key: &str) -> bool {
    key.starts_with(if dir.join("alfie.txt").is_file() { "ph" } else { "ch" })
}

/// Swaps Physics for Chemistry, or back, and collects the papers for it.
pub fn set_alfie(on: bool) -> Res<()> {
    let dir = data();
    if switch(&dir, on)? {
        std::thread::spawn(collect);
    }
    Ok(())
}

/// Returns whether anything changed.
fn switch(dir: &Path, on: bool) -> Res<bool> {
    let flag = dir.join("alfie.txt");
    if flag.is_file() == on {
        return Ok(false);
    }
    if on {
        fs::create_dir_all(dir)?;
        fs::write(&flag, "Alfie Mode is on: Chemistry in place of Physics.")?;
    } else {
        fs::remove_file(&flag)?;
    }
    // papers cleared the last time it was changed are wanted again
    mark(dir, |gone| gone.retain(|k| !k.starts_with(if on { "ch" } else { "ph" })))?;
    Ok(true)
}

/// The papers deleted on purpose, which `collect` must not bring back.
fn deleted(dir: &Path) -> Vec<String> {
    fs::read_to_string(dir.join("deleted-papers.txt")).unwrap_or_default().lines().map(String::from).collect()
}

fn mark(dir: &Path, change: impl FnOnce(&mut Vec<String>)) -> Res<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock();
    let old = deleted(dir);
    let mut new = old.clone();
    change(&mut new);
    if new != old {
        fs::create_dir_all(dir)?;
        fs::write(dir.join("deleted-papers.txt"), new.join("\n"))?;
    }
    Ok(())
}

/// Deletes these papers from `papers`, and remembers that in `dir`. Anything
/// that isn't a listed paper is left alone, booklets included.
fn delete_from(dir: &Path, papers: &Path, keys: &[String]) -> Res<()> {
    if keys.iter().any(|k| k.ends_with("-book") || paper(k).is_none()) {
        return Err("no such paper".into());
    }
    mark(dir, |gone| gone.extend(keys.iter().filter(|k| !deleted(dir).contains(k)).cloned()))?;
    let mut stuck = 0;
    for k in keys {
        let path = papers.join(format!("{k}.pdf"));
        stuck += usize::from(path.is_file() && fs::remove_file(path).is_err());
    }
    if stuck > 0 { Err(format!("{stuck} couldn’t be deleted. Close anything that has them open, then try again").into()) } else { Ok(()) }
}

pub fn delete(key: &str) -> Res<()> {
    delete_from(&data(), &root().join("papers"), &[key.to_string()])
}

/// Every paper, including any still on their way.
pub fn delete_all() -> Res<()> {
    delete_from(&data(), &root().join("papers"), &every())
}

fn every() -> Vec<String> {
    crate::papers::all().iter().flat_map(|p| ["q", "m"].map(|end| format!("{}-{end}", p.id()))).collect()
}

/// Forgets what was deleted and collects it all again.
pub fn collect_again() -> Res<()> {
    mark(&data(), Vec::clear)?;
    std::thread::spawn(collect);
    Ok(())
}

/// Quietly collects every paper that isn't here yet, one at a time.
pub fn collect() {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock();
    for b in crate::books::BOOKS {
        if !unstudied(&data(), b.0) {
            let _ = read_paper(b.0);
        }
    }
    for p in crate::papers::all() {
        for end in ["q", "m"] {
            let key = format!("{}-{end}", p.id());
            if let Some((path, Some(url))) = paper(&key)
                && !path.is_file()
                && !unstudied(&data(), &key)
                && !url.contains("ocr.org.uk")
                && !deleted(&data()).contains(&key)
            {
                let _ = fetch(&url, &path);
                // deleted while it was on its way
                if deleted(&data()).contains(&key) {
                    let _ = fs::remove_file(&path);
                }
                std::thread::sleep(std::time::Duration::from_millis(700));
            }
        }
    }
}

/// The names of the papers already in the folder.
pub fn have() -> Vec<String> {
    fs::read_dir(root().join("papers")).into_iter().flatten().flatten().filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".pdf")?.to_string())).filter(|k| paper(k).is_some()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("revision-win-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn progress_survives_damage() {
        let d = scratch("damage");
        assert!(progress(&d).is_none());
        save(&d, r#"{"a":1}"#).unwrap();
        save(&d, r#"{"a":2}"#).unwrap();
        assert_eq!(progress(&d).unwrap(), r#"{"a":2}"#);
        assert!(save(&d, "nonsense").is_err());
        fs::write(d.join("progress.json"), "{\"a\":").unwrap();
        assert_eq!(progress(&d).unwrap(), r#"{"a":1}"#);
        // a damaged file never replaces a good backup
        save(&d, r#"{"a":3}"#).unwrap();
        assert_eq!(backups(&d).len(), 1);
        assert_eq!(fs::read_to_string(&backups(&d)[0]).unwrap(), r#"{"a":1}"#);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn only_listed_papers_can_be_asked_for() {
        assert!(paper("ma1-2306-q").unwrap().1.unwrap().starts_with("https://qualifications.pearson.com/"));
        for bad in ["", "ma1-2306", "../x-q", "ma1-2306-z", "C:/x-q"] {
            assert!(paper(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn saved_papers_are_picked_up_by_name() {
        let d = scratch("pick");
        fs::create_dir_all(&d).unwrap();
        let to = d.join("papers/cs1-2506-q.pdf");
        fs::write(d.join("letter.pdf"), "%PDF-1 private %%EOF").unwrap();
        assert!(!pick_up("cs1-2506-q", &d, &to));
        // still downloading
        fs::write(d.join("752247-question-paper-computer-systems (1).pdf"), "%PDF-1 half").unwrap();
        assert!(!pick_up("cs1-2506-q", &d, &to));
        fs::write(d.join("752247-question-paper-computer-systems (1).pdf"), "%PDF-1 whole %%EOF").unwrap();
        assert!(!pick_up("cs1-2506-m", &d, &to));
        assert!(pick_up("cs1-2506-q", &d, &to) && to.is_file());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn deleted_papers_stay_deleted() {
        let d = scratch("delete");
        let papers = d.join("papers");
        fs::create_dir_all(&papers).unwrap();
        for f in ["ma1-2306-q.pdf", "ma1-2306-m.pdf", "ph1-2306-q.pdf", "All papers.zip", "my notes.pdf"] {
            fs::write(papers.join(f), "%PDF").unwrap();
        }
        let left = || { let mut v: Vec<_> = fs::read_dir(&papers).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect(); v.sort(); v };
        delete_from(&d, &papers, &["ma1-2306-q".into()]).unwrap();
        assert_eq!(left(), ["All papers.zip", "ma1-2306-m.pdf", "my notes.pdf", "ph1-2306-q.pdf"]);
        assert_eq!(deleted(&d), ["ma1-2306-q"]);
        for bad in ["maths-book", "my notes", "../progress", ""] {
            assert!(delete_from(&d, &papers, &[bad.into()]).is_err(), "{bad}");
        }
        delete_from(&d, &papers, &every()).unwrap();
        assert_eq!(left(), ["All papers.zip", "my notes.pdf"]);
        assert_eq!(deleted(&d).len(), every().len());
        mark(&d, |gone| gone.retain(|k| k != "ma1-2306-q")).unwrap();
        assert!(!deleted(&d).contains(&"ma1-2306-q".to_string()));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn only_one_science_is_collected() {
        let d = scratch("alfie");
        assert!(unstudied(&d, "ch1-2306-q") && unstudied(&d, "chemistry-book"));
        assert!(!unstudied(&d, "ph1-2306-q") && !unstudied(&d, "physics-book") && !unstudied(&d, "cs1-2306-q"));
        mark(&d, |gone| gone.extend(["ch1-2306-q".into(), "ma1-2306-q".into()])).unwrap();
        assert!(switch(&d, true).unwrap() && !switch(&d, true).unwrap());
        assert!(!unstudied(&d, "ch1-2306-q") && unstudied(&d, "ph1-2306-q") && !unstudied(&d, "ma1-2306-q"));
        assert_eq!(deleted(&d), ["ma1-2306-q"]);
        assert!(switch(&d, false).unwrap() && unstudied(&d, "ch1-2306-q"));
        fs::remove_dir_all(d).unwrap();
    }

    /// Goes online: run with `cargo test fetches -- --ignored`.
    #[test]
    #[ignore]
    fn fetches_from_each_board() {
        let d = scratch("fetch");
        for key in ["ma1-2206-q", "ph1-2306-q", "ph1-2506-q", "maths-book", "physics-book", "ch1-2306-q", "ch3-2506-m", "chemistry-book"] {
            let to = d.join(key);
            fetch(&paper(key).unwrap().1.unwrap(), &to).unwrap_or_else(|e| panic!("{key}: {e}"));
            assert!(fs::metadata(&to).unwrap().len() > 100_000);
        }
        fs::remove_dir_all(d).unwrap();
    }
}
