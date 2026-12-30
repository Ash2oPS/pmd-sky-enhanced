package org.skyfoundation.player;

import static android.view.KeyEvent.*;
import static org.junit.Assert.*;
import static org.robolectric.util.ReflectionHelpers.getField;
import static org.robolectric.util.ReflectionHelpers.setField;

import android.hardware.input.InputManager;
import android.os.Handler;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.widget.FrameLayout;
import java.time.Duration;
import java.util.LinkedHashSet;
import java.util.Set;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.Implementation;
import org.robolectric.annotation.Implements;
import org.robolectric.annotation.LooperMode;
import org.robolectric.shadow.api.Shadow;
import org.robolectric.shadows.InputDeviceBuilder;
import org.robolectric.shadows.ShadowInputEvent;
import org.robolectric.shadows.ShadowInputManager;
import org.robolectric.shadows.ShadowSystemClock;

/** Call only listeners the Activity registered. No controller or system input. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35,
        shadows = {OptionsActivityCheck.Focus.class, ControllerCheck.Devices.class})
@LooperMode(LooperMode.Mode.PAUSED)
public final class ControllerCheck {
    @Implements(InputManager.class)
    public static final class Devices extends ShadowInputManager {
        static final Set<InputManager.InputDeviceListener> active = new LinkedHashSet<>();
        static InputDevice physical;
        @Implementation protected InputDevice getInputDevice(int id) {
            return physical != null && id == physical.getId() ? physical : null;
        }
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
        Devices.physical = null;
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
        sendAt(pad, key, down, SystemClock.uptimeMillis(), 0, 0);
    }

    private void sendAt(int pad, int key, boolean down, long time, int repeat, int flags) {
        assertTrue(activity.dispatchKeyEvent(new KeyEvent(time, time, down ? ACTION_DOWN : ACTION_UP,
                key, repeat, 0, pad, 0, flags, InputDevice.SOURCE_GAMEPAD)));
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

    private void tap(int pad, int code) {
        send(pad, code, true);
        send(pad, code, false);
    }

    private void realtime() {
        open();
        rhythm(1);
        tap(1, KEYCODE_DPAD_RIGHT);
        tap(1, KEYCODE_BUTTON_A);
        assertNull(menu());
        assertTrue((boolean) getField(activity, "realtime"));
    }

    private void rhythm(int pad) {
        tap(pad, KEYCODE_DPAD_UP);
        assertEquals(PlayerOptions.VISUALS, draft().row);
        tap(pad, KEYCODE_DPAD_UP);
        assertEquals(PlayerOptions.RHYTHM, draft().row);
    }

    @Test public void onlyLosingTheActiveControllerPausesALiveDungeon() {
        PlayerMoves diamond = getField(activity, "diamond");
        setField(diamond, "inDungeon", true);
        tap(7, KEYCODE_BUTTON_A);
        reconnect(7);
        assertNull(menu()); // Turn-based dungeon.
        realtime();
        tap(7, KEYCODE_BUTTON_A);
        reconnect(7);
        assertNull(menu()); // Outside a dungeon.
        setField(diamond, "inDungeon", true);
        move(7, 1);
        move(8, 0);
        reconnect(8);
        assertNull(menu());
        activity.onInputDeviceChanged(7);
        assertNull(menu());
        reconnect(7);
        assertNotNull(menu());
        assertEquals(4, draft().row);
        assertTrue(draft().realtime);
        assertEquals(0, activity.input().sample());
        tap(9, KEYCODE_BUTTON_B);
        assertNull(menu());
        assertEquals(0, activity.input().sample());
        assertTrue((boolean) getField(activity, "realtime"));
        setField(diamond, "inDungeon", true);
        pressure(7, .8f, 0, null);
        sample(0, HELD | EDGE);
        reconnect(7);
        assertNotNull(menu());
        sample(0, CANCEL);
    }

    @Test public void movementAndTriggerHeldAcrossOptionsMustReturnToNeutral() {
        move(7, 1);
        sample(128, 0);
        open();
        move(7, 1);
        assertEquals(0, draft().row);
        pressure(8, 1, 0, null);
        rhythm(1);
        tap(1, KEYCODE_DPAD_LEFT);
        tap(1, KEYCODE_BUTTON_A);
        assertTrue((boolean) getField(activity, "realtime"));
        move(7, 1);
        pressure(8, 1, 0, null);
        sample(0, 0);
        move(7, 0);
        pressure(8, 0, 0, null);
        move(7, -1);
        pressure(8, 1, 0, null);
        sample(64, HELD | EDGE);
        OptionsActivityCheck.Focus.granted = false;
        activity.onWindowFocusChanged(false);
        OptionsActivityCheck.Focus.granted = true;
        activity.onWindowFocusChanged(true);
        move(7, -1);
        pressure(8, 1, 0, null);
        sample(0, CANCEL);
        sample(0, 0);
        move(7, 0);
        pressure(8, 0, 0, null);
        move(7, 1);
        sample(128, 0);
    }

    @Test public void disconnectWhileListenersAreSuspendedNeedsExplicitResume() {
        PlayerMoves diamond = getField(activity, "diamond");
        ActivityController<PlayerActivity> controller = getField(host, "controller");
        realtime();
        Devices.physical = InputDeviceBuilder.newBuilder().setId(7).setName("Active controller")
                .setSources(InputDevice.SOURCE_GAMEPAD | InputDevice.SOURCE_JOYSTICK).build();
        for (boolean detached : new boolean[]{false, true}) {
            tap(7, KEYCODE_BUTTON_A);
            sample(1, 0);
            setField(diamond, "inDungeon", true);
            controller.pause();
            assertTrue(Devices.active.isEmpty());
            if (detached) Devices.physical = null;
            controller.resume();
            assertFalse(Devices.active.isEmpty());
            if (!detached) {
                assertNull(menu());
                continue;
            }
            assertNotNull(menu());
            assertEquals(4, draft().row);
            assertTrue(draft().realtime);
            reconnect(7);
            assertNotNull(menu());
            tap(8, KEYCODE_BUTTON_B);
            assertNull(menu());
            sample(0, 0);
        }
    }

    @Test public void inputFromBeforePauseCannotSelectOrApplyRhythm() {
        long before = SystemClock.uptimeMillis();
        MotionEvent motion = event(7, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_MOVE, 1, 0, 0, 0);
        ShadowSystemClock.advanceBy(Duration.ofMillis(5));
        open();
        rhythm(1);
        try { assertTrue(activity.dispatchGenericMotionEvent(motion)); }
        finally { motion.recycle(); }
        assertFalse(draft().realtime);
        tap(1, KEYCODE_DPAD_LEFT);
        sendAt(7, KEYCODE_BUTTON_A, true, before, 0, 0);
        assertNotNull(menu());
        assertTrue(draft().realtime);
        assertFalse((boolean) getField(activity, "realtime"));
        tap(1, KEYCODE_BUTTON_B);
        sample(0, 0);
    }

    @Test public void heldActionsAndDigitalDirectionsCannotCrossThePauseInEitherDirection() {
        int[] held = {KEYCODE_BUTTON_A, KEYCODE_BUTTON_B, KEYCODE_DPAD_UP};
        for (int code : held) send(7, code, true);
        sample(1 | 2 | 64, 0);
        open();
        for (int code : held) {
            // Some controllers send duplicate down reports with repeatCount=0.
            send(7, code, true);
            assertNotNull(menu());
            assertEquals(0, draft().row);
            send(7, code, false);
        }
        tap(7, KEYCODE_DPAD_UP);
        send(7, KEYCODE_DPAD_UP, true);
        assertEquals(4, draft().row);
        send(7, KEYCODE_DPAD_LEFT, true);
        send(7, KEYCODE_DPAD_LEFT, true);
        assertTrue(draft().realtime);
        send(7, KEYCODE_BUTTON_A, true);
        assertNull(menu());
        for (int code : new int[]{KEYCODE_BUTTON_A, KEYCODE_DPAD_LEFT, KEYCODE_DPAD_UP}) {
            send(7, code, true);
            sample(0, 0);
            send(7, code, false);
        }
        tap(7, KEYCODE_BUTTON_A);
        sample(1, 0);
        open();
        send(7, KEYCODE_BUTTON_B, true);
        assertNull(menu());
        send(7, KEYCODE_BUTTON_B, true);
        sample(0, 0);
        send(7, KEYCODE_BUTTON_B, false);
        tap(7, KEYCODE_BUTTON_B);
        sample(2, 0);
    }

    @Test public void aDifferentControllerCanApplyAndHeldActionsNeverSurviveAReconnect() {
        send(7, KEYCODE_BUTTON_A, true);
        open();
        rhythm(8);
        tap(8, KEYCODE_DPAD_RIGHT);
        tap(8, KEYCODE_BUTTON_A);
        assertTrue((boolean) getField(activity, "realtime"));
        sample(0, 0);
        reconnect(7);
        tap(7, KEYCODE_BUTTON_A);
        sample(1, 0);
    }

    @Test public void aQueuedReleaseCanRetireAnOldPressWithoutConfirmingTheMenu() {
        long before = SystemClock.uptimeMillis();
        send(7, KEYCODE_BUTTON_A, true);
        ShadowSystemClock.advanceBy(Duration.ofMillis(10));
        open();
        sendAt(7, KEYCODE_BUTTON_A, false, before + 1, 0, 0);
        assertNotNull(menu());
        tap(7, KEYCODE_BUTTON_A);
        assertNull(menu());
        sample(0, 0);
    }

    @Test public void aDpadReportingKeyAndHatChangesTheRhythmOnlyOnce() {
        for (boolean hatFirst : new boolean[]{true, false}) {
            open();
            rhythm(1);
            if (!hatFirst) send(7, KEYCODE_DPAD_RIGHT, true);
            MotionEvent hat = event(7, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_MOVE, 0, 0, 1, 0);
            try { assertTrue(activity.dispatchGenericMotionEvent(hat)); } finally { hat.recycle(); }
            if (hatFirst) send(7, KEYCODE_DPAD_RIGHT, true);
            assertTrue(draft().realtime);
            send(7, KEYCODE_DPAD_RIGHT, false);
            move(7, 0);
            tap(1, KEYCODE_BUTTON_B);
            assertNull(menu());
            sample(0, 0);
        }
    }

    @Test public void layoutChangeCannotReplayAHeldMoveOrHideAnImmediateDisconnect() {
        realtime();
        PlayerMoves diamond = getField(activity, "diamond");
        setField(diamond, "inDungeon", true);
        setField(diamond, "published", 2);
        send(7, R2, true);
        send(7, KEYCODE_BUTTON_A, true);
        tap(7, RIGHT);
        assertFalse(activity.adaptive());
        sample(0, CANCEL);
        send(7, KEYCODE_BUTTON_A, true);
        send(7, R2, true);
        sample(0, 0);
        reconnect(7);
        assertNotNull(menu());
        assertEquals(4, draft().row);
    }

    private static void point(View view, int source, int action, int x, int y) {
        MotionEvent e = event(source, InputDevice.SOURCE_TOUCHSCREEN, action, x, y, 0, 0);
        try { assertTrue(view.dispatchTouchEvent(e)); } finally { e.recycle(); }
    }

    @Test public void stackedDsTouchKeepsTheStylusAndTargetsOnlyTheDrawnDiamond() {
        realtime();
        tap(1, RIGHT);
        assertFalse(activity.adaptive());
        PlayerSurface main = getField(activity,"primary");
        PlayerMoves diamond = getField(activity,"diamond");
        FrameLayout root = (FrameLayout) main.getParent();
        root.layout(0,0,1920,1080);
        main.layout(0,0,1920,1080);
        diamond.layout(0,0,1920,1080);
        setField(main,"shown",new PlayerLayout(1920,1080,true));
        setField(diamond,"published",1); // The temporary R2 reminder.
        for (int action : new int[]{MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP})
            point(root,5,action,960,732);
        int state = activity.input().sample();
        assertEquals(128,PlayerInput.x(state));
        assertEquals(96,PlayerInput.y(state));
        assertEquals(0,diamond.sample(0));
        for (int action : new int[]{MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP})
            point(root,5,action,1750,1000);
        sample(0,0);
        assertEquals(HELD | EDGE,diamond.sample(0));
        setField(diamond,"published",2);
        point(root,5,MotionEvent.ACTION_DOWN,1740,855);
        point(diamond,8,MotionEvent.ACTION_DOWN,1740,855);
        point(diamond,8,MotionEvent.ACTION_UP,1740,855);
        point(root,5,MotionEvent.ACTION_UP,1740,855);
        assertEquals(HELD,diamond.sample(0));
        for (int action : new int[]{MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP})
            point(root,5,action,1740,855);
        assertEquals(HELD | (1 << 14),diamond.sample(0));
        sample(0,0);
        // A resize must retire the old contact, including on the primary.
        point(root,5,MotionEvent.ACTION_DOWN,1740,855);
        main.surfaceChanged(main.getHolder(),0,1240,1080);
        point(root,5,MotionEvent.ACTION_UP,1740,855);
        assertEquals(CANCEL,diamond.sample(0));
        sample(0,0);
    }

    private static MotionEvent event(int pad, int source, int action, float x, float y, float hatX, float hatY) {
        return event(pad, source, action, x, y, hatX, hatY, 0, 0);
    }

    private static MotionEvent event(int pad, int source, int action, float x, float y,
            float hatX, float hatY, float z, float rz) {
        return event(pad, source, action, x, y, hatX, hatY, z, rz, 0, 0);
    }

    private static MotionEvent event(int pad, int source, int action, float x, float y,
            float hatX, float hatY, float z, float rz, float rx, float ry) {
        MotionEvent.PointerProperties p = new MotionEvent.PointerProperties();
        p.id = 0;
        p.toolType = source == InputDevice.SOURCE_TOUCHSCREEN ? MotionEvent.TOOL_TYPE_FINGER : MotionEvent.TOOL_TYPE_UNKNOWN;
        MotionEvent.PointerCoords c = new MotionEvent.PointerCoords();
        c.x = x;
        c.y = y;
        c.setAxisValue(MotionEvent.AXIS_HAT_X, hatX);
        c.setAxisValue(MotionEvent.AXIS_HAT_Y, hatY);
        c.setAxisValue(MotionEvent.AXIS_Z, z);
        c.setAxisValue(MotionEvent.AXIS_RZ, rz);
        c.setAxisValue(MotionEvent.AXIS_RX, rx);
        c.setAxisValue(MotionEvent.AXIS_RY, ry);
        long time = SystemClock.uptimeMillis();
        return MotionEvent.obtain(time, time, action, 1, new MotionEvent.PointerProperties[]{p},
                new MotionEvent.PointerCoords[]{c}, 0, 0, 1, 1, pad, 0, source, 0);
    }

    private void move(int pad, float y) {
        MotionEvent e = event(pad, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_MOVE, 0, y, 0, 0);
        try { assertTrue(activity.dispatchGenericMotionEvent(e)); } finally { e.recycle(); }
    }

    private void look(int pad, float left, float x, float y) {
        MotionEvent e = event(pad, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_MOVE,
                left, 0, 0, 0, x, y);
        try { assertTrue(activity.dispatchGenericMotionEvent(e)); } finally { e.recycle(); }
    }

    private static final int R2 = KEYCODE_BUTTON_R2;
    private static final int HELD = 1 << 12, EDGE = 1 << 13, CANCEL = 1 << 17;

    // Both words belong to one sample. Reading the extension must never
    // consume another DS sample, including the last touch of a short tap.
    private void sample(int ds, int moves) {
        PlayerInput in = activity.input();
        assertEquals(ds, in.sample());
        assertEquals(moves, in.moves());
        assertEquals(moves, in.moves());
    }

    private static MotionEvent pressureEvent(int pad, float trigger, float gas, long time) {
        return triggers(pad, trigger, gas, 0, 0, time);
    }

    private static MotionEvent triggers(int pad, float trigger, float gas, float left, float brake, long time) {
        MotionEvent.PointerProperties p = new MotionEvent.PointerProperties();
        p.id = 0;
        MotionEvent.PointerCoords c = new MotionEvent.PointerCoords();
        c.setAxisValue(MotionEvent.AXIS_RTRIGGER, trigger);
        c.setAxisValue(MotionEvent.AXIS_GAS, gas);
        c.setAxisValue(MotionEvent.AXIS_LTRIGGER, left);
        c.setAxisValue(MotionEvent.AXIS_BRAKE, brake);
        return MotionEvent.obtain(time, time, MotionEvent.ACTION_MOVE, 1,
                new MotionEvent.PointerProperties[]{p}, new MotionEvent.PointerCoords[]{c},
                0, 0, 1, 1, pad, 0, InputDevice.SOURCE_JOYSTICK, 0);
    }

    private void pressure(int pad, float trigger, float gas, InputDevice device) {
        MotionEvent e = pressureEvent(pad, trigger, gas, SystemClock.uptimeMillis());
        if (device != null) Shadow.<ShadowInputEvent>extract(e).setDevice(device);
        try { assertTrue(activity.dispatchGenericMotionEvent(e)); } finally { e.recycle(); }
    }

    private void analog(MotionEvent event) {
        try { assertTrue(activity.dispatchGenericMotionEvent(event)); } finally { event.recycle(); }
    }

    @Test public void liveMovementKeepsAnalogAngleAndLeavesTheDsWordIntact() {
        PlayerInput in = activity.input();
        int source = InputDevice.SOURCE_JOYSTICK;
        analog(event(7, source, MotionEvent.ACTION_MOVE, .1f, -.15f, 0, 0));
        sample(0, 0);
        assertEquals(0, in.motion());
        analog(event(7, source, MotionEvent.ACTION_MOVE, .46f, -.22f, 0, 0));
        sample(0, 0);
        int slow = in.motion(), x = (byte) (slow >> 8), y = (byte) (slow >> 16);
        assertTrue(y < 0 && x > -y && x < 64);
        assertEquals(7, in.controller());
        analog(event(8, source, MotionEvent.ACTION_MOVE, -1, 1, 0, 0));
        sample(32 | 128, 0);
        assertEquals(-90, (byte) (in.motion() >> 8));
        assertEquals(90, (byte) (in.motion() >> 16));
        reconnect(8);
        sample(0, 0);
        assertEquals(slow, in.motion());
        open();
        tap(1, KEYCODE_BUTTON_B);
        analog(event(7, source, MotionEvent.ACTION_MOVE, .46f, -.22f, 0, 0));
        sample(0, 0);
        assertEquals(0, in.motion());
        move(7, 0);
        move(7, -1);
        sample(64, 0);
        assertEquals(-127, (byte) (in.motion() >> 16));
        reconnect(7);
        sample(0, 0);
        assertEquals(0, in.motion());
    }

    @Test public void dashCoalescesL2AndBrakeWithoutChangingR2OrSurvivingPause() {
        PlayerInput in = activity.input();
        int dash = 1 << 24;
        long start = SystemClock.uptimeMillis();
        MotionEvent pulse = triggers(7, 0, 0, 1, 0, start);
        pulse.addBatch(start + 1, new MotionEvent.PointerCoords[]{new MotionEvent.PointerCoords()}, 0);
        analog(pulse);
        sample(0, 0);
        assertEquals(dash, in.motion());
        sample(0, 0);
        assertEquals(0, in.motion());
        tap(7, KEYCODE_BUTTON_L2);
        sample(0, 0);
        assertEquals(dash, in.motion());
        analog(triggers(7, .8f, 0, .65f, 0, start));
        send(7, KEYCODE_BUTTON_L2, true);
        sample(0, HELD | EDGE);
        assertEquals(dash, in.motion());
        send(7, KEYCODE_BUTTON_L2, false);
        analog(triggers(7, 0, 0, 0, .45f, start));
        sample(0, 0);
        assertEquals(dash, in.motion());
        open();
        tap(1, KEYCODE_BUTTON_B);
        analog(triggers(7, 0, 0, 0, 1, SystemClock.uptimeMillis()));
        sample(0, 0);
        assertEquals(0, in.motion());
        move(7, 0);
        analog(triggers(7, 0, 0, 0, 1, SystemClock.uptimeMillis()));
        sample(0, 0);
        assertEquals(dash, in.motion());
        reconnect(7);
        sample(0, 0);
        assertEquals(0, in.motion());
    }

    @Test public void shortDigitalCombinationsKeepOneSlotAndTheOriginalDsSample() {
        int[] keys = {KEYCODE_BUTTON_A, KEYCODE_BUTTON_B, KEYCODE_BUTTON_X, KEYCODE_BUTTON_Y};
        int[] bits = {1, 2, 1024, 2048};
        for (int i = 0; i < keys.length; ++i) {
            send(7, R2, true);
            send(7, keys[i], true);
            send(7, keys[i], false);
            send(7, R2, false);
            sample(bits[i], EDGE | ((i + 1) << 14));
            sample(0, 0);
        }
        send(7, R2, true);
        send(7, R2, false);
        sample(0, EDGE);
        sample(0, 0);
    }

    @Test public void onlyFreshSamePadPressesCountAndSimultaneousKeysAreOrderIndependent() {
        long start = SystemClock.uptimeMillis();
        sendAt(7, KEYCODE_BUTTON_A, true, start, 0, 0);
        sendAt(7, R2, true, start + 1, 0, 0);
        sample(1, HELD | EDGE);
        sendAt(7, KEYCODE_BUTTON_A, true, start + 2, 1, 0);
        sendAt(7, KEYCODE_BUTTON_A, true, start + 3, 0, 0);
        sendAt(8, KEYCODE_BUTTON_X, true, start + 4, 0, 0);
        sample(1 | 1024, HELD);
        reconnect(8);
        sendAt(7, KEYCODE_BUTTON_A, false, start + 5, 0, 0);
        sendAt(7, KEYCODE_BUTTON_A, true, start + 6, 0, 0);
        sendAt(7, KEYCODE_BUTTON_B, true, start + 6, 0, 0);
        sample(3, HELD | (1 << 14));
        sample(3, HELD);
        sendAt(7, R2, false, start + 7, 0, 0);
        sendAt(7, KEYCODE_BUTTON_B, false, start + 8, 0, 0);
        sendAt(7, KEYCODE_BUTTON_A, false, start + 8, 0, 0);
        sample(0, 0);
        sendAt(7, KEYCODE_BUTTON_Y, true, start + 9, 0, 0);
        sendAt(7, R2, true, start + 9, 0, 0);
        sample(2048, HELD | EDGE | (4 << 14));
        sendAt(7, R2, false, start + 9, 0, 0);
        sample(2048, 0);
        sendAt(7, R2, true, start + 9, 0, 0);
        sample(2048, HELD | EDGE);
    }

    @Test public void mixedAxisAndKeyProfilesGenerateOnlyOneEdge() {
        pressure(7, .64f, .64f, null);
        sample(0, 0);
        pressure(7, .65f, .65f, null);
        sample(0, HELD | EDGE);
        send(7, R2, true);
        send(7, KEYCODE_BUTTON_X, true);
        sample(1024, HELD | (3 << 14));
        pressure(7, 1, 1, null);
        send(7, R2, false);
        sample(1024, HELD);
        pressure(7, .50f, 0, null);
        sample(1024, HELD);
        pressure(7, .4f, .4f, null);
        sample(1024, 0);
        pressure(7, 0, .8f, null);
        sample(1024, HELD | EDGE);
        send(7, R2, true);
        pressure(7, 0, 0, null);
        sample(1024, HELD);
        send(7, R2, false);
        sample(1024, 0);
    }

    @Test public void analogCalibrationPreservesRightStickAndIndependentTouch() {
        int source = InputDevice.SOURCE_JOYSTICK;
        InputDevice device = InputDeviceBuilder.newBuilder().setId(28).setName("External pad")
                .setSources(source)
                .addMotionRange(MotionEvent.AXIS_RTRIGGER, source, 10, 110, 0, 0, 0).build();
        pressure(28, 73, 0, device);
        sample(0, 0);
        pressure(28, 78, 0, device);
        look(7, 1, -.6f, .8f);
        assertTrue(activity.input().look() != 0);
        PlayerInput.Contact c = new PlayerInput.Contact(true);
        activity.input().point(c, 9, 23, 40, true);
        sample(16 | (24 << 12) | (41 << 21), HELD | EDGE);
        activity.input().release(c, true);
        pressure(28, 10, 0, device);
        sample(16, 0);
    }

    @Test public void cancelledButtonsAndReusedOwnerDoNotLeakMoves() {
        send(7, R2, true);
        send(7, KEYCODE_BUTTON_A, true);
        sendAt(7, KEYCODE_BUTTON_A, false, SystemClock.uptimeMillis(), 0, FLAG_CANCELED);
        sample(0, HELD | EDGE);
        send(7, KEYCODE_BUTTON_B, true);
        send(8, R2, true);
        reconnect(7);
        sample(0, CANCEL);
        send(8, KEYCODE_BUTTON_X, true);
        send(7, KEYCODE_BUTTON_Y, true);
        sample(1024 | 2048, 0);
        send(8, R2, false);
        send(7, R2, true);
        sample(1024 | 2048, HELD | EDGE);
        sendAt(7, R2, false, SystemClock.uptimeMillis(), 0, FLAG_CANCELED);
        sample(1024 | 2048, CANCEL);
        sample(1024 | 2048, 0);
    }

    @Test public void focusLossOrMotionCancellationRequiresFreshTrigger() {
        pressure(7, .9f, 0, null);
        sample(0, HELD | EDGE);
        send(7, KEYCODE_BUTTON_A, true);
        OptionsActivityCheck.Focus.granted = false;
        activity.onWindowFocusChanged(false);
        OptionsActivityCheck.Focus.granted = true;
        activity.onWindowFocusChanged(true);
        pressure(7, .9f, 0, null);
        sample(0, CANCEL);
        sample(0, 0);
        pressure(7, 0, 0, null);
        pressure(7, 1, 0, null);
        sample(0, HELD | EDGE);
        MotionEvent cancel = event(7, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_CANCEL,
                0, 0, 0, 0);
        try { assertTrue(activity.dispatchGenericMotionEvent(cancel)); } finally { cancel.recycle(); }
        sample(0, CANCEL);
        pressure(7, 1, 0, null);
        sample(0, 0);
        pressure(7, 0, 0, null);
        pressure(7, 1, 0, null);
        sample(0, HELD | EDGE);
    }

    @Test public void coalescedTriggerTapCannotStealAFacePressAfterItEnded() {
        long start = SystemClock.uptimeMillis();
        sendAt(7, KEYCODE_BUTTON_B, true, start + 5, 0, 0);
        MotionEvent e = pressureEvent(7, 1, 0, start);
        try {
            e.addBatch(start + 2, new MotionEvent.PointerCoords[]{new MotionEvent.PointerCoords()}, 0);
            assertEquals(1, e.getHistorySize());
            assertTrue(activity.dispatchGenericMotionEvent(e));
        } finally { e.recycle(); }
        sample(2, EDGE);
        sample(2, 0);
    }

    @Test public void buttonDeliveredAfterATriggerBatchCanStillShareItsStartTime() {
        long start = SystemClock.uptimeMillis();
        MotionEvent e = pressureEvent(7, 1, 0, start);
        try {
            e.addBatch(start + 2, new MotionEvent.PointerCoords[]{new MotionEvent.PointerCoords()}, 0);
            assertTrue(activity.dispatchGenericMotionEvent(e));
        } finally { e.recycle(); }
        sendAt(7, KEYCODE_BUTTON_Y, true, start, 0, 0);
        sample(2048, EDGE | (4 << 14));
        sample(2048, 0);
    }

    @Test public void reconnectDiscardsLateKeysAndAxesOnlyFromThePreviousConnection() {
        long start = SystemClock.uptimeMillis();
        ShadowSystemClock.advanceBy(Duration.ofMillis(5));
        reconnect(7);
        sendAt(7, R2, true, start, 0, 0);
        sendAt(7, KEYCODE_BUTTON_B, true, start, 0, 0);
        MotionEvent old = pressureEvent(7, 1, 0, start);
        try { assertTrue(activity.dispatchGenericMotionEvent(old)); } finally { old.recycle(); }
        sendAt(8, KEYCODE_DPAD_UP, true, start, 0, 0);
        send(7, KEYCODE_BUTTON_X, true);
        sample(64 | 1024, 0);
    }

    @Test public void rightStickIsAnalogAndIndependentOfMovementAndClickChords() {
        PlayerInput in = activity.input();
        look(7, 0, .08f, -.06f);
        assertEquals(0, in.look());
        look(7, 0, .47f, -.65f);
        int right = in.look();
        assertTrue((short) right > 0 && (right >> 16) < 0);
        assertEquals(0, in.sample());
        assertEquals(right, in.look());
        look(7, -1, .47f, -.65f);
        assertEquals(32, in.sample());
        assertEquals(right, in.look());
        look(7, 0, .47f, -.65f);
        assertEquals(0, in.sample());
        open();
        assertEquals(0, in.look());
        look(7, 0, 1, 1);
        assertEquals(0, draft().row);
        assertEquals(0, in.look());
    }

    @Test public void lookCannotStickAfterCancellationReuseOrFocusLoss() {
        PlayerInput in = activity.input();
        look(7, 0, -.54f, 0);
        int first = in.look();
        assertTrue((short) first < 0);
        look(8, 0, 0, 1);
        assertTrue(in.look() >> 16 > 0);
        look(7, 0, -.54f, 0);
        assertTrue(in.look() >> 16 > 0);
        reconnect(8);
        assertEquals(first, in.look());
        MotionEvent cancel = event(7, InputDevice.SOURCE_JOYSTICK, MotionEvent.ACTION_CANCEL, 0, 0, 0, 0);
        try { assertTrue(activity.dispatchGenericMotionEvent(cancel)); } finally { cancel.recycle(); }
        assertEquals(0, in.look());
        look(7, 0, 1, 0);
        OptionsActivityCheck.Focus.granted = false;
        activity.onWindowFocusChanged(false);
        assertEquals(0, in.look());
        OptionsActivityCheck.Focus.granted = true;
        activity.onWindowFocusChanged(true);
        assertEquals(0, in.look());
    }

    @Test public void alternateCenteredAxesRespectTheReportedDeadZoneAndIgnoreTriggers() {
        int source = InputDevice.SOURCE_JOYSTICK;
        InputDevice device = InputDeviceBuilder.newBuilder().setId(28).setName("External pad")
                .setSources(source)
                .addMotionRange(MotionEvent.AXIS_Z, source, 0, 1, 0, 0, 0)
                .addMotionRange(MotionEvent.AXIS_RZ, source, 0, 1, 0, 0, 0)
                .addMotionRange(MotionEvent.AXIS_RX, source, -1, 1, .25f, 0, 0)
                .addMotionRange(MotionEvent.AXIS_RY, source, -1, 1, .25f, 0, 0).build();
        for (float x : new float[]{.2f, .6f, 0}) {
            MotionEvent e = event(28, source, MotionEvent.ACTION_MOVE, 0, 0, 0, 0, 1, 1, x, 0);
            Shadow.<ShadowInputEvent>extract(e).setDevice(device);
            try { assertTrue(activity.dispatchGenericMotionEvent(e)); } finally { e.recycle(); }
            assertEquals(PlayerCamera.stick(x, 0, .25f), activity.input().look());
            assertEquals(0, activity.input().sample());
        }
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
