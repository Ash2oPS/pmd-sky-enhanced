//! Optional, read-only comparisons against a documented editor layout.
//! See EXP-0009 for the source of each interval and the limits of the evidence.

use super::SaveImage;

#[cfg(test)]
mod tests;

/// Supplied by the caller, never inferred from an external container.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ChecksumProfile {
    /// Also used for unknown regions, other revisions and modified layouts.
    #[default]
    Unknown,
    /// Only for an independently established, unmodified C2SP revision 0 profile.
    /// The context must match the one used to open the originating slot, if any.
    EuropeanBaseRev0 { context_sha256: [u8; 32] },
}

/// Arithmetic comparison only. No status certifies the contents or selects a save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionChecksum {
    Matches,
    Differs,
    /// The whole interval, including its first word, is zero or erased (0xff).
    /// This does not establish whether the game considers the region unused.
    Blank,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksumReport {
    /// No supported layout or a mismatch with the recorded slot context.
    Undetermined,
    Compared {
        first: RegionChecksum,
        second: RegionChecksum,
        quicksave: RegionChecksum,
    },
}

impl SaveImage {
    /// Compare three independent sums without inspecting or changing the container tail.
    /// An external image has no recorded context. The caller must establish its
    /// provenance separately. Neither a match nor a difference authorizes an edit.
    #[must_use]
    pub fn compare_checksums(&self, profile: ChecksumProfile) -> ChecksumReport {
        let ChecksumProfile::EuropeanBaseRev0 { context_sha256 } = profile else {
            return ChecksumReport::Undetermined;
        };
        if self.origin_context.is_some_and(|id| id != context_sha256) {
            return ChecksumReport::Undetermined;
        }

        // The raw view is always 128 KiB. Gaps are deliberately outside the checks.
        let raw = self.raw();
        ChecksumReport::Compared {
            first: compare(&raw[..0xb65c]),
            second: compare(&raw[0xc800..0x17e5c]),
            quicksave: compare(&raw[0x19000..0x1e800]),
        }
    }
}

fn compare(region: &[u8]) -> RegionChecksum {
    // All three private intervals are nonempty and word aligned.
    let (words, tail) = region.as_chunks::<4>();
    debug_assert!(tail.is_empty());
    let stored = u32::from_le_bytes(words[0]);
    let mut blank = matches!(stored, 0 | u32::MAX);
    let mut sum = 0u32;
    for &bytes in &words[1..] {
        let word = u32::from_le_bytes(bytes);
        blank &= word == stored;
        sum = sum.wrapping_add(word);
    }
    if blank {
        RegionChecksum::Blank
    } else if sum == stored {
        RegionChecksum::Matches
    } else {
        RegionChecksum::Differs
    }
}
