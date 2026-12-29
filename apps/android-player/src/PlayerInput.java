package org.skyfoundation.player;

import android.os.SystemClock;
import android.util.SparseArray;
import android.util.SparseLongArray;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;

/** Keep sources separate so releasing a key cannot release a still-held axis. */
final class PlayerInput {
    private static final int RIGHT = 16, LEFT = 32, UP = 64, DOWN = 128;
    // Extension to the 12 DS bits in the engine's key word, never in the touch word.
    private static final int HELD = 1 << 12, EDGE = 1 << 13, SLOT_SHIFT = 14, CANCEL = 1 << 17;

    private static final class Pad {
        int keys, hat, stick, pulse;
        int look, axisX = MotionEvent.AXIS_Z, axisY = MotionEvent.AXIS_RZ;
        boolean configured;
        float flat;
        InputDevice.MotionRange trigger, gas;
        boolean r2Key, r2Axis;
        long faceTime;
        int face;

        private static boolean centered(InputDevice.MotionRange r) {
            return r != null && r.getMin() < 0 && r.getMax() > 0;
        }

        void configure(InputDevice d) {
            configured = true;
            if (d == null) return;
            trigger = d.getMotionRange(MotionEvent.AXIS_RTRIGGER);
            gas = d.getMotionRange(MotionEvent.AXIS_GAS);
            InputDevice.MotionRange x = d.getMotionRange(axisX), y = d.getMotionRange(axisY);
            // Some external pads declare centred RX/RY instead of Z/RZ.
            // Never use a one-sided trigger as an alternate stick.
            if (!centered(x) || !centered(y)) {
                boolean declared = x != null || y != null;
                x = d.getMotionRange(MotionEvent.AXIS_RX);
                y = d.getMotionRange(MotionEvent.AXIS_RY);
                if (!centered(x) || !centered(y)) {
                    if (declared) axisX = -1;
                    return;
                }
                axisX = MotionEvent.AXIS_RX;
                axisY = MotionEvent.AXIS_RY;
            }
            flat = Math.max(x.getFlat(), y.getFlat());
        }

        void change(int newKeys, int newHat, int newStick) {
            pulse |= (newKeys | newHat | newStick) & ~(keys | hat | stick);
            keys = newKeys;
            hat = newHat;
            stick = newStick;
        }

        boolean held() { return r2Key || r2Axis; }
    }

    private final SparseArray<Pad> pads = new SparseArray<>();
    private final SparseLongArray connectedAt = new SparseLongArray();
    private long epoch;
    private volatile int look;
    private Pad owner;
    private long armedAt, releasedAt;
    private int pendingMoves, sampledMoves;

    int look() { return look; }

    /** The engine reads this alongside the immediately preceding sample(). */
    synchronized int moves() { return sampledMoves; }

    private void cancelMoves(Pad pad) {
        if (owner == null || owner != pad) return;
        owner = null;
        pendingMoves = CANCEL;
    }

    // One gesture belongs to one connection. Axis and key reports may overlap,
    // and a different pad already holding R2 must not take over on release.
    private void trigger(Pad pad, boolean key, boolean axis, long time) {
        boolean wasHeld = pad.held();
        pad.r2Key = key;
        pad.r2Axis = axis;
        if (wasHeld) {
            if (owner == pad && !pad.held()) {
                releasedAt = time;
                choose(pad);
            }
            return;
        }
        if (!pad.held() || (owner != null && owner != pad)
                || pendingMoves == CANCEL) return;
        owner = pad;
        armedAt = time;
        releasedAt = Long.MAX_VALUE;
        pendingMoves |= EDGE;
    }

    // Both R2 edges can be coalesced into a motion batch. Match by event
    // time, regardless of whether that batch or the face button arrived first.
    private boolean matches(Pad pad) {
        return pad == owner && pad.faceTime >= armedAt && pad.faceTime <= releasedAt;
    }

    private void choose(Pad pad) {
        if (pad.face != 0 && matches(pad) && (pendingMoves >>> SLOT_SHIFT) == 0)
            pendingMoves |= pad.face << SLOT_SHIFT;
    }

    private static int slot(int bit) {
        switch (bit) {
            case 1: return 1;
            case 2: return 2;
            case 1024: return 3;
            case 2048: return 4;
            default: return 0;
        }
    }

    private void updateLook() {
        int best = 0;
        for (int i = 0; i < pads.size(); i++) {
            int current = pads.valueAt(i).look;
            if (PlayerCamera.strength(current) > PlayerCamera.strength(best)) best = current;
        }
        look = best;
    }

    // A surface can be replaced while its last tap is still pending. Device
    // IDs alone cannot distinguish panels or successive views on one panel.
    static final class Contact {
        private final int panel;
        private int device, touch, tap, virtualHeld, virtualTap;

