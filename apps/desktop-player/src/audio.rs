//! Single-owner WinMM worker. The simulation owns time and mixing.
//! Never read WHDR_DONE concurrently: only successful unprepare restores
//! ownership of a packet, even when the driver reports an error on reset.
use std::cell::UnsafeCell;
use std::rc::Rc;
use windows_sys::Win32::Media::{
    Audio::{WAVE_FORMAT_PCM, WAVEFORMATEX, WAVEHDR, WAVERR_STILLPLAYING},
    MMSYSERR_NOERROR,
};

const CAPACITY: usize = 4;
const SAMPLES: usize = 2 * 1024;
mod route;
pub use route::Audio;

fn format(rate: u32) -> Option<WAVEFORMATEX> {
    matches!(rate, 32_768 | 48_000).then(|| WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 2,
        nSamplesPerSec: rate,
        nAvgBytesPerSec: 4 * rate,
        nBlockAlign: 4,
        wBitsPerSample: 16,
        cbSize: 0,
    })
}

// Rc gives the driver a stable address even if the Audio owner moves.
// The header belongs to the driver while prepared. It may be modified
// asynchronously. The PCM payload is read-only throughout that interval.
#[repr(C, align(8))]
struct Packet {
    header: UnsafeCell<WAVEHDR>,
    pcm: [i16; SAMPLES],
}

struct Slot {
    packet: Rc<Packet>,
    prepared: bool,
}

impl Slot {
    fn new() -> Self {
        Self {
            packet: Rc::new(Packet {
                header: UnsafeCell::new(WAVEHDR::default()),
                pcm: [0; SAMPLES],
            }),
            prepared: false,
        }
    }

    fn release(&mut self, device: &mut impl Device) -> u32 {
        if self.prepared {
            let result = device.unprepare(&self.packet);
            self.prepared = result != MMSYSERR_NOERROR;
            result
        } else {
            MMSYSERR_NOERROR
        }
    }

    fn prepare(&mut self, device: &mut impl Device, samples: &[i16]) -> bool {
        if self.prepared {
            return false;
        }
        let Some(packet) = Rc::get_mut(&mut self.packet) else {
            return false;
        };
        packet.pcm[..samples.len()].copy_from_slice(samples);
        *packet.header.get_mut() = WAVEHDR {
            lpData: packet.pcm.as_ptr().cast::<u8>().cast_mut(),
            dwBufferLength: size_of_val(samples) as u32,
            ..WAVEHDR::default()
        };
        self.prepared = device.prepare(&self.packet) == MMSYSERR_NOERROR;
        self.prepared
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        if self.prepared {
            // Fail closed on refused cleanup: retain this one fixed allocation
            // for the process lifetime rather than freeing driver-owned memory.
            std::mem::forget(Rc::clone(&self.packet));
        }
    }
}

trait Device {
    fn prepare(&mut self, packet: &Packet) -> u32;
    fn write(&mut self, packet: &Packet) -> u32;
    fn unprepare(&mut self, packet: &Packet) -> u32;
    fn reset(&mut self) -> u32;
    fn close(&mut self) -> u32;
}

struct Queue<D: Device> {
    device: D,
    slots: [Slot; CAPACITY],
    next: usize,
    failed: bool,
    closed: bool,
}

impl<D: Device> Queue<D> {
    fn new(device: D) -> Self {
        Self {
            device,
            slots: std::array::from_fn(|_| Slot::new()),
            next: 0,
            failed: false,
            closed: false,
        }
    }

    #[cfg(test)]
    fn submit(&mut self, samples: &[i16]) -> bool {
        self.submit_if(samples, || true)
    }

