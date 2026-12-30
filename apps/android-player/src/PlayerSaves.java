package org.skyfoundation.player;

import android.graphics.Bitmap;
import android.os.SystemClock;
import android.view.KeyEvent;
import android.widget.FrameLayout;
import java.text.Normalizer;
import java.util.Arrays;
import java.util.TimeZone;
import java.util.concurrent.atomic.AtomicReference;
import java.util.concurrent.locks.LockSupport;

/** The UI owns both views. The engine is the sole caller of the native menu.
 * A command owns the spare images until the main thread receives its reply.
 * No lock, I/O, native drawing or bitmap conversion on the UI thread. */
final class PlayerSaves {
    static final int WIDTH = 1920, DETAIL = 1240, HEIGHT = 1080;
    static final int FIRST_MS = 25, SECOND_MS = 26, NEW_POSE = 27;
    static final int SMILE_MS = 28, SMILE_X = 29, SMILE_Y = 30, SMILE_WIDTH = 31,
            SMILE_HEIGHT = 32, NEW_SMILE = 33, HOME = 34, HEADER = 38;
    static final int SLEEP_Y = 196, SLEEP_HEIGHT = 393, SLEEP_WORDS = DETAIL * SLEEP_HEIGHT;
    static final int SMILE_WORDS = 546 * 132;
    static final int CAPACITY = HEADER + (WIDTH + DETAIL) * HEIGHT + SLEEP_WORDS + SMILE_WORDS;
    static final int DRAW = 0, UP = 1, DOWN = 2, LEFT = 3, RIGHT = 4, CONFIRM = 5, BACK = 6,
            MANAGE = 7, NEW = 8, DETAILS = 9, TAP = 10, SCROLL = 11, RENAME = 12, REFRESH = 13,
            OPTIONS = 14;
    static final int STAY = 0, PLAY = 1, QUIT = 2, MISS = 3;
    private static final int SYSTEM = Integer.MIN_VALUE;

    static final class Sleep {
        final int firstMs, secondMs;
        final Bitmap alternate;

        Sleep(int[] pixels, boolean single) {
            firstMs = pixels[FIRST_MS];
            secondMs = pixels[SECOND_MS];
            int offset = HEADER + (single ? WIDTH : WIDTH + DETAIL) * HEIGHT;
            alternate = Bitmap.createBitmap(pixels, offset, DETAIL, DETAIL, SLEEP_HEIGHT,
                    Bitmap.Config.ARGB_8888);
            alternate.setDensity(Bitmap.DENSITY_NONE);
            alternate.prepareToDraw();
        }
    }

    static final class Smile {
        final int ms, x, y;
        final Bitmap faces;

        Smile(int[] pixels, boolean single) {
            ms = pixels[SMILE_MS];
            x = pixels[SMILE_X];
            y = pixels[SMILE_Y];
            int w = pixels[SMILE_WIDTH], h = pixels[SMILE_HEIGHT];
            if (ms <= 0 || w < 1 || h < 1 || x < 0 || y < 0 || w > WIDTH - x
                    || h > HEIGHT - y || w * h > SMILE_WORDS)
                throw new IllegalStateException("Invalid portrait bounds");
            int offset = HEADER + (single ? WIDTH : WIDTH + DETAIL) * HEIGHT
                    + (pixels[NEW_POSE] == 1 ? SLEEP_WORDS : 0);
            faces = Bitmap.createBitmap(pixels, offset, w, w, h, Bitmap.Config.ARGB_8888);
            faces.setDensity(Bitmap.DENSITY_NONE);
            faces.prepareToDraw();
        }
    }

    static final class Picture {
        private Bitmap top, bottom;
        private String name;
        private Sleep sleep;
        private Smile smile;
        private int page, command, setting, direction;

        private static Bitmap copy(Bitmap image, int width, int[] pixels, int offset) {
            if (image == null) {
                image = Bitmap.createBitmap(width, HEIGHT, Bitmap.Config.ARGB_8888);
                image.setDensity(Bitmap.DENSITY_NONE);
                image.setHasAlpha(false);
            }
            image.setPixels(pixels, offset, width, 0, 0, width, HEIGHT);
            image.prepareToDraw();
            return image;
        }