        Contact(boolean bottom) { panel = bottom ? 1 : 0; }
    }

    private final Contact[] contacts = new Contact[2];
    private int lastStylus;

    private Pad pad(int id) {
        Pad pad = pads.get(id);
        if (pad == null) {
            pad = new Pad();
            pads.put(id, pad);
        }
        return pad;
    }

    synchronized void onInputDeviceRemoved(int id) {
        cancelMoves(pads.get(id));
        connectedAt.put(id, SystemClock.uptimeMillis());
        pads.remove(id);
        updateLook();
        for (Contact c : contacts) {
            if (c != null && id == c.device) release(c, true);
        }
    }

    // A held analog trigger is reported again when motion resumes. Keep its
    // latch until neutral, but never let it re-arm an interrupted gesture.
    private void suspendAt(int i) {
        Pad pad = pads.valueAt(i);
        cancelMoves(pad);
        if (!pad.r2Axis) pads.removeAt(i);
        else {
            pad.keys = pad.hat = pad.stick = pad.pulse = pad.look = pad.face = 0;
            pad.r2Key = false;
        }
    }

    synchronized void clear() {
        connectedAt.clear();
        for (int i = pads.size() - 1; i >= 0; --i) suspendAt(i);
        look = 0;
        epoch = SystemClock.uptimeMillis();
        for (Contact c : contacts) if (c != null) release(c, true);
    }

    private static int button(int code) {
        switch (code) {
            case KeyEvent.KEYCODE_BUTTON_A: return 1;
            case KeyEvent.KEYCODE_BUTTON_B: return 2;
            case KeyEvent.KEYCODE_BUTTON_SELECT: return 4;
            case KeyEvent.KEYCODE_BUTTON_START: return 8;
            case KeyEvent.KEYCODE_DPAD_RIGHT: return RIGHT;
            case KeyEvent.KEYCODE_DPAD_LEFT: return LEFT;
            case KeyEvent.KEYCODE_DPAD_UP: return UP;
            case KeyEvent.KEYCODE_DPAD_DOWN: return DOWN;
            case KeyEvent.KEYCODE_BUTTON_R1: return 256;
            case KeyEvent.KEYCODE_BUTTON_L1: return 512;
            case KeyEvent.KEYCODE_BUTTON_X: return 1024;
            case KeyEvent.KEYCODE_BUTTON_Y: return 2048;
            default: return 0;
        }
    }

    synchronized boolean key(KeyEvent event) {
        int bit = button(event.getKeyCode());
        if (bit == 0 && event.getKeyCode() != KeyEvent.KEYCODE_BUTTON_R2) return false;
        long time = event.getEventTime();
        if (time < connectedAt.get(event.getDeviceId(), epoch)
                || (event.getAction() == KeyEvent.ACTION_DOWN && event.getRepeatCount() != 0
                && !event.isCanceled())) return true;
        Pad pad = pad(event.getDeviceId());
        boolean pressed = event.getAction() == KeyEvent.ACTION_DOWN && !event.isCanceled();
        if (bit == 0) {
            if (event.isCanceled()) cancelMoves(pad);
            trigger(pad, pressed, pad.r2Axis, time);
            return true;
        }
        int slot = slot(bit);
        if (slot != 0 && pressed && (pad.keys & bit) == 0) {
            // Before R2 remember the most recent timestamp for simultaneous
            // presses. Once held, retain the first newly eligible button only.
            if (pad.face == 0 || (!matches(pad) && time > pad.faceTime)) {
                pad.face = slot;
                pad.faceTime = time;
            }
        } else if (slot != 0 && event.isCanceled()) {
            if (pad.face == slot) pad.face = 0;
            if (owner == pad && (pendingMoves >>> SLOT_SHIFT) == slot) pendingMoves &= EDGE;
        }
        pad.change(pressed ? pad.keys | bit : pad.keys & ~bit, pad.hat, pad.stick);
        if (event.isCanceled()) pad.pulse &= ~bit;
        return true;
    }

    private static int axis(float value, int positive, int negative, int previous) {
        float hi = (previous & positive) != 0 ? 0.35f : 0.55f;
        float lo = (previous & negative) != 0 ? 0.35f : 0.55f;
        return value >= hi ? positive : value <= -lo ? negative : 0;
    }

    private static float pressure(MotionEvent event, int axis, int history, InputDevice.MotionRange range) {
        float value = history < 0 ? event.getAxisValue(axis)
                : event.getHistoricalAxisValue(axis, history);
        if (range != null) {
            if (range.getMax() <= range.getMin()) return 0;
            value = (value - range.getMin()) / range.getRange();
        }
        return Float.isFinite(value) ? value : 0;
    }

