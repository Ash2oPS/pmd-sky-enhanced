package org.skyfoundation.player;

import android.hardware.input.InputManager;
import android.os.SystemClock;
import android.util.SparseArray;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;

/** Keep sources separate so releasing a key cannot release a still-held axis. */
final class PlayerInput implements InputManager.InputDeviceListener {
    private static final int RIGHT = 16, LEFT = 32, UP = 64, DOWN = 128;

    private static final class Pad {
        int keys, hat, stick, pulse;

        void change(int newKeys, int newHat, int newStick) {
            pulse |= (newKeys | newHat | newStick) & ~(keys | hat | stick);
            keys = newKeys;
            hat = newHat;
            stick = newStick;
        }
    }

    private final SparseArray<Pad> pads = new SparseArray<>();
    private long epoch;
    private int touch, tap, virtualHeld, virtualTap;
    private int stylusDevice = Integer.MIN_VALUE;

    private Pad pad(int id) {
        Pad pad = pads.get(id);
        if (pad == null) {
            pad = new Pad();
            pads.put(id, pad);
        }
        return pad;
    }

    @Override public void onInputDeviceAdded(int id) { onInputDeviceRemoved(id); }
    @Override public void onInputDeviceChanged(int id) { onInputDeviceRemoved(id); }
    @Override public synchronized void onInputDeviceRemoved(int id) {
        pads.remove(id);
        if (stylusDevice == id) release(true);
    }

    synchronized void clear() {
        pads.clear();
        epoch = SystemClock.uptimeMillis();
        release(true);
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
            return true;
        }
        if (event.getActionMasked() != MotionEvent.ACTION_MOVE) return false;
        Pad pad = pad(id);
        int hat = axis(event.getAxisValue(MotionEvent.AXIS_HAT_X), RIGHT, LEFT, pad.hat)
                | axis(event.getAxisValue(MotionEvent.AXIS_HAT_Y), DOWN, UP, pad.hat);
        int stick = axis(event.getAxisValue(MotionEvent.AXIS_X), RIGHT, LEFT, pad.stick)
                | axis(event.getAxisValue(MotionEvent.AXIS_Y), DOWN, UP, pad.stick);
        pad.change(pad.keys, hat, stick);
        return true;
    }

    // Zero denotes no stylus. Valid coordinates are encoded with a one-unit bias.
    synchronized void point(int device, int x, int y, boolean first) {
        if (first) stylusDevice = device;
        else if (device != stylusDevice) return;
        touch = ((x + 1) << 12) | ((y + 1) << 21);
        if (first) tap = touch;
    }

    // Touch capabilities are independent of every physical controller. Keep
    // short taps until the next guest step, just like quick physical presses.
    synchronized void virtualKey(int device, int bit) {
        if (bit != 1 && bit != 2 && bit != 1024) return;
        stylusDevice = device;
        virtualHeld = bit;
        virtualTap |= bit;
    }

    synchronized void release(boolean cancel) {
        stylusDevice = Integer.MIN_VALUE;
        touch = 0;
        virtualHeld = 0;
        if (cancel) tap = virtualTap = 0;
    }

    static int x(int state) { return ((state >>> 12) & 511) - 1; }
    static int y(int state) { return ((state >>> 21) & 255) - 1; }

    synchronized int sample() {
        int keys = virtualHeld | virtualTap;
        virtualTap = 0;
        for (int i = 0; i < pads.size(); i++) {
            Pad pad = pads.valueAt(i);
            keys |= pad.keys | pad.hat | pad.stick | pad.pulse;
            pad.pulse = 0;
        }
        if ((keys & (RIGHT | LEFT)) == (RIGHT | LEFT)) keys &= ~(RIGHT | LEFT);
        if ((keys & (UP | DOWN)) == (UP | DOWN)) keys &= ~(UP | DOWN);
        int result = keys | (touch != 0 ? touch : tap);
        tap = 0;
        return result;
    }
}