    fn submit_if(&mut self, samples: &[i16], fresh: impl Fn() -> bool) -> bool {
        if self.failed || !samples.len().is_multiple_of(2) {
            return false;
        }
        // The guest ring holds at most 4096 stereo frames. Never wait for a
        // slot or carry a pending tail over to a future simulation step.
        let start = samples.len().saturating_sub(CAPACITY * SAMPLES);
        for chunk in samples[start..].chunks(SAMPLES) {
            let slot = &mut self.slots[self.next];
            match slot.release(&mut self.device) {
                WAVERR_STILLPLAYING => return false,
                MMSYSERR_NOERROR if slot.prepare(&mut self.device, chunk) => {
                    // A reset or expiration can race a slow driver even after
                    // open. Never write a batch known to be stale at handoff.
                    if !fresh() {
                        self.failed = slot.release(&mut self.device) != MMSYSERR_NOERROR;
                        return false;
                    }
                    if self.device.write(&slot.packet) != MMSYSERR_NOERROR {
                        self.failed = true;
                        return false;
                    }
                    self.next = (self.next + 1) % CAPACITY;
                }
                _ => {
                    self.failed = true;
                    return false;
                }
            }
        }
        true
    }

    fn clear(&mut self) {
        self.failed |= self.device.reset() != MMSYSERR_NOERROR;
        for slot in &mut self.slots {
            self.failed |= slot.release(&mut self.device) != MMSYSERR_NOERROR;
        }
        self.next = 0;
    }

    fn shutdown(&mut self) -> bool {
        self.clear();
        self.closed = true;
        // A refused close or a retained header precludes opening a successor.
        // This bounds failure-path retention to one device and CAPACITY slots.
        self.device.close() == MMSYSERR_NOERROR && self.slots.iter().all(|s| !s.prepared)
    }
}

impl<D: Device> Drop for Queue<D> {
    fn drop(&mut self) {
        if !self.closed {
            self.shutdown();
        }
    }
}

#[allow(unsafe_code)]
mod native {
    use super::*;
    use windows_sys::Win32::Media::Audio::{
        CALLBACK_NULL, HWAVEOUT, WAVE_MAPPER, waveOutClose, waveOutOpen, waveOutPrepareHeader,
        waveOutReset, waveOutUnprepareHeader, waveOutWrite,
    };

    pub(super) struct Output(HWAVEOUT);
    const SIZE: u32 = size_of::<WAVEHDR>() as u32;

    impl Output {
        pub(super) fn open(format: &WAVEFORMATEX) -> Option<Self> {
            let mut handle = std::ptr::null_mut();
            // SAFETY: this thread lends valid handle storage and a complete
            // PCM descriptor for the call. No callback, instance pointer or
            // synchronous device is requested. Only the Queue owns the handle.
            let status =
                unsafe { waveOutOpen(&mut handle, WAVE_MAPPER, format, 0, 0, CALLBACK_NULL) };
            (status == MMSYSERR_NOERROR && !handle.is_null()).then_some(Self(handle))
        }
    }

    impl Device for Output {
        fn prepare(&mut self, packet: &Packet) -> u32 {
            // SAFETY: the owner thread initialized the idle header, buffer
            // pointer and exact byte count. Slot retains both until unprepare.
            unsafe { waveOutPrepareHeader(self.0, packet.header.get(), SIZE) }
        }

        fn write(&mut self, packet: &Packet) -> u32 {
            // SAFETY: prepare succeeded on this handle. WinMM can modify the
            // header through UnsafeCell and read the payload until returned.
            unsafe { waveOutWrite(self.0, packet.header.get(), SIZE) }
        }

        fn unprepare(&mut self, packet: &Packet) -> u32 {
            // SAFETY: same handle, pointer and length as prepare. No access
            // to the header or mutation of PCM while ownership is unresolved.
            unsafe { waveOutUnprepareHeader(self.0, packet.header.get(), SIZE) }
        }

        fn reset(&mut self) -> u32 {
            // SAFETY: only the owner thread manages the open stream.
            unsafe { waveOutReset(self.0) }
        }

        fn close(&mut self) -> u32 {
            // SAFETY: called once in Queue::shutdown, after reset and attempted
            // unprepare of every slot. No subsequent call uses this handle.
            unsafe { waveOutClose(self.0) }
        }
    }
}

#[cfg(test)]
mod tests;
