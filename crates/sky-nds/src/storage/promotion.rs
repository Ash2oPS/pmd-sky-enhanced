//! Explicit, offline adoption of an existing private playthrough.
//! Never called by player startup or by a guest save.
use super::{
    Failure, Machine, NativeStore, Result, Slot, StoreError, acceptable, check_trial, context,
};
use std::fs;
use std::path::Path;

/// Copy the verified current trial into an empty main slot, then switch.
/// Both writers are excluded throughout. The only removed file is the
/// selector, which must have a separate, identical, retained origin.
/// A crash before selection can be resumed iff main has the exact image.
pub fn promote_trial(root: &Path, fingerprint: [u8; 32], expected: u64) -> Result<()> {
    let id = context(fingerprint);
    let source = Slot::open(root, "local", "trial", id)?;
    if expected == 0 || source.history()?.first() != Some(&expected) {
        return Err(Failure::WrongSession);
    }
    let seed = check_trial(&root.join("trial-origin.sav"))?;
    let marker = root.join("trial.sav");
    if check_trial(&marker)?.raw() != seed.raw() || source.load(1)?.raw() != seed.raw() {
        return Err(Failure::WrongSession);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let a = marker.symlink_metadata().map_err(StoreError::from)?;
        let b = root
            .join("trial-origin.sav")
            .symlink_metadata()
            .map_err(StoreError::from)?;
        if a.dev() != b.dev() || a.ino() != b.ino() {
            return Err(Failure::WrongSession);
        }
    }
    let image = source.load(expected)?;
    if !acceptable(&image, id) {
        return Err(Failure::InvalidNativeData);
    }
    let mut main = Slot::open(root, "local", "main", id)?;
    if main.has_automatic()? {
        return Err(Failure::WrongSession);
    }
    match main.history()?.as_slice() {
        [] => {
            if main.commit(&image)? != 1 {
                return Err(Failure::WrongSession);
            }
        }
        [1] => (),
        _ => return Err(Failure::WrongSession),
    }
    if main.load(1)?.raw() != image.raw() {
        return Err(Failure::WrongSession);
    }
    // Ensure a resumed, formerly unconfirmed publication is durable before
    // changing the startup route. The generation itself is immutable.
    #[cfg(unix)]
    fs::File::open(root.join("profiles/local/saves/main"))
        .and_then(|dir| dir.sync_all())
        .map_err(StoreError::from)?;
    fs::remove_file(marker).map_err(StoreError::from)?;
    #[cfg(unix)]
    fs::File::open(root)
        .and_then(|dir| dir.sync_all())
        .map_err(StoreError::from)?;
    Ok(())
}

/// Cold-open through the same selector as the player without executing even
/// one guest instruction. A quicksave must not be consumed by verification.
pub fn verify_promotion(root: &Path, machine: &mut Machine, expected: u64) -> Result<()> {
    if expected == 0
        || root
            .join("trial.sav")
            .try_exists()
            .map_err(StoreError::from)?
    {
        return Err(Failure::WrongSession);
    }
    let source = Slot::open(root, "local", "trial", context(machine.fingerprint()))?;
    if source.history()?.first() != Some(&expected) {
        return Err(Failure::WrongSession);
    }
    let save = source.load(expected)?;
    let store = NativeStore::selected(root, machine)?;
    if store.generation() != 1 || store.dirty() || machine.save() != save.raw() {
        return Err(Failure::InvalidNativeData);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::tests::sample;
    const GAME: [u8; 32] = [9; 32];

    fn slot(root: &Path, name: &str) -> Slot {
        Slot::open(root, "local", name, context(GAME)).unwrap()
    }
    fn prepared() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        let mut trial = slot(root, "trial");
        let seed = sample(10);
        let origin = root.join("trial-origin.sav");
        fs::write(&origin, seed.raw()).unwrap();
        fs::hard_link(origin, root.join("trial.sav")).unwrap();
        trial.commit(&seed).unwrap();
        trial.commit(&sample(30)).unwrap();
        d
    }
    #[test]
    fn only_latest_verified_progress_becomes_main_and_can_advance() {
        let d = prepared();
        let root = d.path();
        promote_trial(root, GAME, 2).unwrap();
        assert!(!root.join("trial.sav").exists());
        assert_eq!(
            check_trial(&root.join("trial-origin.sav")).unwrap().raw(),
            sample(10).raw()
        );
        let mut main = slot(root, "main");
        assert_eq!(main.history().unwrap(), [1]);
        assert_eq!(main.latest().unwrap().raw(), sample(30).raw());
        main.commit(&sample(40)).unwrap();
        drop(main);
        assert!(promote_trial(root, GAME, 2).is_err());
        assert_eq!(slot(root, "main").latest().unwrap().raw(), sample(40).raw());
        let trial = slot(root, "trial");
        assert_eq!(trial.history().unwrap(), [2, 1]);
        assert_eq!(trial.load(1).unwrap().raw(), sample(10).raw());
        assert_eq!(trial.load(2).unwrap().raw(), sample(30).raw());
    }

    #[test]
    fn busy_stale_wrong_context_and_damaged_sources_never_select_main() {
        let d = prepared();
        let root = d.path();
        for name in ["main", "trial"] {
            let _open = slot(root, name);
            assert!(promote_trial(root, GAME, 2).is_err());
        }
        for g in [0, 1, 3, u64::MAX] {
            assert!(promote_trial(root, GAME, g).is_err());
        }
        assert!(promote_trial(root, [1; 32], 2).is_err());
        let mut bad = sample(31).raw().to_vec();
        bad[40] ^= 1;
        slot(root, "trial")
            .commit(&super::super::SaveImage::parse(&bad).unwrap())
            .unwrap();
        assert!(promote_trial(root, GAME, 3).is_err());
        assert!(root.join("trial.sav").exists());
        assert!(slot(root, "main").history().unwrap().is_empty());
    }

    #[test]
    fn a_private_auto_before_the_first_normal_save_already_owns_main() {
        let d = prepared();
        let root = d.path();
        slot(root, "main")
            .commit_automatic(&sample(17), &[7], 0)
            .unwrap();
        assert!(matches!(
            promote_trial(root, GAME, 2),
            Err(Failure::WrongSession)
        ));
        assert!(root.join("trial.sav").exists());
        let main = slot(root, "main");
        assert!(main.history().unwrap().is_empty());
        assert!(main.automatic().unwrap().unwrap().image.raw() == sample(17).raw());
        assert_eq!(slot(root, "trial").history().unwrap(), [2, 1]);
    }

    #[test]
    fn resume_only_the_identical_first_publication() {
        for (prior, second) in [(30, false), (30, true), (55, false)] {
            let d = prepared();
            let root = d.path();
            let mut main = slot(root, "main");
            main.commit(&sample(prior)).unwrap();
            if second {
                main.commit(&sample(30)).unwrap();
            }
            let generations = main.history().unwrap();
            drop(main);
            let accepted = prior == 30 && !second;
            assert_eq!(promote_trial(root, GAME, 2).is_ok(), accepted);
            assert_eq!(root.join("trial.sav").exists(), !accepted);
            assert_eq!(slot(root, "main").history().unwrap(), generations);
            assert_eq!(
                slot(root, "main").load(1).unwrap().raw(),
                sample(prior).raw()
            );
        }
    }
}
