//! The Start panel's search history (3Efiles): every result the user opened from the dock's search, kept with no limit on their
//! number, in the order the user gives them. A click on the island's search field opens Start on this list (with nothing typed yet);
//! each row opens its result again, and has buttons that take it off the list or move it up or down.
//!
//! WHY a list of its own: the quick search already remembers what was chosen (`quick_search::remember`), but only to rank the results,
//! at most 8 of them, in an order of its own. The user wanted every search kept and the order in their own hands.
//!
//! The file is `search-history.json` beside settings.toml; only the dock's Start panel reads and writes it. It is read on a worker
//! thread when the panel opens and written on one after every change. A typed web search, a calculation and an address typed in the
//! field are not kept (the same rule as the quick search's memory: they stay off the disk).

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::quick_search::{Item, Section, Target};

/// A kept result: what it opens, and the two lines it was shown with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub title: String,
    #[serde(default)]
    pub detail: String,
    pub target: Target,
}

impl Entry {
    /// What an entry is known by: the same thing found again is the same entry.
    pub fn key(&self) -> String {
        self.target.key()
    }

    /// The entry as a result row, to be opened the way the search opens one.
    pub fn item(&self) -> Item {
        Item { target: self.target.clone(), title: self.title.clone(), detail: self.detail.clone(), section: Section::Recent, score: 0 }
    }
}

/// Whether a chosen result goes into the history.
pub fn keeps(item: &Item) -> bool {
    !matches!(item.target, Target::Web { .. } | Target::Calc { .. }) && !(item.section == Section::Web && matches!(item.target, Target::Url { .. }))
}

/// Puts a chosen result into `list`: a new one at the top; one that is there already stays where the user put it (its lines are
/// renewed). True when the list changed.
pub fn add(list: &mut Vec<Entry>, item: &Item) -> bool {
    if !keeps(item) {
        return false;
    }
    let entry = Entry { title: item.title.clone(), detail: item.detail.clone(), target: item.target.clone() };
    let key = entry.key();
    match list.iter_mut().find(|e| e.key() == key) {
        Some(old) if *old == entry => false,
        Some(old) => {
            *old = entry;
            true
        }
        None => {
            list.insert(0, entry);
            true
        }
    }
}

/// Takes the entry at `ix` off the list. True when there was one.
pub fn remove(list: &mut Vec<Entry>, ix: usize) -> bool {
    if ix < list.len() {
        list.remove(ix);
        true
    } else {
        false
    }
}

/// Moves the entry at `ix` one place up or down. Its new index, or `None` when it cannot move (the first up, the last down).
pub fn step(list: &mut [Entry], ix: usize, up: bool) -> Option<usize> {
    let to = if up { ix.checked_sub(1)? } else { ix + 1 };
    if ix >= list.len() || to >= list.len() {
        return None;
    }
    list.swap(ix, to);
    Some(to)
}

fn path() -> Option<PathBuf> {
    crate::settings::app_dir().map(|d| d.join("search-history.json"))
}

/// Reads the list from its file (empty when there is none or it cannot be read). Disk: a worker thread.
pub fn load() -> Vec<Entry> {
    path().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Writes the list to its file on a thread of its own (through a temporary file, so that a write cut short leaves the old list).
pub fn save(list: Vec<Entry>) {
    let Some(path) = path() else { return };
    std::thread::spawn(move || {
        static WRITE: Mutex<()> = Mutex::new(());
        let _g = WRITE.lock().unwrap();
        let Ok(bytes) = serde_json::to_vec_pretty(&list) else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        if std::fs::write(&tmp, bytes).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str) -> Item {
        Item { target: Target::App { id: format!("{name}.exe"), name: name.into() }, title: name.into(), detail: "Uygulama".into(), section: Section::Apps, score: 0 }
    }

    fn names(list: &[Entry]) -> Vec<&str> {
        list.iter().map(|e| e.title.as_str()).collect()
    }

    #[test]
    fn a_new_choice_goes_on_top_and_one_chosen_again_stays_where_it_is() {
        let mut list = Vec::new();
        assert!(add(&mut list, &app("Paint")));
        assert!(add(&mut list, &app("Word")));
        assert!(add(&mut list, &app("Excel")));
        assert_eq!(names(&list), ["Excel", "Word", "Paint"]);
        assert!(!add(&mut list, &app("Paint")), "the same result again changes nothing");
        assert_eq!(names(&list), ["Excel", "Word", "Paint"]);
    }

    #[test]
    fn there_is_no_limit_on_the_number_of_entries() {
        let mut list = Vec::new();
        for i in 0..500 {
            add(&mut list, &app(&format!("app{i}")));
        }
        assert_eq!(list.len(), 500);
    }

    #[test]
    fn web_searches_calculations_and_typed_addresses_are_not_kept() {
        let mut list = Vec::new();
        let web = Item { target: Target::Web { query: "x".into() }, title: "x".into(), detail: String::new(), section: Section::Web, score: 0 };
        let calc = Item { target: Target::Calc { result: "4".into() }, title: "4".into(), detail: String::new(), section: Section::Calc, score: 0 };
        let typed = Item { target: Target::Url { url: "https://a.b/?k=1".into() }, title: "a.b".into(), detail: String::new(), section: Section::Web, score: 0 };
        let bookmark = Item { target: Target::Url { url: "https://a.b/".into() }, title: "A".into(), detail: String::new(), section: Section::Bookmarks, score: 0 };
        assert!(!add(&mut list, &web) && !add(&mut list, &calc) && !add(&mut list, &typed));
        assert!(add(&mut list, &bookmark), "a bookmark is kept");
    }

    #[test]
    fn entries_move_up_and_down_and_come_off_the_list() {
        let mut list = Vec::new();
        for n in ["C", "B", "A"] {
            add(&mut list, &app(n));
        }
        assert_eq!(names(&list), ["A", "B", "C"]);
        assert_eq!(step(&mut list, 0, true), None, "the first cannot go up");
        assert_eq!(step(&mut list, 2, false), None, "the last cannot go down");
        assert_eq!(step(&mut list, 0, false), Some(1));
        assert_eq!(names(&list), ["B", "A", "C"]);
        assert_eq!(step(&mut list, 2, true), Some(1));
        assert_eq!(names(&list), ["B", "C", "A"]);
        assert!(remove(&mut list, 1));
        assert_eq!(names(&list), ["B", "A"]);
        assert!(!remove(&mut list, 5));
    }

    #[test]
    fn the_file_keeps_what_was_written() {
        let mut list = Vec::new();
        add(&mut list, &app("Paint"));
        let back: Vec<Entry> = serde_json::from_slice(&serde_json::to_vec(&list).unwrap()).unwrap();
        assert_eq!(back, list);
        assert_eq!(back[0].item().target, app("Paint").target);
    }
}
