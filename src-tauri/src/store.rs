//! Loads and saves everything in one folder: `daten.json` and the pictures.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::lang::tr;
use crate::model::{Data, Entry, Kind};

pub struct Store {
    folder: PathBuf,
    pub data: Data,
}

impl Store {
    /// Opens the folder. A file that cannot be read is put aside and not overwritten; the message
    /// says so.
    pub fn open(folder: &Path) -> Result<(Store, Option<String>), String> {
        fs::create_dir_all(folder.join("images")).map_err(|e| {
            tr!(
                "Der Ordner {} lässt sich nicht anlegen: {e}",
                "The folder {} cannot be created: {e}",
                folder.display()
            )
        })?;
        let path = folder.join("daten.json");
        let mut notice = None;
        let data = match fs::read(&path) {
            Ok(text) => serde_json::from_slice(&text).unwrap_or_else(|e| {
                let aside = folder.join("daten.defekt.json");
                let _ = fs::rename(&path, &aside);
                notice = Some(tr!(
                    "Die gespeicherten Profile waren nicht lesbar ({e}). Die Datei liegt jetzt als \
                     daten.defekt.json im selben Ordner.",
                    "The saved profiles could not be read ({e}). The file is now called \
                     daten.defekt.json in the same folder."
                ));
                first_start()
            }),
            Err(e) if e.kind() == ErrorKind::NotFound => first_start(),
            // Starting empty here would overwrite the profiles with the next change.
            Err(e) => {
                return Err(tr!(
                    "{} lässt sich nicht lesen: {e}",
                    "{} cannot be read: {e}",
                    path.display()
                ))
            }
        };
        Ok((Store { folder: folder.to_path_buf(), data }, notice))
    }

    /// Read on its own, because it is needed before anything else is set up.
    pub fn wants_admin(folder: &Path) -> bool {
        let data = fs::read(folder.join("daten.json")).ok();
        data.and_then(|text| serde_json::from_slice::<Data>(&text).ok())
            .is_some_and(|data| data.settings.as_admin)
    }

    pub fn save(&self) -> Result<(), String> {
        let failed = |e: std::io::Error| {
            tr!("Speichern hat nicht geklappt: {e}", "Saving did not work: {e}")
        };
        let text = serde_json::to_string(&self.data).expect("the data is plain");
        // Written next to it first, so a crash never leaves half a file.
        let draft = self.folder.join("daten.json.neu");
        fs::write(&draft, text).map_err(failed)?;
        fs::rename(&draft, self.folder.join("daten.json")).map_err(failed)
    }

    pub fn image_path(&self, id: &str) -> Result<PathBuf, String> {
        // The id becomes a file name and comes from the window.
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(tr!("Diese Bildkennung ist ungültig.", "This image id is not valid."));
        }
        Ok(self.folder.join("images").join(format!("{id}.png")))
    }

    pub fn put(&mut self, entry: Entry) -> Result<(), String> {
        fn upsert<T>(list: &mut Vec<T>, item: T, same: impl Fn(&T, &T) -> bool) {
            match list.iter_mut().find(|old| same(old, &item)) {
                Some(old) => *old = item,
                None => list.push(item),
            }
        }
        let data = &mut self.data;
        match entry.checked() {
            Entry::Clicker(item) => upsert(&mut data.clickers, item, |a, b| a.id == b.id),
            Entry::Macro(item) => upsert(&mut data.macros, item, |a, b| a.id == b.id),
            Entry::Script(item) => upsert(&mut data.scripts, item, |a, b| a.id == b.id),
            Entry::Afk(item) => upsert(&mut data.afks, item, |a, b| a.id == b.id),
            Entry::Image(item) => upsert(&mut data.images, item, |a, b| a.id == b.id),
            Entry::Trigger(item) => upsert(&mut data.triggers, item, |a, b| a.id == b.id),
        }
        self.save()
    }

    pub fn remove(&mut self, kind: Kind, id: &str) -> Result<(), String> {
        let data = &mut self.data;
        match kind {
            Kind::Clicker => data.clickers.retain(|i| i.id != id),
            Kind::Macro => data.macros.retain(|i| i.id != id),
            Kind::Script => data.scripts.retain(|i| i.id != id),
            Kind::Afk => data.afks.retain(|i| i.id != id),
            Kind::Trigger => data.triggers.retain(|i| i.id != id),
        }
        self.save()
    }

    pub fn remove_image(&mut self, id: &str) -> Result<(), String> {
        let path = self.image_path(id)?;
        self.data.images.retain(|i| i.id != id);
        self.save()?;
        let _ = fs::remove_file(path);
        Ok(())
    }
}

