//! A fake endpoint with no OS calls. All inputs are short numeric sentinels.
use super::*;
use std::cell::Cell;

#[derive(Default)]
struct Fake {
    prepare_status: u32,
    write_status: u32,
    release_status: u32,
    reset_status: u32,
    writes: usize,
    releases: usize,
    resets: usize,
    closes: Rc<Cell<usize>>,
}

impl Device for Fake {
    fn prepare(&mut self, _: &Packet) -> u32 {
        self.prepare_status
    }
    fn write(&mut self, _: &Packet) -> u32 {
        self.writes += 1;
        self.write_status
    }
    fn unprepare(&mut self, _: &Packet) -> u32 {
        self.releases += 1;
        self.release_status
    }
    fn reset(&mut self) -> u32 {
        self.resets += 1;
        self.reset_status
    }
    fn close(&mut self) -> u32 {
        self.closes.set(self.closes.get() + 1);
        0
    }
}

#[test]
fn both_mixer_rates_use_exact_stereo_pcm() {
    for rate in [32_768, 48_000] {
        let desc = format(rate).unwrap();
        let actual = (
            desc.nSamplesPerSec,
            desc.nAvgBytesPerSec,
            desc.nChannels,
            desc.nBlockAlign,
            desc.wBitsPerSample,
            desc.wFormatTag,
            desc.cbSize,
        );
        assert_eq!(actual, (rate, 4 * rate, 2, 4, 16, 1, 0));
    }
    for rate in [0, 44_100, u32::MAX] {
        assert!(format(rate).is_none());
    }
}

#[test]
fn complete_pairs_and_short_final_packets_keep_length_and_address() {
    let mut queue = Queue::new(Fake::default());
    queue.submit(&[]);
    queue.submit(&[1, 2, 3]);
    assert_eq!(queue.device.writes, 0);
    let mut src = [0; SAMPLES + 2];
    src[..2].copy_from_slice(&[i16::MIN, i16::MAX]);
    src[SAMPLES..].copy_from_slice(&[11, 12]);
    queue.submit(&src);
    let mut moved = Box::new(queue);
    moved.clear();
    assert_eq!((moved.device.writes, moved.device.releases), (2, 2));
    for (slot, values) in moved.slots.iter_mut().zip(src.chunks(SAMPLES)) {
        let packet = Rc::get_mut(&mut slot.packet).unwrap();
        let header = packet.header.get_mut();
        let actual = (header.lpData, header.dwBufferLength, header.dwFlags);
        assert_eq!(
            actual,
            (
                packet.pcm.as_ptr().cast_mut().cast(),
                size_of_val(values) as u32,
                0
            )
        );
        assert_eq!(&packet.pcm[..values.len()], values);
    }
}

#[test]
fn bounded_overload_does_not_replace_a_busy_buffer_or_replay_a_late_tail() {
    let mut queue = Queue::new(Fake::default());
    let mut src = [0; CAPACITY * SAMPLES + 2];
    src[..4].copy_from_slice(&[1, 2, 3, 4]);
    queue.submit(&src);
    assert_eq!(queue.device.writes, CAPACITY);
    queue.device.release_status = WAVERR_STILLPLAYING;
    queue.submit(&[5, 6]);
    assert_eq!((queue.device.writes, queue.device.releases), (CAPACITY, 1));
    assert_eq!(queue.slots[0].packet.pcm[..2], [3, 4]);
    queue.device.release_status = 0;
    queue.submit(&[7, 8]);
    assert_eq!(queue.slots[0].packet.pcm[..2], [7, 8]);
    for _ in 0..20 {
        queue.clear();
        assert_eq!(queue.next, 0);
        assert!(queue.slots.iter().all(|slot| !slot.prepared));
        queue.submit(&[9, 10]);
        assert_eq!(queue.slots[0].packet.pcm[..2], [9, 10]);
    }
}

#[test]
fn refused_preparation_or_write_never_advances_or_retries_implicitly() {
    for prepared in [false, true] {
        let mut queue = Queue::new(Fake {
            prepare_status: u32::from(!prepared),
            write_status: 1,
            ..Default::default()
        });
        queue.submit(&[1, 2]);
        queue.submit(&[3, 4]);
        assert!(queue.failed && queue.next == 0);
        assert_eq!(queue.device.writes, usize::from(prepared));
        assert_eq!(queue.slots[0].prepared, prepared);
        queue.clear();
        assert_eq!(queue.device.releases, usize::from(prepared));
    }
}

#[test]
fn failed_cleanup_preserves_the_packet_and_disables_submission_until_drop() {
    let mut queue = Queue::new(Fake::default());
    queue.submit(&[1, 2]);
    let packet = Rc::downgrade(&queue.slots[0].packet);
    let closed = Rc::clone(&queue.device.closes);
    queue.device.reset_status = 1;
    queue.device.release_status = WAVERR_STILLPLAYING;
    queue.clear();
    assert!(queue.failed && queue.slots[0].prepared);
    queue.submit(&[3, 4]);
    assert_eq!(queue.device.writes, 1);
    assert_eq!(packet.upgrade().unwrap().pcm[..2], [1, 2]);
    queue.device.reset_status = 0;
    queue.device.release_status = 0;
    drop(queue);
    assert_eq!(closed.get(), 1);
    assert!(packet.upgrade().is_none());
}
