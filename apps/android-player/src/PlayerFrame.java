package org.skyfoundation.player;

import java.util.Arrays;

/**
 * One immutable publication after finish(). The producer owns the arrays again
 * only when both consumers have released the slot. Never persist or log text.
 */
final class PlayerFrame {
    static final int VERSION = 2, FACE = 40 * 40, DECOR = 288 + 27 * 24 * 24;
    static final int PANEL = 256 * 192, WORDS = 10, ONE = 65536;
    static final int HEADER = 64, WINDOW = 40, GLYPH = 7;
    static final int ORIGINAL = 0, GROUND = 1, DUNGEON = 2;
    static final int EXTEND = 1, READ_WINDOWS = 2, RELIEF = 4, LOWER_MAP = 8;
    // Header, atlas, 12 floats per instance, then an optional straight-alpha overlay.
    static final int RELIEF_WIDTH = 512, RELIEF_BASE_ROWS = 672;
    static final int RELIEF_HEIGHT = RELIEF_BASE_ROWS + (424 * 320 + 2047) / 2048;
    private static final int SHORE_FLAGS = 16 + 649 * RELIEF_WIDTH + 10;
    static final int RELIEF_QUADS = 16 + RELIEF_WIDTH * RELIEF_HEIGHT;
    static final int RELIEF_LIMIT = 32768, RELIEF_WORDS = 12;
    static final int RELIEF_CAPACITY = RELIEF_QUADS + RELIEF_LIMIT * RELIEF_WORDS + PANEL;
    int[] relief;
    int reliefWords;
    final int[] panels = new int[PANEL * 2];
    final int[] atlas = new int[1024 * 1024];
    final int[] commands = new int[256 * WORDS];
    final int[] map = new int[224 * 128];
    final int[] font = new int[224 * 13];
    final int[] data = new int[16384 + 224 * 13 + 24 * FACE + DECOR];
    long epoch, serial, due;
    long noticeRevision;
    int noticeStatus;
    int width, height, readers;
    boolean continuous, paired, delayed, moveOverlay;
    private boolean reliefMotion;
    private int used;

    void recycle() {
        noticeRevision = noticeStatus = 0;
        moveOverlay = false;
        reliefWords = 0;
        reliefMotion = false;
        if (data[42] != 0) Arrays.fill(font, 0);
        Arrays.fill(data, 0, used, 0);
        used = 0;
    }

    void finish(long generation, long id, long origin, int w, int h) {
        finish(generation, id, origin, w, h, false);
    }

