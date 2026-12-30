//! Offline maintenance bridge for a debuggable build. Never part of the APK.
//! The caller launches a private app_process under the existing package UID.
#[cfg(target_os = "android")]
mod android {
    use jni_sys::{JNIEnv, jclass, jint, jlong};
    use sky_nds::{boot::Cartridge, machine::Machine, storage};
    use std::{fs, path::Path};

    fn run(steps: jlong, mode: jint) -> Result<(), Box<dyn std::error::Error>> {
        let expected = u64::try_from(steps)?;
        if expected == 0 || !matches!(mode, 0..=3) {
            return Err("invalid arguments".into());
        }
        let base = std::env::current_dir()?;
        if base != Path::new("/data/user/0/org.skyfoundation.player.preview") {
            return Err("wrong package root".into());
        }
        let root = base.join(if mode < 2 {
            "cache/sky-adoption-proof"
        } else {
            "files"
        });
        if root.canonicalize()? != root || !root.is_dir() {
            return Err("wrong slot root".into());
        }
        let tag = root.join("game.sha256");
        if !tag.symlink_metadata()?.is_file() || tag.metadata()?.len() > 66 {
            return Err("bad identity".into());
        }
        let game = Cartridge::open(&root.join("game.nds"), fs::read_to_string(tag)?.trim())?;
        if mode % 2 == 0 {
            storage::promote_trial(&root, game.fingerprint, expected)?;
        }
        storage::verify_promotion(&root, &mut Machine::new(game), expected)?;
        Ok(())
    }

    // SAFETY: PlayerAdoption.check(long, int) supplies primitives. No borrowed
    // JNI value is dereferenced or retained and no panic crosses the boundary.
    #[unsafe(no_mangle)]
    extern "system" fn Java_org_skyfoundation_player_PlayerAdoption_check(
        _: *mut JNIEnv,
        _: jclass,
        generation: jlong,
        mode: jint,
    ) -> jint {
        match std::panic::catch_unwind(|| run(generation, mode)) {
            Ok(Ok(())) => 0,
            Ok(Err(_)) => 1,
            Err(_) => 2,
        }
    }
}
