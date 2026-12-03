use include_dir::{include_dir, Dir};
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::PathBuf};

static BUNDLED: Dir = include_dir!("$CARGO_MANIFEST_DIR/lessons");

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Book {
    Guide,
    Pic,
    Arduino,
}
#[derive(Deserialize)]
pub struct Lesson {
    pub book: Book,
    pub number: String,
    tr_title: String,
    en_title: String,
    tr: String,
    en: String,
    detail_tr: String,
    detail_en: String,
    pub code: Option<String>,
}
impl Lesson {
    pub fn title(&self, tr: bool) -> &str {
        if tr {
            &self.tr_title
        } else {
            &self.en_title
        }
    }
    pub fn body(&self, tr: bool) -> &str {
        if tr {
            &self.tr
        } else {
            &self.en
        }
    }
    pub fn detail(&self, tr: bool) -> &str {
        if tr {
            &self.detail_tr
        } else {
            &self.detail_en
        }
    }
    pub fn matches(&self, q: &str) -> bool {
        let q = q.to_lowercase();
        [
            &self.tr_title,
            &self.en_title,
            &self.tr,
            &self.en,
            &self.detail_tr,
            &self.detail_en,
        ]
        .iter()
        .any(|s| s.to_lowercase().contains(&q))
    }
}
pub fn directory() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("lessons"))
}
pub fn load() -> (Vec<Lesson>, Vec<String>) {
    let mut pages = BTreeMap::new();
    let mut errors = Vec::new();
    let mut insert = |name: String, data: Result<Vec<u8>, String>| match data
        .and_then(|bytes| serde_json::from_slice::<Lesson>(&bytes).map_err(|e| e.to_string()))
    {
        Ok(page) => {
            pages.insert((page.book, page.number.clone()), page);
        }
        Err(e) => errors.push(format!("{name}: {e}")),
    };
    for file in BUNDLED.files() {
        insert(
            file.path().display().to_string(),
            Ok(file.contents().to_vec()),
        );
    }
    if let Some(dir) = directory().filter(|p| p.exists()) {
        match fs::read_dir(dir) {
            Ok(entries) => {
                let mut paths: Vec<_> = entries
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "json"))
                    .collect();
                paths.sort();
                for path in paths {
                    insert(
                        path.display().to_string(),
                        fs::read(path).map_err(|e| e.to_string()),
                    );
                }
            }
            Err(e) => errors.push(e.to_string()),
        }
    }
    (pages.into_values().collect(), errors)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shipped_pages() {
        let (pages, errors) = load();
        assert!(errors.is_empty());
        assert!(pages
            .iter()
            .any(|p| p.book == Book::Arduino && p.matches("USBasp")));
        for p in pages {
            if let Some(src) = p.code {
                assert!(
                    rustpic::build(&src, rustpic::TARGET, rustpic::CLOCK_HZ).is_ok(),
                    "{}",
                    p.en_title
                );
            }
        }
    }
}
