package org.skyfoundation.player;

import android.os.SystemClock;
import android.util.SparseArray;
import android.util.SparseBooleanArray;
import android.util.SparseIntArray;
import android.util.SparseLongArray;
import android.view.InputDevice;
import android.view.InputEvent;
import android.view.KeyEvent;
import android.view.MotionEvent;

/** Keep sources separate so releasing a key cannot release a still-held axis. */
final class PlayerInput {
    private static final int RIGHT = 16, LEFT = 32, UP = 64, DOWN = 128;
    // Extension to the 12 DS bits in the engine's key word, never in the touch word.
    private static final int HELD = 1 << 12, EDGE = 1 << 13, SLOT_SHIFT = 14, CANCEL = 1 << 17;
    // Bits 8..23 of the JNI flags word are signed X and Y. Bit 24 is L2.
    private static final int DASH = 1 << 24;

    private static final class Pad {
        int keys, hat, stick, pulse;
        int look, axisX = MotionEvent.AXIS_Z, axisY = MotionEvent.AXIS_RZ;
        boolean configured;
        float flat, dead = 7849f / 32767f;
        InputDevice.MotionRange trigger, gas, leftTrigger, brake;
        int motion;
        boolean r2Key, r2Axis, l2Key, l2Axis, dashTap, blockDash, blockMotion;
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
            leftTrigger = d.getMotionRange(MotionEvent.AXIS_LTRIGGER);
            brake = d.getMotionRange(MotionEvent.AXIS_BRAKE);
            InputDevice.MotionRange lx = d.getMotionRange(MotionEvent.AXIS_X);
            InputDevice.MotionRange ly = d.getMotionRange(MotionEvent.AXIS_Y);
            if (centered(lx) && centered(ly)) {
                float zone = Math.max(lx.getFlat(), ly.getFlat());
                if (Float.isFinite(zone)) dead = Math.max(dead, Math.min(.45f, zone));
            }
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

        void dash(boolean key, boolean axis) {
            boolean previous = l2Key || l2Axis;
            l2Key = key;
            l2Axis = axis;
            if (!key && !axis) blockDash = false;
            else if (!previous && !blockDash) dashTap = true;
        }
    }

    private final SparseArray<Pad> pads = new SparseArray<>();
    private final SparseIntArray menuHeld = new SparseIntArray();
    private final SparseLongArray connectedAt = new SparseLongArray();
    private int controller = Integer.MIN_VALUE;
    private long epoch;
    private volatile int look;
    private Pad owner;
    private long armedAt, releasedAt;
    private int pendingMoves, sampledMoves, sampledMotion;

    int look() { return look; }

    /** The engine reads this alongside the immediately preceding sample(). */
    synchronized int moves() { return sampledMoves; }
    synchronized int motion() { return sampledMotion; }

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

    synchronized void usedController(int id) { controller = id; }
    synchronized int controller() { return controller; }
    synchronized boolean fresh(InputEvent event) {
        return event.getEventTime() >= connectedAt.get(event.getDeviceId(), epoch);
    }

    synchronized boolean onInputDeviceRemoved(int id) {
        boolean playing = controller == id;
        if (playing) controller = Integer.MIN_VALUE;
        cancelMoves(pads.get(id));
        connectedAt.put(id, SystemClock.uptimeMillis());
        menuHeld.delete(id);
        pads.remove(id);
        updateLook();
        for (Contact c : contacts) {
            if (c != null && id == c.device) release(c, true);
        }
        return playing;
    }

    // A held game action cannot confirm a draft. Conversely a digital
    // confirmation must return up before the game may sample it again.
    synchronized void retainButtons() {
        for (int i = 0; i < pads.size(); ++i) {
            Pad pad = pads.valueAt(i);
            int id = pads.keyAt(i), bits = pad.keys | (pad.r2Key ? HELD : 0) | (pad.l2Key ? DASH : 0);
            if (bits != 0) menuHeld.put(id, menuHeld.get(id) | bits);
        }
    }

    synchronized void forgetButtons() { menuHeld.clear(); }

    static boolean direction(int key) {
        return (button(key) & (RIGHT | LEFT | UP | DOWN)) != 0;
    }

    synchronized boolean directionHeld(int id) {
        return (menuHeld.get(id) & (RIGHT | LEFT | UP | DOWN)) != 0;
    }

    synchronized boolean menuButton(KeyEvent event, boolean modal) {
        if (!modal && menuHeld.size() == 0) return false;
        int code = event.getKeyCode();
        int bit = code == KeyEvent.KEYCODE_BUTTON_R2 ? HELD
                : code == KeyEvent.KEYCODE_BUTTON_L2 ? DASH : button(code);
        if (bit == 0) return false;
        int id = event.getDeviceId(), held = menuHeld.get(id);
        // A release may already be queued when the sheet opens. It can
        // retire a held bit, but never activate either side of the pause.
        if (event.getEventTime() < connectedAt.get(id, 0)) return true;
        if (event.getAction() == KeyEvent.ACTION_DOWN && !event.isCanceled()) {
            if (event.getEventTime() < epoch) return true;
            if (modal) menuHeld.put(id, held | bit);
        } else if ((held & bit) != 0) {
            if (held == bit) menuHeld.delete(id);
            else menuHeld.put(id, held & ~bit);
        }
        return (held & bit) != 0 || event.getEventTime() < epoch;
    }

    // A held analog trigger is reported again when motion resumes. Keep its
    // latch until neutral, but never let it re-arm an interrupted gesture.
    private void suspendAt(int i) {
        Pad pad = pads.valueAt(i);
        cancelMoves(pad);
        pad.blockMotion |= pad.motion != 0;
        pad.blockDash = pad.l2Axis;
        if (!pad.r2Axis && !pad.blockDash && !pad.blockMotion) pads.removeAt(i);
        else {
            pad.keys = pad.hat = pad.stick = pad.pulse = pad.look = pad.face = 0;
            pad.motion = 0;
            pad.r2Key = pad.l2Key = pad.dashTap = false;
        }
    }