/// Until 0.5 the app was called Klickwerk. Its profiles come along once; the old folder stays as
/// it is.
pub fn take_over(old: &Path, new: &Path) -> std::io::Result<()> {
    let (from, to) = (old.join("daten.json"), new.join("daten.json"));
    if to.exists() || !from.exists() {
        return Ok(());
    }
    let images = new.join("images");
    fs::create_dir_all(&images)?;
    match fs::read_dir(old.join("images")) {
        Ok(files) => {
            for file in files {
                let file = file?;
                fs::copy(file.path(), images.join(file.file_name()))?;
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    // Last and in one step, because from then on only the new folder counts.
    let draft = new.join("daten.json.neu");
    fs::copy(from, &draft)?;
    fs::rename(draft, to)
}

fn first_start() -> Data {
    let clicker = crate::model::Clicker {
        id: new_id(),
        name: tr!("Klicker 1", "Clicker 1"),
        hotkey: Some("f6".into()),
        ..Default::default()
    };
    Data { clickers: vec![clicker], ..Default::default() }
}

pub fn new_id() -> String {
    format!("{:016x}", fastrand::u64(..))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Script;

    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Folder {
            Folder(std::env::temp_dir().join(format!("nestclick-test-{}", new_id())))
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn everything_is_there_again_after_a_restart() {
        let folder = Folder::new();
        let (mut store, _) = Store::open(&folder.0).unwrap();
        assert_eq!(store.data.clickers[0].hotkey.as_deref(), Some("f6"));
        let script = Script { id: "s1".into(), name: "Test".into(), ..Default::default() };
        store.put(Entry::Script(script.clone())).unwrap();
        store.put(Entry::Script(Script { text: "click".into(), ..script })).unwrap();

        let (mut again, notice) = Store::open(&folder.0).unwrap();
        assert_eq!(notice, None);
        assert_eq!(again.data, store.data);
        assert_eq!(again.data.scripts.len(), 1);
        assert_eq!(again.data.scripts[0].text, "click");
        again.remove(Kind::Script, "s1").unwrap();
        assert!(Store::open(&folder.0).unwrap().0.data.scripts.is_empty());
    }

    #[test]
    fn the_click_test_keeps_its_bests() {
        let folder = Folder::new();
        fs::create_dir_all(&folder.0).unwrap();
        // A file from before 0.7.
        fs::write(folder.0.join("daten.json"), r#"{"settings":{"theme":"light"}}"#).unwrap();
        let (mut store, notice) = Store::open(&folder.0).unwrap();
        assert_eq!((notice, store.data.click_test.seconds), (None, 5));

        let json = r#"{"seconds":10,"bests":{"5":42,"10":80}}"#;
        store.data.click_test = serde_json::from_str(json).unwrap();
        store.save().unwrap();
        let again = Store::open(&folder.0).unwrap().0.data;
        assert_eq!(again.click_test, store.data.click_test);
        assert_eq!(again.click_test.bests[&10], 80);
        assert_eq!(serde_json::to_string(&again.click_test).unwrap(), json);
        assert_eq!(again.settings.theme, "light");
    }

    #[test]
    fn a_broken_file_is_kept_aside() {
        let folder = Folder::new();
        fs::create_dir_all(&folder.0).unwrap();
        fs::write(folder.0.join("daten.json"), "{ kaputt").unwrap();
        let (store, notice) = Store::open(&folder.0).unwrap();
        assert!(notice.is_some());
        store.save().unwrap();
        let aside = fs::read_to_string(folder.0.join("daten.defekt.json")).unwrap();
        assert_eq!(aside, "{ kaputt");
    }

    #[test]
    fn the_profiles_from_klickwerk_come_along_once() {
        let (old, new) = (Folder::new(), Folder::new());
        // Nothing to bring along: the first start is an ordinary one.
        take_over(&old.0, &new.0).unwrap();
        assert!(!new.0.exists());

        let script = |text: &str| Script { id: "s1".into(), text: text.into(), ..Default::default() };
        let (mut store, _) = Store::open(&old.0).unwrap();
        store.put(Entry::Script(script("click"))).unwrap();
        fs::write(store.image_path("0a").unwrap(), "png").unwrap();
        take_over(&old.0, &new.0).unwrap();
        let (mut moved, notice) = Store::open(&new.0).unwrap();
        assert_eq!((notice, &moved.data), (None, &store.data));
        assert_eq!(fs::read_to_string(moved.image_path("0a").unwrap()).unwrap(), "png");

        // What changes afterwards stays, on both sides.
        moved.put(Entry::Script(script("wait 1s"))).unwrap();
        take_over(&old.0, &new.0).unwrap();
        assert_eq!(Store::open(&new.0).unwrap().0.data.scripts[0].text, "wait 1s");
        assert_eq!(Store::open(&old.0).unwrap().0.data.scripts[0].text, "click");
    }

    #[test]
    fn image_ids_cannot_leave_the_folder() {
        let folder = Folder::new();
        let (store, _) = Store::open(&folder.0).unwrap();
        assert!(store.image_path("0a-1b").is_ok());
        for wrong in ["", "../x", "a/b", "c:\\x", "a.b"] {
            assert!(store.image_path(wrong).is_err(), "{wrong}");
        }
    }
}
