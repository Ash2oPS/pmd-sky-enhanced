package org.skyfoundation.player;

/** One non-blocking write per submission. Queue sizes and transfer totals count stereo frames. */
final class PlayerPcmQueue {
    interface Output {
        int write(short[] samples, int shorts);
    }

    static final int LIMIT = 2048;
    private static final int BLOCK = 1024; // Maximum one-step JNI input, in stereo frames.
    // Keep room for the incoming block before deciding whether any old frames have expired.
    private final short[] samples = new short[(LIMIT + BLOCK) * 2];
    private int used;
    private int peak;
    private long writes, partial, zero, offered, accepted, dropped, cleared;

    /** Return the number of shorts accepted, or a terminal platform error. */
    int submit(short[] source, int frames, Output output) {
        if (frames < 0 || frames > BLOCK || frames > source.length / 2) {
            throw new IllegalArgumentException("Invalid stereo block");
        }
        System.arraycopy(source, 0, samples, used, frames * 2);
        used += frames * 2;
        offered += frames;
        if (used == 0) return 0;

        writes++;
        int sent;
        try {
            sent = output.write(samples, used);
            if (sent > used || (sent > 0 && (sent & 1) != 0)) {
                throw new IllegalStateException("Invalid stereo transfer");
            }
        } catch (RuntimeException error) {
            clear();
            throw error;
        }
        if (sent < 0) {
            clear();
            return sent;
        }
        if (sent == 0) zero++;
        else if (sent < used) partial++;
        accepted += sent / 2;

        // Expire only the oldest unsent pairs beyond the bound, after the write.
        int excess = Math.max(0, used - sent - LIMIT * 2);
        dropped += excess / 2;
        int first = sent + excess;
        used -= first;
        if (used > 0 && first != 0) System.arraycopy(samples, first, samples, 0, used);
        peak = Math.max(peak, used / 2);
        return sent;
    }

    void clear() {
        cleared += used / 2;
        used = 0;
    }

    int pending() { return used / 2; }
    int peak() { return peak; }
    long writes() { return writes; }
    long partial() { return partial; }
    long zero() { return zero; }
    long offered() { return offered; }
    long accepted() { return accepted; }
    long dropped() { return dropped; }
    long cleared() { return cleared; }
}