        void read(int[] pixels, boolean single, Sleep cached, Smile previous) {
            if (pixels[0] < -1 || pixels[0] >= FIRST_MS)
                throw new IllegalStateException("Invalid label length");
            name = pixels[0] < 0 ? null : new String(pixels, 1, pixels[0]);
            page = pixels[HOME];
            command = pixels[HOME + 1];
            setting = pixels[HOME + 2] - 1;
            direction = pixels[HOME + 3];
            top = copy(top, WIDTH, pixels, HEADER);
            if (!single) bottom = copy(bottom, DETAIL, pixels, HEADER + WIDTH * HEIGHT);
            sleep = null;
            if (pixels[FIRST_MS] > 0 && pixels[SECOND_MS] > 0) {
                if (pixels[NEW_POSE] == 1) sleep = new Sleep(pixels, single);
                else if (cached != null && cached.firstMs == pixels[FIRST_MS]
                        && cached.secondMs == pixels[SECOND_MS]) sleep = cached;
            }
            smile = null;
            if (pixels[SMILE_MS] > 0) {
                if (pixels[NEW_SMILE] == 1) smile = new Smile(pixels, single);
                else if (previous != null && previous.ms == pixels[SMILE_MS]
                        && previous.x == pixels[SMILE_X] && previous.y == pixels[SMILE_Y]
                        && previous.faces.getWidth() == pixels[SMILE_WIDTH]
                        && previous.faces.getHeight() == pixels[SMILE_HEIGHT]) smile = previous;
            }
        }
    }

    static final class Request {
        final int code, first, last, device;
        final String name;
        final boolean single;
        final Picture picture;
        final int updateStatus;
        final String snapshot;

        Request(int code, int first, int last, int device, String name, boolean single, Picture spare,
                int updateStatus, String snapshot) {
            this.updateStatus = updateStatus;
            this.snapshot = snapshot;
            this.code = code;
            this.first = first;
            this.last = last;
            this.device = device;
            this.name = name;
            this.single = single;
            this.picture = spare;
        }
    }

    private final PlayerActivity owner;
    private PlayerOptions draft;
    private final Thread engine;
    private final AtomicReference<Request> pending = new AtomicReference<>();
    private int[] pixels; // Engine thread only. No copies while the menu is idle.
    private int[] menuFont;
    private PlayerNotice.Art noticeArt;
    private Sleep cached;
    private Smile cachedSmile;
    private final PlayerSavePanel top;
    private PlayerSavePanel bottom;
    private Picture front, spare = new Picture();
    private boolean active, busy, dirty = true, detached, closing, play;
    private long acceptAfter;

    PlayerSaves(PlayerActivity owner, PlayerSurface primary, Thread engine) {
        this.owner = owner;
        draft = owner.preferences();
        this.engine = engine;
        top = new PlayerSavePanel((FrameLayout) primary.getParent(), this, WIDTH);
    }

    int[] menuFont() { return menuFont; }
    PlayerNotice.Art noticeArt() { return noticeArt; }

    // PLAY carries a single immutable font and status art. DS does not request
    // projected frames and would never see the usual in-game transcript.
    static int[] readFont(int[] words) {
        int count = words[0];
        if (count == 0) return null;
        if (count != 224 * 13 || count >= words.length)
            throw new IllegalStateException("Invalid menu font");
        return Arrays.copyOfRange(words, 1, count + 1);
    }

    // Called exclusively by the owning engine. Taking a request is the commit
    // point for input delivery. A pause cannot replay an accepted operation.
    boolean process(long handle) {
        Request r = pending.getAndSet(null);
        if (r == null) return false;
        if (pixels == null) pixels = new int[CAPACITY];
        if (PlayerActivity.home(handle, r.updateStatus, r.snapshot) != 0)
            throw new IllegalStateException("Invalid home menu state");
        int offset = TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 60000;
        int status = PlayerActivity.choose(handle, r.code, r.first, r.last,
                r.name, r.single, offset, pixels);
        if (status < STAY || status > MISS) throw new IllegalStateException("Save menu failed");
        if (status == STAY) {
            // Even a superseded request may carry a new pose. Keep its
            // immutable pixels ready for the subsequent layout revision.
            r.picture.read(pixels, r.single, cached, cachedSmile);
            cached = r.picture.sleep;
            cachedSmile = r.picture.smile;
        } else if (status != MISS) {
            if (status == PLAY) {
                menuFont = readFont(pixels);
                if (menuFont != null) noticeArt = new PlayerNotice.Art(pixels, menuFont.length + 1);
            }
            pixels = null;
            cached = null;
            cachedSmile = null;
        }
        owner.runOnUiThread(() -> complete(r, status));
        return true;
    }

