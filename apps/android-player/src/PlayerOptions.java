package org.skyfoundation.player;

/** Temporary choices belong to the UI thread, never the running machine. */
final class PlayerOptions {
    static final int NONE = 0, APPLY = 1, CANCEL = 2;
    static final int MENU = 3, RATE = 4, LAYOUT = 5, DEPTH = 6;
    static final int RHYTHM = 4, VISUALS = 5, ROWS = 6, ROW_HEIGHT = 76, TOP = 185;
    static final String[] PROFILES = {"original", "enhanced", "enhanced+"};
    final PlayerVisuals art = new PlayerVisuals();
    int row, audio;
    boolean adaptive, smooth, depth, realtime;

    PlayerOptions(int audio, boolean adaptive, boolean smooth, boolean depth, boolean realtime) {
        this.audio = audio;
        this.adaptive = adaptive;
        this.smooth = smooth;
        this.depth = depth;
        this.realtime = realtime;
    }

    void move(int vertical, int horizontal) {
        if (art.page != PlayerVisuals.OPTIONS) {
            art.move(vertical, horizontal);
            return;
        }
        row = (row + vertical + ROWS) % ROWS;
        if (horizontal == 0) return;
        switch (row) {
            case 0: audio = (audio + horizontal + 3) % 3; break;
            case 1: adaptive = !adaptive; break;
            case 2: smooth = !smooth; break;
            case 3: if (adaptive) depth = !depth; break;
            case RHYTHM: realtime = !realtime; break;
            case VISUALS: break;
            default: throw new AssertionError();
        }
    }

    // Negative hits are outside a control. Three regions per row.
    static int hit(float x, float y) {
        if (!(x >= 60 && x < 1180 && y >= TOP && y < 1052)) return -1;
        if (y >= 928 && y < 1052) return x < 620 ? APPLY : CANCEL;
        if (y >= TOP + ROWS * ROW_HEIGHT) return -1;
        return 3 + (int)((y - TOP) / ROW_HEIGHT) * 3 + (x < 650 ? 0 : x < 840 ? 1 : 2);
    }

    int tap(int hit) {
        if (art.page != PlayerVisuals.OPTIONS) return art.tap(hit);
        if (hit == APPLY || hit == CANCEL) return hit;
        if (hit >= 3 && hit < 3 + ROWS * 3) {
            row = (hit - 3) / 3;
            if (row == VISUALS) return APPLY;
            if (row == RHYTHM || hit % 3 != 0) move(0, hit % 3 == 1 ? -1 : 1);
        }
        return NONE;
    }

    /** Defer single clicks until release so neither order of the chord leaks. */
    static final class Clicks {
        private int held, device;
        private long rightDown;

        void clear() { held = 0; }
        void cancelDevice(int id) { if (device == id) clear(); }

        int event(int id, boolean right, boolean down, long now) {
            int bit = right ? 2 : 1;
            if (down) {
                if (held != 0 && device != id) clear();
                device = id;
                if ((held & bit) != 0) return NONE;
                if (right) rightDown = now;
                held |= bit;
                if (held != 3) return NONE;
                clear();
                return MENU;
            }
            if (device != id || (held & bit) == 0) return NONE;
            clear();
            return !right ? RATE : now - rightDown >= 600 ? DEPTH : LAYOUT;
        }
    }
}
