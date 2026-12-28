package org.skyfoundation.player;

import static android.view.KeyEvent.*;
import static org.junit.Assert.*;
import static org.robolectric.util.ReflectionHelpers.getField;

import android.hardware.input.InputManager;
import android.os.Handler;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import java.util.LinkedHashSet;
import java.util.Set;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.Implementation;
import org.robolectric.annotation.Implements;
import org.robolectric.annotation.LooperMode;
import org.robolectric.shadows.ShadowInputManager;

/** Call only listeners the Activity registered. No controller or system input. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35,
        shadows = {OptionsActivityCheck.Focus.class, ControllerCheck.Devices.class})
@LooperMode(LooperMode.Mode.PAUSED)
public final class ControllerCheck {
    @Implements(InputManager.class)
    public static final class Devices extends ShadowInputManager {
        static final Set<InputManager.InputDeviceListener> active = new LinkedHashSet<>();
        @Implementation protected void registerInputDeviceListener(
                InputManager.InputDeviceListener listener, Handler handler) {
            active.add(listener);
        }
        @Implementation protected void unregisterInputDeviceListener(
                InputManager.InputDeviceListener listener) {
            active.remove(listener);
        }
    }

    private OptionsActivityCheck host;
    private PlayerActivity activity;
    private static final int LEFT = KEYCODE_BUTTON_THUMBL;
    private static final int RIGHT = KEYCODE_BUTTON_THUMBR;

    @Before public void setup() throws Exception {
        Devices.active.clear();
        host = new OptionsActivityCheck();
        host.create();
        activity = getField(host, "activity");
        assertFalse("missing input observer", Devices.active.isEmpty());
    }
    @After public void close() {
        host.teardown();
        assertTrue("unreleased input observer", Devices.active.isEmpty());
    }

    private static void reconnect(int id) {
        for (InputManager.InputDeviceListener listener : Devices.active) listener.onInputDeviceRemoved(id);
        for (InputManager.InputDeviceListener listener : Devices.active) listener.onInputDeviceAdded(id);
    }

    private void send(int pad, int key, boolean down) {
        long time = SystemClock.uptimeMillis();
        assertTrue(activity.dispatchKeyEvent(new KeyEvent(time, time, down ? ACTION_DOWN : ACTION_UP,
                key, 0, 0, pad, 0, 0, InputDevice.SOURCE_GAMEPAD)));
    }

    private PlayerOptions draft() { return getField(activity, "options"); }
    private PlayerOptionsView menu() { return getField(activity, "menu"); }

    private void open() {
        send(1, LEFT, true);
        send(1, RIGHT, true);
        send(1, LEFT, false);
        send(1, RIGHT, false);
        assertNotNull(menu());
        assertEquals(0, draft().row);
    }

    private static MotionEvent event(int pad, int source, int action, float x, float y, float hatX, float hatY) {
        MotionEvent.PointerProperties p = new MotionEvent.PointerProperties();
        p.id = 0;
        p.toolType = source == InputDevice.SOURCE_TOUCHSCREEN ? MotionEvent.TOOL_TYPE_FINGER : MotionEvent.TOOL_TYPE_UNKNOWN;
        MotionEvent.PointerCoords c = new MotionEvent.PointerCoords();
        c.x = x;
        c.y = y;
        c.setAxisValue(MotionEvent.AXIS_HAT_X, hatX);
        c.setAxisValue(MotionEvent.AXIS_HAT_Y, hatY);
        long time = SystemClock.uptimeMillis();
        return MotionEvent.obtain(time, time, action, 1, new MotionEvent.PointerProperties[]{p},
                new MotionEvent.PointerCoords[]{c}, 0, 0, 1, 1, pad, 0, source, 0);
    }

    private void move(int pad, float y) {
        MotionEvent e = event(pad, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_MOVE, 0, y, 0, 0);
        try { assertTrue(activity.dispatchGenericMotionEvent(e)); } finally { e.recycle(); }
    }

    private void touch(PlayerOptionsView v, int device, int action) {
        MotionEvent e = event(device, InputDevice.SOURCE_TOUCHSCREEN, action, 300, 960, 0, 0);
        try { v.dispatchTouchEvent(e); } finally { e.recycle(); }
    }

    @Test public void allTwelveKeysKeepBriefPressesAndCancelMissingReleases() {
        int[] keys = {KEYCODE_BUTTON_A, KEYCODE_BUTTON_B, KEYCODE_BUTTON_SELECT, KEYCODE_BUTTON_START,
                KEYCODE_DPAD_RIGHT, KEYCODE_DPAD_LEFT, KEYCODE_DPAD_UP, KEYCODE_DPAD_DOWN,
                KEYCODE_BUTTON_R1, KEYCODE_BUTTON_L1, KEYCODE_BUTTON_X, KEYCODE_BUTTON_Y};
        for (int i = 0; i < keys.length; i++) {
            send(7, keys[i], true);
            send(7, keys[i], false);
            assertEquals(1 << i, activity.input().sample());
            assertEquals(0, activity.input().sample());
            send(7, keys[i], true);
            long now = SystemClock.uptimeMillis();
            assertTrue(activity.dispatchKeyEvent(new KeyEvent(now, now, ACTION_UP, keys[i],
                    0, 0, 7, 0, FLAG_CANCELED, InputDevice.SOURCE_GAMEPAD)));
            assertEquals(0, activity.input().sample());
        }
    }

    @Test public void dpadHatAndStickHaveSeparateReleaseThresholds() {
        PlayerInput in = activity.input();
        for (boolean hat : new boolean[]{true, false}) {
            float[] positions = {0.54f, 0.55f, 0.4f, 0.35f, 0.34f, -0.56f, -0.34f};
            int[] expected = {0, 16, 16, 16, 0, 32, 0};
            for (int i = 0; i < positions.length; i++) {
                MotionEvent e = event(7, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_MOVE,
                        hat ? 0 : positions[i], 0, hat ? positions[i] : 0, 0);
                try { assertTrue(activity.dispatchGenericMotionEvent(e)); } finally { e.recycle(); }
                assertEquals(expected[i], in.sample());
            }
        }
        move(7, 1);
        send(8, KEYCODE_DPAD_LEFT, true);
        assertEquals(128 | 32, in.sample());
        MotionEvent cancel = event(7, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_CANCEL, 0, 0, 0, 0);
        try { assertTrue(activity.dispatchGenericMotionEvent(cancel)); } finally { cancel.recycle(); }
        assertEquals(32, in.sample());
        send(7, KEYCODE_DPAD_RIGHT, true);
        assertEquals(0, in.sample());
        reconnect(7);
        assertEquals(32, in.sample());
        reconnect(8);
        assertEquals(0, in.sample());
    }

    @Test public void focusLossRequiresFreshInputEvenWithKeyRepeat() {
        send(7, KEYCODE_BUTTON_A, true);
        send(8, KEYCODE_BUTTON_B, true);
        assertEquals(3, activity.input().sample());
        OptionsActivityCheck.Focus.granted = false;
        activity.onWindowFocusChanged(false);
        assertEquals(0, activity.input().sample());
        OptionsActivityCheck.Focus.granted = true;
        activity.onWindowFocusChanged(true);
        long now = SystemClock.uptimeMillis();
        activity.dispatchKeyEvent(new KeyEvent(now, now, ACTION_DOWN, KEYCODE_BUTTON_A,
                1, 0, 7, 0, 0, InputDevice.SOURCE_GAMEPAD));
        assertEquals(0, activity.input().sample());
        send(7, KEYCODE_BUTTON_A, false);
        send(7, KEYCODE_BUTTON_A, true);
        assertEquals(1, activity.input().sample());
    }

    @Test public void reusedIdCannotCompleteAnOldChord() {
        send(7, LEFT, true);
        reconnect(7);
        send(7, RIGHT, true);
        assertNull("stale L3 completed a new R3 chord", menu());
    }

    @Test public void unrelatedRemovalDoesNotCancelAnotherChord() {
        send(7, LEFT, true);
        reconnect(8);
        send(7, RIGHT, true);
        assertNotNull(menu());
    }

    @Test public void neutralPacketFromAnotherControllerCannotRepeatAnOption() {
        open();
        move(7, 1);
        move(8, 0);
        move(7, 1);
        assertEquals(1, draft().row);
    }

    @Test public void optionLatchCannotSurviveReconnection() {
        open();
        move(7, 1);
        assertEquals(1, draft().row);
        reconnect(7);
        move(7, 1);
        assertEquals(2, draft().row);
    }

    @Test public void replacementTouchCannotApplyAStaleDraft() {
        open();
        PlayerOptionsView v = menu();
        v.layout(0, 0, 1240, 1080);
        touch(v, 7, MotionEvent.ACTION_DOWN);
        reconnect(7);
        touch(v, 7, MotionEvent.ACTION_UP);
        assertSame(v, menu());
        touch(v, 7, MotionEvent.ACTION_DOWN);
        reconnect(8);
        touch(v, 7, MotionEvent.ACTION_UP);
        assertNull(menu());
    }
}
