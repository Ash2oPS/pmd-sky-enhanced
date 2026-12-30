package org.skyfoundation.player;

import java.util.Arrays;

/** UI-thread draft. Only the native manager owns an installation or a transfer. */
final class PlayerVisuals {
    interface Bridge {
        int call(long handle, int command, int arg, int[] out, char[] text);
    }

    static final int OPTIONS = 0, PACK = 1, TRANSFER = 2, CREDITS = 3;
    static final int STATUS = 0, START = 1, IMPORT = 2, PAUSE = 3, RESUME = 4,
            CANCEL = 5, APPLY = 6, CREDIT = 7;
    static final int DOWNLOADING = 1, PAUSED = 2, INTERRUPTED = 3, VERIFYING = 4,
            CURRENT = 5, INVALID = 6, STORAGE = 7, SAVING = 8, INSTALLED = 9, LOADING = 10;
    static final int PORTRAITS = 1, SPRITES = 2, UPDATE = 3, AUTHORS = 4;
    static final int PREVIOUS = 101, NEXT = 102, PICK = 103;

    // Phase, percent, channels present, applied modes, credit count and revision.
    private final int[] state = new int[8], snapshot = new int[8];
    private final char[] text = new char[64];
    final String[] lines = new String[5];
    private Bridge bridge;
    private long handle;
    private boolean applying;
    int page, row, faces, sprites, first;
    boolean fileError, unavailable, opening, saveError, cancelling;

    void attach(long id, Bridge source) {
        handle = id;
        bridge = source;
        poll();
    }

    int phase() { return state[0]; }
    int percent() { return state[1]; }
    boolean hasFaces() { return state[2] != 0; }
    boolean hasSprites() { return state[3] != 0; }
    boolean installed() { return hasFaces() || hasSprites(); }
    int count() { return state[6]; }
    boolean active() { return phase() >= DOWNLOADING && phase() <= VERIFYING; }
    boolean paused() { return phase() == PAUSED || phase() == INTERRUPTED; }
    boolean watching() { return !unavailable && (active() || phase() == LOADING || phase() == SAVING); }
    boolean locked() { return opening || phase() == SAVING || phase() == LOADING; }

    boolean pickable() {
        return page == PACK && row == UPDATE && !active() && !locked() && !unavailable;
    }

    boolean showPicker() {
        return pickable() && (installed() || fileError || phase() == INVALID || phase() == STORAGE);
    }

    private void resetDraft() {
        faces = hasFaces() ? state[4] : 0;
        sprites = hasSprites() ? state[5] : 0;
    }

    private int home() { return hasFaces() ? PORTRAITS : hasSprites() ? SPRITES : UPDATE; }
    private void pack(int focus) {
        page = PACK;
        row = focus;
    }

    private int request(int cmd, int arg) {
        int result = handle <= 0 ? -1 : bridge.call(handle, cmd, arg, snapshot, null);
        if (result < 0) {
            if (cmd == STATUS) unavailable = true;
            else if (cmd == APPLY) saveError = true;
            else if (cmd == START) fileError = true;
            return result;
        }
        unavailable = false;
        boolean wasInstalled = installed();
        int previous = phase(), oldCount = count();
        System.arraycopy(snapshot, 0, state, 0, state.length);
        if (phase() == SAVING) return result;
        if (applying) {
            applying = false;
            saveError = state[4] != faces || state[5] != sprites;
            if (!saveError) page = OPTIONS;
        } else if (previous == SAVING) {
            // This sheet may have opened while a retired sheet was saving.
            resetDraft();
        }
        if (!active()) cancelling = false;
        if (previous == LOADING || wasInstalled != installed()) {
            resetDraft();
        }
        if (!hasFaces()) faces = 0;
        if (!hasSprites()) sprites = 0;
        if (page == PACK && !locked() && ((!wasInstalled && installed()) || !enabled(row))) row = home();
        if (page == TRANSFER && !active()) {
            pack(phase() == INSTALLED ? home() : UPDATE);
        }
        if (page == CREDITS && (oldCount != count() || (previous != phase() && phase() == INSTALLED)))
            credits(0);
        return result;
    }

    boolean poll() {
        boolean wasUnavailable = unavailable;
        int version = state[7], before = phase(), progress = percent();
        request(STATUS, 0);
        return version != state[7] || before != phase() || progress != percent()
                || wasUnavailable != unavailable;
    }

