//! Automatic points belong to an explicitly chosen player slot. Test seeds
//! and direct tool sessions never write or resume automatic points.
use super::{
    CONTROL, Failure, NativeStore, PAGE, Result, SaveDetails, SaveImage, acceptable, context,
};
use crate::summary::{self, Interruption};
use sha2::{Digest, Sha256};
use sky_saves::Format;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoStatus {
    #[default]
    Idle,
    Saving,
    Saved,
    Failed,
}

pub(super) struct Session {
    player: bool,
    restricted: bool,
    initial: Option<SaveDetails>,
    manual: Option<SaveDetails>,
    /// Only an initial automatic dungeon image can consume an interruption.
    before_resume: Option<[u8; 32]>,
}

fn outside_control(image: &SaveImage) -> [u8; 32] {
    Sha256::new()
        .chain_update(&image.raw()[..CONTROL])
        .chain_update(&image.raw()[CONTROL + PAGE..])
        .finalize()
        .into()
}

fn restricted(image: &SaveImage) -> bool {
    matches!(
        summary::read(image.raw()).interruption,
        Interruption::Active | Interruption::Unknown
    )
}

impl Session {
    pub fn new(player: bool, initial: Option<SaveDetails>, image: Option<&SaveImage>) -> Self {
        let resume_dungeon = initial.as_ref().is_some_and(|s| s.dungeon.is_some());
        Self {
            player,
            restricted: player && initial.is_none() && image.is_some_and(restricted),
            initial,
            before_resume: image.filter(|_| resume_dungeon).map(outside_control),
            manual: None,
        }
    }

    pub fn control_only(&mut self, image: &SaveImage, last: Option<(usize, usize)>) -> bool {
        let consumed = last == Some((CONTROL, PAGE))
            && self
                .before_resume
                .is_some_and(|digest| digest == outside_control(image));
        if consumed {
            // These observations belong to the private load, not a future
            // save that happens to be the next completed native write.
            self.manual = None;
        }
        consumed
    }

    pub fn native_write(&mut self, image: &SaveImage) -> Vec<u8> {
        self.before_resume = None;
        self.restricted = self.player && restricted(image);
        self.manual
            .take()
            .filter(|details| details.matches_image(image))
            .and_then(|details| encode(&details))
            .unwrap_or_default()
    }
}

fn encode(details: &SaveDetails) -> Option<Vec<u8>> {
    let bytes = details.encode();
    (bytes.len() <= 1024 && SaveDetails::decode(&bytes).as_ref() == Some(details)).then_some(bytes)
}

pub(super) fn verified(image: &SaveImage, details: &SaveDetails, fingerprint: [u8; 32]) -> bool {
    image.format() == Format::Raw
        && acceptable(image, context(fingerprint))
        && details.matches_image(image)
}

fn prepare(
    image: SaveImage,
    details: SaveDetails,
    fingerprint: [u8; 32],
) -> Option<(SaveImage, Vec<u8>)> {
    let bytes = encode(&details)?;
    verified(&image, &details, fingerprint).then_some((image, bytes))
}

impl NativeStore {
    pub fn autosave_enabled(&self) -> bool {
        self.automatic.player && !self.automatic.restricted
    }

    pub fn initial_auto(&self) -> Option<&SaveDetails> {
        self.automatic.initial.as_ref()
    }

    pub fn set_manual_details(&mut self, details: SaveDetails) {
        if self.automatic.player {
            self.automatic.manual = Some(details);
        }
    }

    pub fn auto_status(&self) -> AutoStatus {
        self.writer.status
    }

    pub fn auto_revision(&self) -> u64 {
        self.writer.event
    }

    pub fn save_automatic(&mut self, image: SaveImage, details: SaveDetails) -> Result<()> {
        if !self.autosave_enabled() {
            return Err(Failure::WrongSession);
        }
        let Some(prepared) = prepare(image, details, self.fingerprint) else {
            self.writer.notice(AutoStatus::Failed);
            return Err(Failure::InvalidNativeData);
        };
        self.enqueue_auto(move || Some(prepared))
    }

    /// The job owns isolated, immutable inputs. Serialization and validation
    /// run on the slot writer, without borrowing the live guest.
    pub(crate) fn prepare_automatic(
        &mut self,
        job: impl FnOnce() -> Option<(SaveImage, SaveDetails)> + Send + 'static,
    ) -> Result<()> {
        if !self.autosave_enabled() {
            return Err(Failure::WrongSession);
        }
        let fingerprint = self.fingerprint;
        self.enqueue_auto(move || {
            let (image, details) = job()?;
            prepare(image, details, fingerprint)
        })
    }

    fn enqueue_auto(
        &mut self,
        job: impl FnOnce() -> Option<(SaveImage, Vec<u8>)> + Send + 'static,
    ) -> Result<()> {
        let result = self.writer.automatic(Box::new(job));
        if result.is_err() {
            self.writer.notice(AutoStatus::Failed);
        }
        result
    }
}