    synchronized boolean axes(MotionEvent event) {
        if (!event.isFromSource(InputDevice.SOURCE_JOYSTICK)) return false;
        int id = event.getDeviceId();
        long start = connectedAt.get(id, epoch);
        if (event.getEventTime() < start) return true;
        if (event.getActionMasked() == MotionEvent.ACTION_CANCEL) {
            int i = pads.indexOfKey(id);
            if (i >= 0) suspendAt(i);
            updateLook();
            return true;
        }
        if (event.getActionMasked() != MotionEvent.ACTION_MOVE) return false;
        Pad pad = pad(id);
        int hat = axis(event.getAxisValue(MotionEvent.AXIS_HAT_X), RIGHT, LEFT, pad.hat)
                | axis(event.getAxisValue(MotionEvent.AXIS_HAT_Y), DOWN, UP, pad.hat);
        int stick = axis(event.getAxisValue(MotionEvent.AXIS_X), RIGHT, LEFT, pad.stick)
                | axis(event.getAxisValue(MotionEvent.AXIS_Y), DOWN, UP, pad.stick);
        pad.change(pad.keys, hat, stick);
        if (!pad.configured) pad.configure(event.getDevice());
        // Motion samples can be coalesced, including a complete quick press.
        int count = event.getHistorySize();
        for (int i = 0; i <= count; ++i) {
            int h = i < count ? i : -1;
            long time = h < 0 ? event.getEventTime() : event.getHistoricalEventTime(h);
            if (time < start) continue;
            float value = Math.max(pressure(event, MotionEvent.AXIS_RTRIGGER, h, pad.trigger),
                    pressure(event, MotionEvent.AXIS_GAS, h, pad.gas));
            trigger(pad, pad.r2Key, value >= (pad.r2Axis ? .45f : .65f), time);
        }
        int next = pad.axisX < 0 ? 0 : PlayerCamera.stick(event.getAxisValue(pad.axisX),
                event.getAxisValue(pad.axisY), pad.flat);
        if (next != pad.look) {
            pad.look = next;
            updateLook();
        }
        return true;
    }

    private void begin(Contact c, int device) {
        Contact old = contacts[c.panel];
        if (old != null && (old != c || old.device != device)) release(old, true);
        c.device = device;
        contacts[c.panel] = c;
    }

    // Zero denotes no stylus. Valid coordinates are encoded with a one-unit bias.
    synchronized void point(Contact c, int device, int x, int y, boolean first) {
        if (first) begin(c, device);
        else if (contacts[c.panel] != c || device != c.device) return;
        lastStylus = c.panel;
        c.touch = ((x + 1) << 12) | ((y + 1) << 21);
        if (first) c.tap = c.touch;
    }

    // Touch capabilities are independent of every physical controller. Keep
    // short taps until the next guest step, just like quick physical presses.
    synchronized void virtualKey(Contact c, int device, int bit) {
        if (bit != 1 && bit != 2 && bit != 1024) return;
        begin(c, device);
        c.virtualHeld = bit;
        c.virtualTap |= bit;
    }

    synchronized void release(Contact c, boolean cancel) {
        if (contacts[c.panel] != c) return;
        c.touch = c.virtualHeld = 0;
        if (cancel) c.tap = c.virtualTap = 0;
        if ((c.tap | c.virtualTap) == 0) contacts[c.panel] = null;
    }

    static int x(int state) { return ((state >>> 12) & 511) - 1; }
    static int y(int state) { return ((state >>> 21) & 255) - 1; }

    synchronized int sample() {
        int keys = 0, touch = 0, tap = 0;
        if (owner != null) choose(owner);
        for (int i = 0; i < contacts.length; i++) {
            Contact c = contacts[lastStylus ^ i];
            if (c == null) continue;
            keys |= c.virtualHeld | c.virtualTap;
            if (touch == 0) touch = c.touch;
            if (tap == 0) tap = c.tap;
            c.virtualTap = c.tap = 0;
            if ((c.touch | c.virtualHeld) == 0) contacts[c.panel] = null;
        }
        for (int i = 0; i < pads.size(); i++) {
            Pad pad = pads.valueAt(i);
            keys |= pad.keys | pad.hat | pad.stick | pad.pulse;
            pad.pulse = pad.face = 0;
        }
        sampledMoves = pendingMoves;
        pendingMoves = 0;
        if (owner != null && owner.held()) sampledMoves |= HELD;
        else owner = null;
        if ((keys & (RIGHT | LEFT)) == (RIGHT | LEFT)) keys &= ~(RIGHT | LEFT);
        if ((keys & (UP | DOWN)) == (UP | DOWN)) keys &= ~(UP | DOWN);
        return keys | (touch != 0 ? touch : tap);
    }
}