    void finish(long generation, long id, long origin, int w, int h, boolean notice) {
        if (data[0] != VERSION || data[4] < 0 || data[4] > 1024 || data[5] < 0 || data[5] > 1024
                || data[6] < 0 || data[6] > commands.length / WORDS
                || data[7] < ORIGINAL || data[7] > DUNGEON
                || data[43] < ORIGINAL || data[43] > DUNGEON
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
            end += font.length;
        }
        if (data[48] < 0 || data[48] > 2) throw new IllegalStateException("Invalid party layout");
        if (data[53] != 0) {
            if (data[53] != end || end > data.length - 4 * FACE || data[16] <= 0)
                throw new IllegalStateException("Invalid portraits");
            int slots = 0;
            for (int i = 0; i < 4; ++i) {
                if (data[54+i] < 0 || data[54+i] > 20 || (data[48] != 0
                        && (data[49+i] < -1 || data[49+i] >= 4))) {
                    throw new IllegalStateException("Invalid member");
                }
                int slot = data[49 + i];
                if (data[48] != 0 && slot >= 0) {
                    if ((slots & (1 << slot)) != 0 || data[20 + 5 * slot] <= 0)
                        throw new IllegalStateException("Invalid team row");
                    slots |= 1 << slot;
                }
            }
            end += 4 * FACE;
        } else if (data[48] != 0 || data[58] != 0) {
            throw new IllegalStateException("Missing team");
        }
        if (data[58] != 0) {
            if (data[58] != end || data[59] == 0 || end > data.length - DECOR)
                throw new IllegalStateException("Invalid backdrop");
            for (int i = end; i < end + 288; ++i)
                if (data[i] < 0 || data[i] >= 27) throw new IllegalStateException("Invalid tile");
            end += DECOR;
        }
        for (int i = 0; i < data[19]; ++i) {
            int p = HEADER + i * WINDOW;
            if (data[p + 34] == 0) continue;
            if (data[p + 34] != end || end > data.length - FACE || data[p + 2] != 9
                    || (data[p + 1] & ~1) != 0 || (data[p + 32] & ~1) != 0
                    || data[p + 10] != 40 || data[p + 11] != 40
                    || data[p + 8] < 0 || data[p + 8] > 216 || data[p + 9] < 0 || data[p + 9] > 152)
                throw new IllegalStateException("Invalid portrait");
            end += FACE;
        }
        noticeRevision = noticeStatus = 0;
        if (notice) {
            // Same strict v2 bound as packet.rs. Check before reading any
            // of the optional three words, including on an original DS view.
            int limit = HEADER + 20 * WINDOW + 2048 * GLYPH + font.length + 24 * FACE + DECOR;
            if (end > limit || end > data.length - 3 || data[end] < 0 || data[end] > 3)
                throw new IllegalStateException("Invalid autosave notice");
            noticeStatus = data[end];
            noticeRevision = ((long) data[end + 2] << 32) | (data[end + 1] & 0xffffffffL);
            end += 3;
        }
        if (data[42] != 0) System.arraycopy(data, data[42], font, 0, font.length);
        // Never patch guest memory. Both panels and atlas are borrowed copies
        // owned by the producer until this entire frame has been validated.
        for (int i = 0; i < data[19]; ++i) {
            int p = HEADER + i * WINDOW;
            if (data[p + 34] != 0) portrait(p);
        }
        used = end;
        this.width = w;
        this.height = h;
        this.epoch = generation;
        this.serial = id;
        this.due = origin + (((long) data[2] << 32) | (data[1] & 0xffffffffL));
        continuous = paired = delayed = false;
    }

    static boolean supportsRelief(int kind) {
        return kind == GROUND || kind == DUNGEON;
    }

    boolean matchesRelief(int used) {
        return validRelief(relief, used) && data[7] == ((relief[12] & 1) != 0 ? GROUND : DUNGEON);
    }

    // Ease toward the painted area when the camera reaches an edge. Share
    // the exact sub-frame shift between the terrain, the actors and touch.
    // Always retain all 256 native columns on the closest row of the floor.
    static float panX(int[] words, float remaining) {
        if ((words[12] & 1) == 0) return 0;
        float left = words[3] - remaining * words[5];
        float right = words[14] - 256 - left;
        return .5f * (Math.max(0, 32 - right) - Math.max(0, 32 - left));
    }

    static float panY(int[] words, float remaining) {
        if ((words[12] & 1) == 0) return 0;
        float top = words[4] - remaining * words[6];
        return -Math.max(0, Math.min(20, words[15] - 192) - top);
    }

    // Called after validation. The same addresses store other data in towns.
    static int reliefRows(int[] words) {
        return (words[12] == 0 || words[12] == 4) && (words[SHORE_FLAGS] & 1) != 0
                ? RELIEF_HEIGHT : RELIEF_BASE_ROWS;
    }

