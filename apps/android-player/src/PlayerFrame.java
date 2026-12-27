package org.skyfoundation.player;

import java.util.Arrays;

/**
 * One immutable publication after finish(). The producer owns the arrays again
 * only when both consumers have released the slot. Never persist or log text.
 */
final class PlayerFrame {
    static final int PANEL = 256 * 192, WORDS = 10, ONE = 65536;
    static final int HEADER = 64, WINDOW = 40, GLYPH = 7;
    static final int ORIGINAL = 0, GROUND = 1, DUNGEON = 2;
    static final int EXTEND = 1, READ_WINDOWS = 2;
    final int[] panels = new int[PANEL * 2];
    final int[] atlas = new int[1024 * 1024];
    final int[] commands = new int[256 * WORDS];
    final int[] map = new int[224 * 128];
    final int[] font = new int[224 * 13];
    final int[] data = new int[16384 + 224 * 13];
    long epoch, serial, due;
    int width, height, readers;
    boolean continuous, paired, delayed;
    private int used;

    void recycle() {
        if (data[42] != 0) Arrays.fill(font, 0);
        Arrays.fill(data, 0, used, 0);
        used = 0;
    }

    void finish(long generation, long id, long origin, int w, int h) {
        if (data[0] != 1 || data[4] < 0 || data[4] > 1024 || data[5] < 0 || data[5] > 1024
                || data[6] < 0 || data[6] > commands.length / WORDS
                || data[7] < ORIGINAL || data[7] > DUNGEON
                || (data[6] == 0) != (data[7] == ORIGINAL)
                || (data[6] > 0 && (w <= 0 || h <= 0 || data[4] == 0 || data[5] == 0))
                || data[19] < 0 || data[19] > 20) {
            throw new IllegalStateException("Unsupported presentation data");
        }
        int end = HEADER + data[19] * WINDOW;
        for (int i = 0; i < data[19]; i++) {
            int at = HEADER + i * WINDOW;
            int n = data[at + 28];
            if (data[at + 27] != end || n < 0 || n > 512 || n > (data.length - end) / GLYPH) {
                throw new IllegalStateException("Invalid window data");
            }
            end += n * GLYPH;
        }
        if (data[42] != 0) {
            if (data[42] != end || end > data.length - font.length)
                throw new IllegalStateException("Invalid font region");
            System.arraycopy(data, end, font, 0, font.length);
            end += font.length;
        }
        used = end;
        this.width = w;
        this.height = h;
        this.epoch = generation;
        this.serial = id;
        this.due = origin + (((long) data[2] << 32) | (data[1] & 0xffffffffL));
        continuous = paired = delayed = false;
    }

    boolean fits(PlayerLayout view) {
        return data[6] > 0 && view.surfaceWidth == width && view.surfaceHeight == height;
    }

    boolean moving() { return data[8] != 0; }

    /** Use the time of the hardware callback, never a future refresh prediction. */
    int phase(long sample) {
        if (!continuous || !moving()) return ONE;
        long age = sample - due;
        if (paired) age /= 2;
        if (delayed) age -= PlayerClock.STEP;
        return PlayerClock.phase(age);
    }
}
