package org.skyfoundation.player;

/**
 * One producer and two independent display threads. At most two readers
 * outside the three display samples, plus those samples and one writer.
 * No GL call, canvas post, native work or wait while holding this lock.
 */
final class PlayerFeed {
    // Measured frame preparation is usually below 10 ms. The display selects
    // adjacent completed samples, including on 90 or 120 Hz panels.
    static final long LAG_NS = 11000000L;
    private final PlayerFrame[] slots = new PlayerFrame[6];
    private PlayerFrame older, previous, latest;
    private long epoch;

    PlayerFeed() {
        for (int i = 0; i < slots.length; i++) slots[i] = new PlayerFrame();
    }

    synchronized void reset(long generation) {
        epoch = generation;
        latest = previous = older = null;
    }

    // Only the engine calls this. It finishes or abandons a write before
    // asking for another slot. A consumer cannot claim unpublished data.
    synchronized PlayerFrame writer() {
        for (PlayerFrame f : slots) {
            if (f != latest && f != previous && f != older && f.readers == 0) {
                f.recycle();
                return f;
            }
        }
        throw new IllegalStateException("Frame ownership violation");
    }

    synchronized boolean publish(PlayerFrame frame) {
        if (frame.epoch != epoch) return false;
        older = previous;
        previous = latest;
        latest = frame;
        frame.continuous = previous != null && previous.serial + 1 == frame.serial
                && previous.width == frame.width && previous.height == frame.height
                && previous.data[7] == frame.data[7] && frame.data[3] == 0
                && PlayerClock.adjacent(previous.due, frame.due);
        // In a sprint the game may post a duplicate just before moving by a
        // full cell. Only a verified pending scroll can open a two-step span.
        if (frame.continuous && frame.data[7] == PlayerFrame.DUNGEON) {
            boolean pending = frame.data[46] == 1 && frame.data[47] == 1 && !frame.moving();
            frame.paired = frame.data[47] == 1 && frame.data[46] == 0 && frame.moving()
                    && previous.data[47] == 1 && previous.data[46] == 1
                    && !previous.moving() && previous.continuous;
            // Keep at most one step of delay until the final motion completes.
            frame.delayed = !frame.paired && (pending || (previous.data[47] == 1
                    && (previous.paired || (previous.delayed && previous.moving()))));
        }
        return true;
    }

    /** At most one borrow per display. Return it before obtaining another. */
    synchronized PlayerFrame acquire(long sample, boolean paced) {
        if (latest == null) return null;
        PlayerFrame f = paced && latest.continuous && sample - latest.due < 0
                ? previous : latest;
        if (paced && f.delayed && sample - f.due < PlayerClock.STEP) {
            PlayerFrame before = f == latest ? previous : older;
            if (before != null) f = before;
        }
        f.readers++;
        return f;
    }

    synchronized void release(PlayerFrame f) {
        if (f.readers <= 0) throw new IllegalStateException("Double release");
        f.readers--;
    }
}