    static boolean validRelief(int[] words, int used) {
        if (words == null || used < RELIEF_QUADS || used > words.length || words[0] != 0x524c4631)
            return false;
        int terrain = words[1], sprites = words[2], overlay = words[9];
        int kind = words[12];
        if (kind < 0 || kind > 5) return false;
        if (kind != 0) {
            int w = words[14], h = words[15];
            // Ground uses the second plane for the painted foreground. It
            // must not be reinterpreted as a dungeon map, or vice versa.
            if (((kind & 1) != 0 && words[8] != 0)
                    || (kind == 1 && (words[13] < 1 || words[13] > terrain))
                    || (kind == 4 && words[13] != terrain)
                    || (kind == 5 && words[13] != 1)
                    || ((kind == 2 || kind == 3) && (words[13] < (kind == 2 ? 72 : 69) || words[13] > 73
                            || w != 552 || h != 576))
                    || w < 256 || w > 1488 || h < 192 || h > 1488 || ((w | h) & 7) != 0
                    || words[3] < 0 || words[3] > w - 256 || words[4] < 0 || words[4] > h - 192)
                return false;
        }
        return sprites >= 0 && sprites <= 42 && terrain >= 1 && terrain <= RELIEF_LIMIT - sprites
                && overlay >= 0 && overlay <= 2
                && used == RELIEF_QUADS + (terrain + sprites) * RELIEF_WORDS + (overlay == 0 ? 0 : PANEL)
                && words[5] >= -26 && words[5] <= 26 && words[6] >= -26 && words[6] <= 26
                && words[7] > 0;
    }

    /** Producer only, after finish() has checked all portrait positions and source ranges. */
    boolean finishRelief(int count) {
        reliefWords = 0;
        reliefMotion = false;
        if (count == 0) return true;
        if (!matchesRelief(count)) return false;
        if (relief[9] != 0) {
            for (int i = 0; i < data[19]; ++i) {
                int p = HEADER + i * WINDOW;
                if (data[p + 32] == 0 && data[p + 34] != 0)
                    stamp(relief, 256, count - PANEL + 256 * data[p + 9] + data[p + 8], data[p + 34]);
            }
        }
        reliefWords = count;
        if (data[7] == DUNGEON && !moving()) {
            reliefMotion = relief[5] != 0 || relief[6] != 0;
            // Each validated card stores previous minus current in floats 2 and 3.
            int at = RELIEF_QUADS + RELIEF_WORDS * relief[1] + 2;
            for (int i = 0; !reliefMotion && i < relief[2]; ++i, at += RELIEF_WORDS) {
                reliefMotion = ((relief[at] | relief[at + 1]) & 0x7fffffff) != 0;
            }
        }
        return true;
    }

    private void portrait(int p) {
        int x = data[p + 8], y = data[p + 9], src = data[p + 34];
        stamp(panels, 256, (data[p + 1] == 1 ? 0 : PANEL) + 256 * y + x, src);
        if (data[p + 32] != 0) return;
        if (data[6] == 0) {
            if (data[41] == 1) stamp(atlas, 256, PANEL + 256 * y + x, src);
            return;
        }
        int last = WORDS * (data[6] - 1);
        int row = commands[last + 1], stride = data[4];
        if (stride < 256 || row < 0 || row > data[5] - 192
                || commands[last] != 0 || commands[last + 2] != 256 || commands[last + 3] != 192)
            return;
        int offset = (row + y) * stride + x;
        stamp(atlas, stride, offset, src);
        if (data[45] == 1 && stride >= 512 && y >= 8) stamp(atlas, stride, offset + 256, src);
    }

    private void stamp(int[] dst, int stride, int start, int src) {
        for (int j = 0; j < 40; ++j) {
            for (int i = 0; i < 40; ++i) {
                int pixel = data[src++];
                if ((pixel >>> 24) == 255) dst[start + i] = pixel;
            }
            start += stride;
        }
    }

    boolean fits(PlayerLayout view) {
        return data[6] > 0 && view.surfaceWidth == width && view.surfaceHeight == height;
    }

    boolean routed() {
        return data[43] == GROUND || data[43] == DUNGEON;
    }

    // Sprint pairing follows the native scroll, even when a body bobs in place.
    boolean moving() { return data[8] != 0; }

    boolean interpolates() { return moving() || reliefMotion; }

    /** Use the time of the hardware callback, never a future refresh prediction. */
    int phase(long sample) {
        if (!continuous || !interpolates()) return ONE;
        long age = sample - due;
        if (paired) age /= 2;
        if (delayed) age -= PlayerClock.STEP;
        return PlayerClock.phase(age);
    }
}
