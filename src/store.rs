//! Zikr library and counts, saved as one small JSON file.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zikr {
    pub id: u64,
    pub title: String,
    /// The text exactly as pasted (Arabic, transliteration, anything).
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Data {
    #[serde(default)]
    pub zikrs: Vec<Zikr>,
    #[serde(default)]
    pub selected: Option<u64>,
    #[serde(default)]
    pub next_id: u64,
    /// Local date ("2026-12-13") -> zikr id -> how many were counted that day.
    /// All-time totals are sums over this, so nothing can drift out of step.
    #[serde(default)]
    pub counts: BTreeMap<String, BTreeMap<u64, u64>>,
}

pub struct Store {
    pub data: Data,
    path: PathBuf,
}

/// Today's date in local time, as the key used in `Data::counts`.
pub fn today_key() -> String {
    chrono::Local::now().date_naive().format("%Y-%m-%d").to_string()
}

fn default_library() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Subhanallah", "سُبْحَانَ اللهِ"),
        ("Alhamdulillah", "اَلْحَمْدُ لِلَّهِ"),
        ("Allahu Akbar", "اَللهُ أَكْبَرُ"),
        ("La ilaha illallah", "لَا إِلَهَ إِلَّا اللهُ"),
        ("Astaghfirullah", "أَسْتَغْفِرُ اللهَ"),
        ("Short durood", "اَللَّهُمَّ صَلِّ عَلَى مُحَمَّدٍ"),
    ]
}

impl Data {
    /// A fresh library: the basic tasbih, astaghfar and a short durood.
    fn with_defaults() -> Self {
        let mut data = Data::default();
        for (title, text) in default_library() {
            data.add(title, text);
        }
        data.selected = data.zikrs.first().map(|z| z.id);
        data
    }

    fn add(&mut self, title: &str, text: &str) -> Option<u64> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let title = title.trim();
        let title = if title.is_empty() {
            text.chars().take(24).collect::<String>()
        } else {
            title.to_string()
        };
        self.next_id += 1;
        let id = self.next_id;
        self.zikrs.push(Zikr {
            id,
            title,
            text: text.to_string(),
        });
        Some(id)
    }
}