    void clear() { clear(null); }

    synchronized void clear(SparseBooleanArray heldSticks) {
        connectedAt.clear();
        for (int i = pads.size() - 1; i >= 0; --i) {
            Pad pad = pads.valueAt(i);
            if (heldSticks != null && (pad.hat | pad.stick) != 0)
                heldSticks.put(pads.keyAt(i), true);
            suspendAt(i);
        }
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
        boolean dash = event.getKeyCode() == KeyEvent.KEYCODE_BUTTON_L2;
        if (bit == 0 && !dash && event.getKeyCode() != KeyEvent.KEYCODE_BUTTON_R2) return false;
        long time = event.getEventTime();
        if (!fresh(event)
                || (event.getAction() == KeyEvent.ACTION_DOWN && event.getRepeatCount() != 0
                && !event.isCanceled())) return true;
        Pad pad = pad(event.getDeviceId());
        boolean pressed = event.getAction() == KeyEvent.ACTION_DOWN && !event.isCanceled();
        if (pressed) controller = event.getDeviceId();
        if (dash) {
            pad.dash(pressed, pad.l2Axis);
            if (event.isCanceled()) pad.dashTap = false;
            return true;
        }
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

    private static boolean triggerAxis(Pad pad, MotionEvent event, int history) {
        float value = Math.max(pressure(event, MotionEvent.AXIS_RTRIGGER, history, pad.trigger),
                pressure(event, MotionEvent.AXIS_GAS, history, pad.gas));
        return value >= (pad.r2Axis ? .45f : .65f);
    }

    private static boolean dashAxis(Pad pad, MotionEvent event, int history) {
        float value = Math.max(pressure(event, MotionEvent.AXIS_LTRIGGER, history, pad.leftTrigger),
                pressure(event, MotionEvent.AXIS_BRAKE, history, pad.brake));
        return value >= (pad.l2Axis ? .45f : .65f);
    }

    private static int motionAxes(Pad pad, MotionEvent event) {
        float x = event.getAxisValue(MotionEvent.AXIS_X), y = event.getAxisValue(MotionEvent.AXIS_Y);
        float radius = (float) Math.sqrt(x * x + y * y);
        if (!Float.isFinite(radius) || radius <= pad.dead) return 0;
        float scale = 127f * Math.min(1f, (radius - pad.dead) / (1f - pad.dead)) / radius;
        return ((Math.round(x * scale) & 255) << 8) | ((Math.round(y * scale) & 255) << 16);
    }

    // Track physical levels without arming a gesture on resume.
    synchronized void menuAxes(MotionEvent event) {
        if (event.getActionMasked() != MotionEvent.ACTION_MOVE) return;
        int id = event.getDeviceId();
        Pad pad = pad(id);
        if (!pad.configured) pad.configure(event.getDevice());
        pad.r2Axis = triggerAxis(pad, event, -1);
        pad.l2Axis = pad.blockDash = dashAxis(pad, event, -1);
        pad.blockMotion = motionAxes(pad, event) != 0;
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
        if ((hat != 0 && hat != pad.hat) || (stick != 0 && stick != pad.stick)) controller = id;
        pad.change(pad.keys, hat, stick);
        if (!pad.configured) pad.configure(event.getDevice());
        int motion = motionAxes(pad, event);
        if (motion == 0) pad.blockMotion = false;
        if (!pad.blockMotion) {
            if (motion != 0 && motion != pad.motion) controller = id;
            pad.motion = motion;
        }
        // Motion samples can be coalesced, including a complete quick press.
        int count = event.getHistorySize();
        for (int i = 0; i <= count; ++i) {
            int h = i < count ? i : -1;
            long time = h < 0 ? event.getEventTime() : event.getHistoricalEventTime(h);
            if (time < start) continue;
            boolean pressed = triggerAxis(pad, event, h);
            if (pressed && !pad.r2Axis) controller = id;
            trigger(pad, pad.r2Key, pressed, time);
            boolean dash = dashAxis(pad, event, h);
            if (dash && !pad.l2Axis) controller = id;
            pad.dash(pad.l2Key, dash);
        }
        int next = pad.axisX < 0 ? 0 : PlayerCamera.stick(event.getAxisValue(pad.axisX),
                event.getAxisValue(pad.axisY), pad.flat);
        if (next != pad.look) {
            if (next != 0) controller = id;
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
        int best = 0, motion = 0, dash = 0;
        for (int i = 0; i < pads.size(); i++) {
            Pad pad = pads.valueAt(i);
            keys |= pad.keys | pad.hat | pad.stick | pad.pulse;
            pad.pulse = pad.face = 0;
            int x = (byte) (pad.motion >> 8), y = (byte) (pad.motion >> 16);
            int strength = x * x + y * y;
            if (strength > best) {
                motion = pad.motion;
                best = strength;
            }
            if (!pad.blockDash && (pad.l2Axis || pad.l2Key || pad.dashTap)) dash = DASH;
            pad.dashTap = false;
        }
        sampledMotion = motion | dash;
        sampledMoves = pendingMoves;
        pendingMoves = 0;
        if (owner != null && owner.held()) sampledMoves |= HELD;
        else owner = null;
        if ((keys & (RIGHT | LEFT)) == (RIGHT | LEFT)) keys &= ~(RIGHT | LEFT);
        if ((keys & (UP | DOWN)) == (UP | DOWN)) keys &= ~(UP | DOWN);
        return keys | (touch != 0 ? touch : tap);
    }
}