    private void post(int code, int a, int b, int device, String label) {
        top.cancelTouch();
        busy = true;
        syncSleep();
        String audio = draft.audio == 0 ? "Original" : draft.audio == 1 ? "Enhanced" : "Enhanced+";
        String values = owner.updates.snapshot() + "\n" + audio
                + (draft.adaptive ? "\nAdaptatif" : "\nDS") + (draft.smooth ? "\n120 Hz" : "\n60 Hz")
                + (!draft.adaptive ? "\nIndisponible" : draft.depth ? "\nOui" : "\nNon")
                + (draft.realtime ? "\nTemps réel" : "\nTour par tour");
        pending.set(new Request(code, a, b, device, label, bottom == null, spare,
                owner.updates.status(), values));
        spare = null;
        LockSupport.unpark(engine);
    }

    private void redraw() {
        if (dirty && active && !busy && !closing && !detached) {
            dirty = false;
            post(DRAW, 0, 0, SYSTEM, null);
        } else syncSleep();
    }

    boolean updateOpen() { return !detached && !closing && front != null && front.page == 2; }

    void updateChanged() {
        // Avoid redrawing both large displays for background progress while playing,
        // browsing slots or entering a name. The next command takes a fresh snapshot.
        if (closing || detached || top.editing() || (front != null && front.page == 0
                && owner.updates.status() / 101 == PlayerUpdates.Phase.DOWNLOADING.ordinal())) return;
        dirty = true;
        redraw();
    }

    private void syncSleep() {
        top.syncSleep();
        if (bottom != null) bottom.syncSleep();
    }

    private void revoke() {
        top.cancelTouch();
        Request r = pending.getAndSet(null);
        if (r != null) {
            busy = false;
            spare = r.picture;
            if (r.code == DRAW) dirty = true;
        }
    }

    void activate(boolean running) {
        active = running;
        acceptAfter = SystemClock.uptimeMillis();
        if (!running && closing) owner.finishSaves(this, play);
        else if (!running) {
            revoke();
            syncSleep();
        }
        else redraw();
    }

    void layout(PlayerSurface secondary) {
        if (detached || closing) return;
        revoke();
        FrameLayout host = secondary != null && secondary.ready()
                ? (FrameLayout) secondary.getParent() : null;
        if (bottom != null && bottom.getParent() != host) {
            bottom.detach();
            bottom = null;
            dirty = true;
        }
        if (host != null && bottom == null) {
            bottom = new PlayerSavePanel(host, this, DETAIL);
            dirty = true;
        }
        redraw();
    }

    void cancelDevice(int device) {
        top.cancelDevice(device);
        Request r = pending.get();
        if (r != null && r.device == device && pending.compareAndSet(r, null)) {
            spare = r.picture;
            busy = false;
            syncSleep();
        }
    }

    void detach() {
        detached = true;
        revoke();
        top.detach();
        if (bottom != null) bottom.detach();
        front = spare = null;
    }

    private void complete(Request request, int status) {
        if (detached) return;
        if (status == PLAY || status == QUIT) {
            busy = false;
            closing = true;
            play = status == PLAY;
            if (!active) {
                owner.finishSaves(this, play);
                return;
            }
            if (bottom != null) bottom.fadeOut(null);
            top.fadeOut(() -> owner.finishSaves(this, play));
            return;
        }
        if (status == STAY) {
            Picture next = request.picture;
            if (next.setting >= 0) {
                if (next.direction == 0) owner.applyPreferences(draft);
                else {
                    draft.row = next.setting;
                    draft.move(0, next.direction);
                    dirty = true;
                }
            }
            if (next.page == 0 && front != null && front.page != 0) draft = owner.preferences();
            if (next.command != 0 && active && updateOpen())
                owner.updates.command(next.command, request.updateStatus);
        }
        busy = false;
        if (dirty || status == MISS) {
            spare = request.picture;
            redraw();
            return;
        }
        boolean pageChanged = front != null && front.page != request.picture.page;
        spare = front != null ? front : new Picture();
        front = request.picture;
        boolean animate = pageChanged || request.code >= CONFIRM && request.code != SCROLL
                && (request.code != TAP || request.first / WIDTH >= 896
                    || front.name != null || top.editing());
        top.present(front.top, front.name, animate, bottom == null ? front.sleep : null, front.smile);
        if (bottom != null) bottom.present(front.bottom, null, animate, front.sleep, null);
    }