impl Store {
    /// Load the library from `path`. A missing file gives the default library.
    /// A file that cannot be read is moved aside (not deleted) and the defaults are used.
    pub fn open(path: PathBuf) -> Self {
        let data = match fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<Data>(&text) {
                Ok(data) => data,
                Err(_) => {
                    let _ = fs::rename(&path, path.with_extension("broken.json"));
                    Data::with_defaults()
                }
            },
            Err(_) => Data::with_defaults(),
        };
        Store { data, path }
    }

    pub fn save(&self) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_string_pretty(&self.data).map_err(io::Error::other)?;
        // Write to a temp file first so a crash cannot leave a half-written library.
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &self.path)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The zikr being counted: the selected one, or the first if that was removed.
    pub fn selected_zikr(&self) -> Option<&Zikr> {
        self.data
            .selected
            .and_then(|id| self.data.zikrs.iter().find(|z| z.id == id))
            .or_else(|| self.data.zikrs.first())
    }

    pub fn select(&mut self, id: u64) {
        self.data.selected = Some(id);
    }

    pub fn add_zikr(&mut self, title: &str, text: &str) -> Option<u64> {
        let id = self.data.add(title, text)?;
        self.data.selected = Some(id);
        Some(id)
    }

    /// Remove a zikr from the library. Its past counts stay in the totals.
    pub fn remove_zikr(&mut self, id: u64) {
        self.data.zikrs.retain(|z| z.id != id);
        if self.data.selected == Some(id) {
            self.data.selected = self.data.zikrs.first().map(|z| z.id);
        }
    }

    pub fn count(&mut self, zikr_id: u64, date: &str) {
        *self
            .data
            .counts
            .entry(date.to_string())
            .or_default()
            .entry(zikr_id)
            .or_default() += 1;
    }

    /// Take back one count from `date`. Returns false if there was none.
    pub fn undo(&mut self, zikr_id: u64, date: &str) -> bool {
        let Some(day) = self.data.counts.get_mut(date) else {
            return false;
        };
        let Some(n) = day.get_mut(&zikr_id) else {
            return false;
        };
        if *n == 0 {
            return false;
        }
        *n -= 1;
        if *n == 0 {
            day.remove(&zikr_id);
        }
        if day.is_empty() {
            self.data.counts.remove(date);
        }
        true
    }

    pub fn today_count(&self, zikr_id: u64, date: &str) -> u64 {
        self.data
            .counts
            .get(date)
            .and_then(|day| day.get(&zikr_id))
            .copied()
            .unwrap_or(0)
    }

    pub fn day_total(&self, date: &str) -> u64 {
        self.data
            .counts
            .get(date)
            .map(|day| day.values().sum())
            .unwrap_or(0)
    }

    pub fn all_time(&self, zikr_id: u64) -> u64 {
        self.data
            .counts
            .values()
            .filter_map(|day| day.get(&zikr_id))
            .sum()
    }

    pub fn all_time_total(&self) -> u64 {
        self.data.counts.values().flat_map(|day| day.values()).sum()
    }

    /// Totals for the last `days` days, newest first, including today.
    pub fn recent_totals(&self, days: u64) -> Vec<(String, u64)> {
        let today = chrono::Local::now().date_naive();
        (0..days)
            .filter_map(|back| today.checked_sub_days(chrono::Days::new(back)))
            .map(|day| {
                let key = day.format("%Y-%m-%d").to_string();
                let total = self.day_total(&key);
                (key, total)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zikr-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("data.json")
    }

    #[test]
    fn fresh_library_has_defaults_and_a_selection() {
        let store = Store::open(temp_path("fresh"));
        assert_eq!(store.data.zikrs.len(), 6);
        assert!(store.selected_zikr().is_some());
    }

    #[test]
    fn counts_add_up_per_day_and_all_time() {
        let mut store = Store::open(temp_path("counts"));
        let id = store.data.zikrs[0].id;
        for _ in 0..3 {
            store.count(id, "2026-12-12");
        }
        for _ in 0..2 {
            store.count(id, "2026-12-13");
        }
        assert_eq!(store.today_count(id, "2026-12-13"), 2);
        assert_eq!(store.day_total("2026-12-13"), 2);
        assert_eq!(store.day_total("2026-12-12"), 3);
        assert_eq!(store.all_time(id), 5);
        assert_eq!(store.all_time_total(), 5);
    }

    #[test]
    fn undo_takes_back_one_count_from_that_day() {
        let mut store = Store::open(temp_path("undo"));
        let id = store.data.zikrs[0].id;
        assert!(!store.undo(id, "2026-12-13"));
        store.count(id, "2026-12-13");
        assert!(store.undo(id, "2026-12-13"));
        assert_eq!(store.all_time(id), 0);
        assert!(store.data.counts.is_empty());
    }

    #[test]
    fn removing_a_zikr_keeps_its_history_in_totals() {
        let mut store = Store::open(temp_path("remove"));
        let id = store.data.zikrs[0].id;
        store.count(id, "2026-12-13");
        store.remove_zikr(id);
        assert!(store.data.zikrs.iter().all(|z| z.id != id));
        assert_eq!(store.all_time_total(), 1);
    }

    #[test]
    fn added_zikr_is_selected_and_blank_text_is_refused() {
        let mut store = Store::open(temp_path("add"));
        assert!(store.add_zikr("x", "   ").is_none());
        let id = store.add_zikr("", "Ya Allah").unwrap();
        assert_eq!(store.selected_zikr().unwrap().id, id);
        assert_eq!(store.selected_zikr().unwrap().title, "Ya Allah");
    }

    #[test]
    fn save_and_reopen_keeps_library_and_counts() {
        let path = temp_path("roundtrip");
        let mut store = Store::open(path.clone());
        let id = store.data.zikrs[1].id;
        store.count(id, "2026-12-13");
        store.save().unwrap();
        let reopened = Store::open(path);
        assert_eq!(reopened.data.zikrs.len(), 6);
        assert_eq!(reopened.all_time(id), 1);
    }
}