    /** A fast local import can already have completed when the picker returns. */
    void opened(boolean success) {
        opening = false;
        fileError = !success;
        poll();
        if (success) {
            if (active()) transfer();
            else pack(phase() == INSTALLED ? home() : UPDATE);
        }
    }

    private void transfer() {
        page = TRANSFER;
        row = UPDATE;
    }

    private void credits(int start) {
        first = start;
        page = CREDITS;
        Arrays.fill(lines, "");
        for (int i = 0; i < lines.length && first + i < count(); ++i) {
            int n = bridge.call(handle, CREDIT, first + i, snapshot, text);
            if (n < 0 || n > text.length || snapshot[6] != count()
                    || (snapshot[0] == INSTALLED && phase() != INSTALLED)) {
                fileError = true;
                pack(UPDATE);
                return;
            }
            lines[i] = new String(text, 0, n);
        }
    }

    boolean enabled(int index) {
        if (page == TRANSFER)
            return !cancelling && phase() != VERIFYING && index >= UPDATE && index <= AUTHORS;
        if (page != PACK || locked()) return false;
        return index == AUTHORS || (!unavailable && (index == UPDATE
                || index == PORTRAITS && hasFaces() || index == SPRITES && hasSprites()));
    }

    void move(int dy, int dx) {
        if (page == CREDITS) {
            int start = first + (dy + dx) * lines.length;
            if (start >= 0 && start < count()) credits(start);
        } else if (dy != 0) {
            for (int i = 1; i <= 4; ++i) {
                int next = Math.floorMod(row - 1 + dy * i, 4) + 1;
                if (enabled(next)) { row = next; break; }
            }
        } else if (page == PACK && enabled(row) && dx != 0) {
            saveError = false;
            if (row == PORTRAITS) faces = Math.floorMod(faces + dx, 3);
            if (row == SPRITES) sprites ^= 1;
        }
    }

    /** Returns true only for an explicit source selection. */
    boolean press(boolean confirm) {
        if (page == OPTIONS) {
            saveError = false;
            poll();
            if (!applying && !saveError) resetDraft();
            pack(home());
        } else if (!confirm) {
            if (page == PACK) {
                if (!applying) resetDraft();
                page = OPTIONS;
                fileError = false;
            } else pack(page == CREDITS ? AUTHORS : UPDATE);
        } else if (page == CREDITS) {
            if (first + lines.length < count()) credits(first + lines.length);
            else pack(AUTHORS);
        } else if (enabled(row)) {
            fileError = false;
            if (page == TRANSFER) {
                if (row == AUTHORS) {
                    if (request(CANCEL, 0) == 0 && active() && phase() != VERIFYING)
                        cancelling = true;
                } else request(paused() ? RESUME : PAUSE, 0);
            } else if (row == AUTHORS) {
                credits(0);
            } else if (row == UPDATE) {
                if (!active() && request(START, 0) == 1) return true;
                if (active()) transfer();
            } else if (faces == state[4] && sprites == state[5]) {
                page = OPTIONS;
            } else {
                applying = true;
                saveError = false;
                if (request(APPLY, faces | sprites << 2) < 0) applying = false;
            }
        }
        return false;
    }

    int hit(float x, float y) {
        if (!(x >= 60 && x < 1180 && y >= 188 && y < 1052)) return -1;
        if (y >= 928) {
            if (x >= 620) return PlayerOptions.CANCEL;
            return page == CREDITS || enabled(row) ? PlayerOptions.APPLY : -1;
        }
        if (y >= 696 && y < 902) {
            if (page == CREDITS && count() > lines.length) return x < 620 ? PREVIOUS : NEXT;
            if (showPicker()) return PICK;
        }
        int target = (int) ((y - 188) / 90);
        if (!enabled(target)) return -1;
        return 3 + target * 3 + (x < 650 ? 0 : x < 840 ? 1 : 2);
    }

    int tap(int hit) {
        if (hit == PREVIOUS || hit == NEXT) move(0, hit == NEXT ? 1 : -1);
        else if (hit == PICK || hit == PlayerOptions.APPLY || hit == PlayerOptions.CANCEL) return hit;
        else if (hit >= 3 && enabled((hit - 3) / 3)) {
            row = (hit - 3) / 3;
            if (row >= UPDATE) return PlayerOptions.APPLY;
            move(0, hit % 3 == 1 ? -1 : 1);
        }
        return PlayerOptions.NONE;
    }
}
