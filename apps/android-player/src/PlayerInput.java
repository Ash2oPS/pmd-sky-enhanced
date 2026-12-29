package org.skyfoundation.player;

import android.os.SystemClock;
import android.util.SparseArray;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;

/** Keep sources separate so releasing a key cannot release a still-held axis. */
final class PlayerInput {
    private static final int RIGHT = 16, LEFT = 32, UP = 64, DOWN = 128;

    private static final class Pad {
        int keys, hat, stick, pulse;
        int look, axisX = MotionEvent.AXIS_Z, axisY = MotionEvent.AXIS_RZ;
        boolean configured;
        float flat;

        private static boolean centered(InputDevice.MotionRange r) {
            return r != null && r.getMin() < 0 && r.getMax() > 0;
        }

        void configure(InputDevice d) {
            configured = true;
            if (d == null) return;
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
    }

    private final SparseArray<Pad> pads = new SparseArray<>();
    private long epoch;
    private volatile int look;

    int look() { return look; }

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
        pads.remove(id);
        updateLook();
        for (Contact c : contacts) {
            if (c != null && id == c.device) release(c, true);
        }
    }

    synchronized void clear() {
        pads.clear();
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
        if (bit == 0) return false;
        if (event.getEventTime() < epoch || (event.getAction() == KeyEvent.ACTION_DOWN
                && event.getRepeatCount() != 0 && !event.isCanceled())) return true;
        Pad pad = pad(event.getDeviceId());
        boolean pressed = event.getAction() == KeyEvent.ACTION_DOWN && !event.isCanceled();
        pad.change(pressed ? pad.keys | bit : pad.keys & ~bit, pad.hat, pad.stick);
        if (event.isCanceled()) pad.pulse &= ~bit;
        return true;
    }

    private static int axis(float value, int positive, int negative, int previous) {
        float hi = (previous & positive) != 0 ? 0.35f : 0.55f;
        float lo = (previous & negative) != 0 ? 0.35f : 0.55f;
        return value >= hi ? positive : value <= -lo ? negative : 0;
    }

    synchronized boolean axes(MotionEvent event) {
        if (!event.isFromSource(InputDevice.SOURCE_JOYSTICK)) return false;
        if (event.getEventTime() < epoch) return true;
        int id = event.getDeviceId();
        if (event.getActionMasked() == MotionEvent.ACTION_CANCEL) {
            pads.remove(id);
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
            pad.pulse = 0;
        }
        if ((keys & (RIGHT | LEFT)) == (RIGHT | LEFT)) keys &= ~(RIGHT | LEFT);
        if ((keys & (UP | DOWN)) == (UP | DOWN)) keys &= ~(UP | DOWN);
        return keys | (touch != 0 ? touch : tap);
    }
}