    boolean ready() {
        return active && !busy && !dirty && !detached && !closing && front != null
                && owner.hasWindowFocus() && !owner.isFinishing();
    }

    private void send(int code, int a, int b, int device) {
        if (!ready()) return;
        String label = null;
        if (top.editing()) {
            if (code == CONFIRM) code = RENAME;
            if (code == RENAME || code == TAP) {
                label = Normalizer.normalize(top.name().trim(), Normalizer.Form.NFC);
            } else if (code != BACK) return;
        }
        post(code, a, b, device, label);
    }

    void back() {
        if (active && front == null && !closing) owner.finishSaves(this, false);
        else send(BACK, 0, 0, SYSTEM);
    }
    void enterName() { send(CONFIRM, 0, 0, SYSTEM); }
    void tap(int first, int last, int device) { send(TAP, first, last, device); }
    void scroll(int lines, int device) { send(SCROLL, lines, 0, device); }

    void move(int device, float x, float y) {
        int direction = Math.abs(y) >= Math.abs(x) ? (y > 0 ? DOWN : UP) : (x > 0 ? RIGHT : LEFT);
        send(direction, 0, 0, device);
    }

    boolean key(KeyEvent event) {
        int key = event.getKeyCode();
        int code;
        switch (key) {
            case KeyEvent.KEYCODE_BUTTON_A:
            case KeyEvent.KEYCODE_DPAD_CENTER:
            case KeyEvent.KEYCODE_ENTER:
            case KeyEvent.KEYCODE_NUMPAD_ENTER: code = CONFIRM; break;
            case KeyEvent.KEYCODE_ESCAPE:
            case KeyEvent.KEYCODE_BUTTON_B: code = BACK; break;
            default:
                // Text, accents, spaces and cursor movement belong to the editor.
                if (top.editing()) return KeyEvent.isGamepadButton(key);
                switch (key) {
                    case KeyEvent.KEYCODE_DPAD_UP: code = UP; break;
                    case KeyEvent.KEYCODE_DPAD_DOWN: code = DOWN; break;
                    case KeyEvent.KEYCODE_PAGE_UP:
                    case KeyEvent.KEYCODE_DPAD_LEFT: code = LEFT; break;
                    case KeyEvent.KEYCODE_PAGE_DOWN:
                    case KeyEvent.KEYCODE_DPAD_RIGHT: code = RIGHT; break;
                    case KeyEvent.KEYCODE_SPACE:
                    case KeyEvent.KEYCODE_A: code = CONFIRM; break;
                    case KeyEvent.KEYCODE_B: code = BACK; break;
                    case KeyEvent.KEYCODE_X:
                    case KeyEvent.KEYCODE_BUTTON_X: code = MANAGE; break;
                    case KeyEvent.KEYCODE_Y:
                    case KeyEvent.KEYCODE_BUTTON_Y: code = NEW; break;
                    case KeyEvent.KEYCODE_R:
                    case KeyEvent.KEYCODE_BUTTON_R1: code = DETAILS; break;
                    case KeyEvent.KEYCODE_BUTTON_START:
                    case KeyEvent.KEYCODE_F1: code = OPTIONS; break;
                    default: return KeyEvent.isGamepadButton(key);
                }
        }
        if (event.getAction() == KeyEvent.ACTION_DOWN && !event.isCanceled()
                && event.getEventTime() >= acceptAfter && !event.isCtrlPressed()
                && !event.isAltPressed() && !event.isMetaPressed()
                && (event.getRepeatCount() == 0 || code <= RIGHT)) {
            send(code, 0, 0, event.getDeviceId());
        }
        return true;
    }
}
