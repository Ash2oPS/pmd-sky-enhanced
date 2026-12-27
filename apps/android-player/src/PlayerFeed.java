package org.skyfoundation.player;

/**
 * One producer and two independent display threads. At most two readers
 * outside the most recent pair, plus that pair and one private writer.
 * No GL call, canvas post, native work or wait while holding this lock.
 */
final class PlayerFeed {
    // Measured frame preparation is usually below 10 ms. The display selects
    // adjacent completed samples, including on 90 or 120 Hz panels.
    static final long LAG_NS = 11000000L;
    private final PlayerFrame[] slots = new PlayerFrame[5];
    private PlayerFrame previous, latest;
    private long epoch;

    PlayerFeed() {
        for (int i = 0; i < slots.length; i++) slots[i] = new PlayerFrame();
    }

    synchronized void reset(long generation) {
        epoch = generation;
        latest = previous = null;
    }

    // Only the engine calls this. It finishes or abandons a write before
    // asking for another slot. A consumer cannot claim unpublished data.
    synchronized PlayerFrame writer() {
        for (PlayerFrame f : slots) {
            if (f != latest && f != previous && f.readers == 0) {
                f.recycle();
                return f;
            }
        }
        throw new IllegalStateException("Frame ownership violation");
    }

    synchronized boolean publish(PlayerFrame frame) {
        if (frame.epoch != epoch) return false;
        previous = latest;
        latest = frame;
        frame.continuous = previous != null && previous.serial + 1 == frame.serial
                && previous.width == frame.width && previous.height == frame.height
                && previous.data[7] == frame.data[7] && frame.data[3] == 0
                && PlayerClock.adjacent(previous.due, frame.due);
        return true;
    }

    /** At most one borrow per display. Return it before obtaining another. */
    synchronized PlayerFrame acquire(long sample, boolean paced) {
        if (latest == null) return null;
        PlayerFrame f = paced && latest.continuous && sample - latest.due < 0
                ? previous : latest;
        f.readers++;
        return f;
    }

    synchronized void release(PlayerFrame f) {
        if (f.readers <= 0) throw new IllegalStateException("Double release");
        f.readers--;
    }
}
