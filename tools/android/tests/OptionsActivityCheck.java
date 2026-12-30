package org.skyfoundation.player;

import static android.view.KeyEvent.*;
import static org.junit.Assert.*;
import static org.robolectric.util.ReflectionHelpers.*;

import android.app.Activity;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.animation.Animation;
import android.view.animation.Transformation;
import android.widget.FrameLayout;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.Robolectric;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.Implementation;
import org.robolectric.annotation.Implements;
import org.robolectric.annotation.LooperMode;
import org.robolectric.shadows.ShadowActivity;

/** Exercise the real Java event routing. No visible window, native session or audio track. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35, shadows = OptionsActivityCheck.Focus.class)
@LooperMode(LooperMode.Mode.PAUSED)
public final class OptionsActivityCheck {
    @Implements(Activity.class)
    public static final class Focus extends ShadowActivity {
        static boolean granted;
        @Implementation protected boolean hasWindowFocus() { return granted; }
    }

    private ActivityController<PlayerActivity> controller;
    private PlayerActivity activity;
    private PlayerSurface primary;
    private Thread engine;
    private long time;

    private void focus(boolean value) {
        Focus.granted = value;
        activity.onWindowFocusChanged(value);
    }

    private long epoch() { return getField(engine, "generation"); }
    PlayerOptionsView menu() { return getField(activity, "menu"); }
    PlayerOptions draft() { return getField(activity, "options"); }

    @Before public void create() throws Exception {
        Focus.granted = false;
        controller = Robolectric.buildActivity(PlayerActivity.class);
        activity = controller.get();
        engine = getField(activity, "engine");
        // Stop the worker before onCreate starts it. No JNI call is possible
        // and no player session can open even after the fake surface is ready.
        callInstanceMethod(engine, "shutdown");
        controller.create();
        engine.join(2000);
        assertFalse(engine.isAlive());
        // These tests start in the guest, after interactive slot selection.
        activity.finishSaves(getField(activity, "saves"), true);
        assertEquals(0, epoch());
        controller.start().resume();
        primary = getField(activity, "primary");
        primary.surfaceChanged(primary.getHolder(), 0, 1920, 1080);
        assertFalse(activity.acceptsTouch(primary));
        focus(true);
        assertTrue(activity.acceptsTouch(primary));
        assertEquals(1, epoch());
        time = SystemClock.uptimeMillis() + 100;
    }

    @After public void teardown() {
        assertSame(engine, getField(activity, "engine"));
        assertFalse(engine.isAlive());
        assertNull(getField(engine, "output"));
        controller.pause().stop().destroy();
        Focus.granted = false;
    }

    private void key(int pad, int code, boolean down) {
        time = Math.max(time + 1, SystemClock.uptimeMillis());
        assertTrue(activity.dispatchKeyEvent(new KeyEvent(time, time,
                down ? ACTION_DOWN : ACTION_UP, code, 0, 0, pad, 0, 0,
                InputDevice.SOURCE_GAMEPAD)));
    }
    void tap(int code) {
        key(1, code, true);
        key(1, code, false);
    }
    private void rhythm() {
        tap(KEYCODE_DPAD_UP);
        assertEquals(PlayerOptions.VISUALS, draft().row);
        tap(KEYCODE_DPAD_UP);
        assertEquals(PlayerOptions.RHYTHM, draft().row);
    }
    void open(boolean leftFirst) {
        int first = leftFirst ? KEYCODE_BUTTON_THUMBL : KEYCODE_BUTTON_THUMBR;
        int second = leftFirst ? KEYCODE_BUTTON_THUMBR : KEYCODE_BUTTON_THUMBL;
        long before = epoch();
        key(1, first, true);
        assertNull(draft());
        key(1, second, true);
        key(1, first, false);
        key(1, second, false);
        assertNotNull(menu());
        assertNotNull(draft());
        assertFalse(activity.acceptsTouch(primary));
        assertEquals(before + 1, epoch());
        assertEquals(0, activity.input().sample());
    }

    void touch(PlayerOptionsView view, int action, float x, float y) {
        MotionEvent event = MotionEvent.obtain(time, ++time, action, x, y, 0);
        boolean current = view == menu();
        try {
            boolean consumed = view.dispatchTouchEvent(event);
            if (current) assertTrue(consumed);
        } finally { event.recycle(); }
    }

    void click(PlayerOptionsView view, float x, float y) {
        touch(view, MotionEvent.ACTION_DOWN, x, y);
        touch(view, MotionEvent.ACTION_UP, x, y);
    }

    private void stick(float x, float y) {
        MotionEvent e = MotionEvent.obtain(time, ++time, MotionEvent.ACTION_MOVE, x, y, 0);
        e.setSource(InputDevice.SOURCE_JOYSTICK);
        try { activity.dispatchGenericMotionEvent(e); } finally { e.recycle(); }
    }

    private void assertProfile(int id) {
        assertEquals(id, (int) getField(activity, "audioProfile"));
        String preference = activity.getSharedPreferences("audio", 0).getString("profile", "enhanced");
        assertEquals(PlayerOptions.PROFILES[id], preference);
        assertEquals(id == 0 ? 32768 : 48000, PlayerAudio.Profile.rate(PlayerAudio.Profile.id(preference)));
        assertSame(engine, getField(activity, "engine"));
    }

    private void assertRealtime(boolean enabled) {
        assertEquals(enabled, (boolean) getField(activity, "realtime"));
        assertEquals(enabled, activity.getSharedPreferences("gameplay", 0)
                .getBoolean("dungeon.realtime", false));
    }

    private static void verifyFade(Animation fade, boolean opening) {
        assertNotNull(fade);
        assertEquals(opening ? 95 : 85, fade.getDuration());
        fade.initialize(1240, 1080, 1240, 1080);
        fade.setStartTime(10);
        Transformation frame = new Transformation();
        fade.getTransformation(10, frame);
        assertEquals(opening ? 0f : 1f, frame.getAlpha(), .001f);
        fade.getTransformation(10 + fade.getDuration()/2, frame);
        assertTrue(frame.getAlpha() > 0 && frame.getAlpha() < 1);
        fade.getTransformation(10 + fade.getDuration(), frame);
        assertEquals(opening ? 1f : 0f, frame.getAlpha(), .001f);
    }

    @Test public void rhythmPersistsOnlyOnApplyAndSupportsBothDisplayModes() {
        assertRealtime(false);
        open(true);
        PlayerOptionsView first = menu();
        Animation opening = first.getAnimation();
        rhythm();
        tap(KEYCODE_DPAD_RIGHT);
        assertEquals(4, draft().row);
        assertTrue(draft().realtime);
        assertRealtime(false);
        verifyFade(opening, true);
        tap(KEYCODE_BUTTON_A);
        assertNull(menu());
        verifyFade(first.getAnimation(), false);
        assertTrue(activity.acceptsTouch(primary));
        assertRealtime(true);
        assertEquals(0, activity.input().sample());
        for (boolean apply : new boolean[]{false, true}) {
            open(false);
            assertTrue(draft().realtime);
            PlayerOptionsView view = menu();
            view.layout(0, 0, 1240, 1080);
            click(view, 1125, 298);
            assertFalse(draft().adaptive);
            click(view, 699, 526);
            assertEquals(4, draft().row);
            assertFalse(draft().realtime);
            click(view, apply ? 350 : 870, 985);
            assertEquals(!apply, activity.adaptive());
            assertRealtime(!apply);
            assertEquals(0, activity.input().sample());
        }
        open(false);
        assertFalse(draft().realtime);
        rhythm();
        tap(KEYCODE_DPAD_LEFT);
        tap(KEYCODE_BUTTON_A);
        assertFalse(activity.adaptive());
        assertRealtime(true);
        assertFalse(activity.getSharedPreferences("display", 0).getBoolean("adaptive", true));
    }

    @Test public void sameDeviceOnlyAndIndependentShortcuts() {
        key(1, KEYCODE_BUTTON_THUMBL, true);
        key(2, KEYCODE_BUTTON_THUMBR, true);
        assertNull(menu());
        key(1, KEYCODE_BUTTON_THUMBL, false);
        assertTrue((boolean) getField(activity, "smooth"));
        key(2, KEYCODE_BUTTON_THUMBR, false);
        assertNull(menu());
        assertFalse(activity.adaptive());
        tap(KEYCODE_BUTTON_THUMBL);
        assertFalse((boolean) getField(activity, "smooth"));
        key(1, KEYCODE_BUTTON_THUMBR, true);
        time += 599;
        key(1, KEYCODE_BUTTON_THUMBR, false);
        assertTrue(activity.adaptive());
        assertTrue((boolean) getField(activity, "depth"));
        assertEquals(1, epoch());
        // A missing release on one side of focus loss cannot form a chord.
        key(1, KEYCODE_BUTTON_THUMBL, true);
        focus(false);
        focus(true);
        tap(KEYCODE_BUTTON_THUMBR);
        assertNull(menu());
        assertFalse(activity.adaptive());
    }

    @Test public void applyAllProfilesWithoutReplacingEngineAndDropOldFrames() {
        for (int id : new int[]{0, 1, 2, 0}) {
            long before = epoch();
            PlayerFrame old = activity.feed.writer();
            old.epoch = before;
            key(2, KEYCODE_DPAD_DOWN, true);
            open(id % 2 == 0);
            assertFalse(activity.feed.publish(old));
            int current = draft().audio;
            tap((current + 1) % 3 == id ? KEYCODE_DPAD_RIGHT : KEYCODE_DPAD_LEFT);
            assertEquals(id, draft().audio);
            assertProfile(current);
            tap(KEYCODE_BUTTON_A);
            assertNull(menu());
            assertTrue(activity.acceptsTouch(primary));
            assertEquals(before + 2, epoch());
            assertFalse(activity.feed.publish(old));
            assertProfile(id);
            assertEquals(0, activity.input().sample());
        }
    }

    @Test public void touchDraftInLetterboxAndApplyAfterInterruptedContacts() {
        open(false);
        PlayerOptionsView view = menu();
        view.layout(0, 0, 960, 540);
        // Half scale centered at x=480. The first arrow starts at x=495.
        click(view, 494, 95);
        assertEquals(1, draft().audio);
        click(view, 495, 95);
        assertEquals(0, draft().audio);
        click(view, 590, 151);
        click(view, 590, 187);
        assertFalse(draft().adaptive || draft().smooth);
        assertTrue(activity.adaptive() && (boolean) getField(activity, "smooth"));
        for (float[] outside : new float[][]{{199, 464}, {760, 464}, {300, 526}, {300, 463}}) {
            click(view, outside[0], outside[1]);
            assertSame(view, menu());
        }
        touch(view, MotionEvent.ACTION_DOWN, 300, 470);
        touch(view, MotionEvent.ACTION_MOVE, 480, 470);
        touch(view, MotionEvent.ACTION_UP, 300, 470);
        assertSame(view, menu());
        touch(view, MotionEvent.ACTION_DOWN, 300, 470);
        touch(view, MotionEvent.ACTION_CANCEL, 300, 470);
        touch(view, MotionEvent.ACTION_UP, 300, 470);
        assertSame(view, menu());
        click(view, 200, 464);
        assertNull(menu());
        assertProfile(0);
        assertFalse(activity.adaptive());
        assertFalse((boolean) getField(activity, "smooth"));
        assertEquals(60f, activity.getWindow().getAttributes().preferredRefreshRate, 0f);
        assertFalse(activity.getSharedPreferences("display", 0).getBoolean("adaptive", true));
        assertFalse(activity.getSharedPreferences("display", 0).getBoolean("smooth", true));
        assertEquals(0, activity.input().sample());
    }

    @Test public void batchedTouchCannotLeaveAndReenterApplyBetweenFrames() {
        open(true);
        PlayerOptionsView view = menu();
        view.layout(0, 0, 1280, 540);
        click(view, 860, 225); // Enable relief on a letterboxed menu.
        assertTrue(draft().depth);
        for (boolean cross : new boolean[]{true, false}) {
            touch(view, MotionEvent.ACTION_DOWN, 480, 480);
            MotionEvent move = MotionEvent.obtain(time, ++time, MotionEvent.ACTION_MOVE,
                    cross ? 740 : 478, 480, 0);
            try {
                move.addBatch(++time, 480, 480, 1, 1, 0);
                assertEquals(1, move.getHistorySize());
                assertTrue(view.dispatchTouchEvent(move));
            } finally { move.recycle(); }
            touch(view, MotionEvent.ACTION_UP, 480, 480);
            if (cross) {
                assertSame(view, menu());
                assertFalse((boolean) getField(activity, "depth"));
                assertTrue(draft().depth);
            }
        }
        assertNull(menu());
        assertTrue((boolean) getField(activity, "depth"));
        assertTrue(activity.adaptive());
        assertEquals(0, activity.input().sample());
    }

    @Test public void retainedDraftAfterPauseRejectsPreviousDown() {
        open(false);
        PlayerOptionsView view = menu();
        view.layout(0, 0, 1240, 1080);
        tap(KEYCODE_DPAD_LEFT);
        touch(view, MotionEvent.ACTION_DOWN, 300, 960);
        controller.pause().resume();
        assertNotNull(menu());
        assertEquals(0, draft().audio);
        touch(view, MotionEvent.ACTION_UP, 300, 960);
        assertNotNull(menu());
        assertProfile(1);
        tap(KEYCODE_BUTTON_B);
        assertTrue(activity.acceptsTouch(primary));
    }

    @Test public void joystickNeedsNeutralAndCannotEditWithoutFocus() {
        open(true);
        stick(0.7f, 0);
        stick(0.8f, 0);
        assertEquals(2, draft().audio);
        stick(0, 0);
        focus(false);
        stick(0, 0.8f);
        assertEquals(0, draft().row);
        focus(true);
        stick(0, 0);
        stick(0, 0.8f);
        assertEquals(1, draft().row);
        tap(KEYCODE_BUTTON_B);
        stick(0, 0.8f);
        assertEquals(0, activity.input().sample());
        stick(0, 0);
        assertProfile(1);
    }

    @Test public void touchCannotSpanFocusLoss() {
        open(true);
        tap(KEYCODE_DPAD_RIGHT);
        PlayerOptionsView view = menu();
        view.layout(0, 0, 1240, 1080);
        touch(view, MotionEvent.ACTION_DOWN, 300, 960);
        focus(false);
        focus(true);
        touch(view, MotionEvent.ACTION_UP, 300, 960);
        assertSame("stale touch applied after focus loss", view, menu());
        assertProfile(1);
        click(view, 300, 960);
        assertProfile(2);
    }

    @Test public void touchCannotSpanLogicalResize() {
        open(true);
        tap(KEYCODE_DPAD_RIGHT);
        PlayerOptionsView view = menu();
        view.layout(0, 0, 1240, 1080);
        touch(view, MotionEvent.ACTION_DOWN, 300, 960);
        view.layout(0, 0, 960, 540);
        // Same logical Apply point, new surface dimensions.
        touch(view, MotionEvent.ACTION_UP, 320, 480);
        assertSame(view, menu());
        assertProfile(1);
        click(view, 320, 480);
        assertProfile(2);
    }

    private void point(PlayerOptionsView view, int action, int device, int id) {
        point(view, action, device, id, 300, 960);
    }

    private void point(PlayerOptionsView view, int action, int device, int id, int x, int y) {
        MotionEvent.PointerProperties pointer = new MotionEvent.PointerProperties();
        pointer.id = id;
        pointer.toolType = MotionEvent.TOOL_TYPE_FINGER;
        MotionEvent.PointerCoords contact = new MotionEvent.PointerCoords();
        contact.x = x;
        contact.y = y;
        MotionEvent e = MotionEvent.obtain(time, ++time, action, 1,
                new MotionEvent.PointerProperties[]{pointer}, new MotionEvent.PointerCoords[]{contact},
                0, 0, 1, 1, device, 0, InputDevice.SOURCE_TOUCHSCREEN, 0);
        try {
            assertEquals(device, e.getDeviceId());
            assertEquals(id, e.getPointerId(0));
            assertTrue(view.dispatchTouchEvent(e));
        } finally { e.recycle(); }
    }

    @Test public void twoFingersOrCompetingTouchDevicesCannotChangeTheRhythm() {
        open(true);
        PlayerOptionsView view = menu();
        view.layout(0,0,1240,1080);
        point(view,MotionEvent.ACTION_DOWN,7,0,1125,526);
        MotionEvent.PointerProperties[] ids = new MotionEvent.PointerProperties[2];
        MotionEvent.PointerCoords[] positions = new MotionEvent.PointerCoords[2];
        for (int i=0;i<2;++i) {
            ids[i] = new MotionEvent.PointerProperties();
            ids[i].id = i;
            ids[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
            positions[i] = new MotionEvent.PointerCoords();
            positions[i].x = i == 0 ? 1125 : 300;
            positions[i].y = i == 0 ? 526 : 960;
        }
        for (int action : new int[]{MotionEvent.ACTION_POINTER_DOWN, MotionEvent.ACTION_POINTER_UP}) {
            MotionEvent event = MotionEvent.obtain(time,++time,
                    action | (1 << MotionEvent.ACTION_POINTER_INDEX_SHIFT),2,ids,positions,
                    0,0,1,1,7,0,InputDevice.SOURCE_TOUCHSCREEN,0);
            try { assertTrue(view.dispatchTouchEvent(event)); } finally { event.recycle(); }
        }
        point(view,MotionEvent.ACTION_UP,7,0,1125,526);
        assertSame(view,menu());
        assertFalse(draft().realtime);
        point(view,MotionEvent.ACTION_DOWN,7,0,1125,526);
        point(view,MotionEvent.ACTION_DOWN,8,2,1125,526);
        point(view,MotionEvent.ACTION_UP,8,2,1125,526);
        point(view,MotionEvent.ACTION_UP,7,0,1125,526);
        assertFalse(draft().realtime);
        point(view,MotionEvent.ACTION_DOWN,7,0,1125,526);
        point(view,MotionEvent.ACTION_UP,7,0,1125,526);
        assertTrue(draft().realtime);
    }

    @Test public void rapidSwitchesNeverCommitThePreviousTouchOrLeakAKey() {
        boolean enabled = false;
        PlayerOptionsView retired = null;
        for (int i=0;i<12;++i) {
            open(i % 2 == 0);
            PlayerOptionsView view = menu();
            view.layout(0,0,1240,1080);
            assertEquals(enabled,draft().realtime);
            if (retired != null) {
                touch(retired,MotionEvent.ACTION_UP,300,960);
                assertSame(view,menu());
            }
            click(view,1125,526);
            assertEquals(!enabled,draft().realtime);
            touch(view,MotionEvent.ACTION_DOWN,300,960);
            boolean apply = i % 3 != 0;
            tap(apply ? KEYCODE_BUTTON_A : KEYCODE_BUTTON_B);
            if (apply) enabled = !enabled;
            assertNull(menu());
            assertRealtime(enabled);
            assertTrue(activity.acceptsTouch(primary));
            assertEquals(0,activity.input().sample());
            retired = view;
        }
    }

    @Test public void deviceOrPointerChangeBetweenDownAndUpCancelsApplication() {
        open(false);
        tap(KEYCODE_DPAD_LEFT);
        PlayerOptionsView view = menu();
        view.layout(0, 0, 1240, 1080);
        for (boolean changeDevice : new boolean[]{true, false}) {
            point(view, MotionEvent.ACTION_DOWN, 7, 3);
            point(view, MotionEvent.ACTION_UP, changeDevice ? 9 : 7, changeDevice ? 3 : 4);
            point(view, MotionEvent.ACTION_UP, 7, 3);
            assertSame(view, menu());
            assertProfile(1);
        }
        point(view, MotionEvent.ACTION_DOWN, 7, 3);
        point(view, MotionEvent.ACTION_UP, 7, 3);
        assertProfile(0);
    }

    @Test public void staleControllerCannotApplyInBackground() {
        open(false);
        tap(KEYCODE_DPAD_RIGHT);
        focus(false);
        activity.dispatchKeyEvent(new KeyEvent(time, ++time, ACTION_DOWN, KEYCODE_BUTTON_A,
                0, 0, 1, 0, 0, InputDevice.SOURCE_GAMEPAD));
        assertEquals(1, (int) getField(activity, "audioProfile"));
        assertNotNull("background confirm persisted a choice", menu());
    }

    @Test public void disconnectedViewCannotFinishReplacementMenu() {
        open(true);
        PlayerSurface secondary = new PlayerSurface(activity, activity, true);
        FrameLayout root = new FrameLayout(activity);
        root.addView(secondary);
        setField(activity, "secondary", secondary);
        secondary.surfaceChanged(secondary.getHolder(), 0, 1240, 1080);
        PlayerOptionsView view = menu();
        assertSame(root, view.getParent());
        view.layout(0, 0, 1240, 1080);
        tap(KEYCODE_DPAD_RIGHT);
        click(view,1125,526);
        assertTrue(draft().realtime);
        touch(view, MotionEvent.ACTION_DOWN, 300, 960);
        activity.onDisplayRemoved(3);
        assertNotSame(view, menu());
        assertSame(primary.getParent(), menu().getParent());
        assertEquals(2, draft().audio);
        assertEquals(4, draft().row);
        assertTrue(draft().realtime);
        touch(view, MotionEvent.ACTION_UP, 300, 960);
        assertNotNull("detached menu applied to the new host", menu());
        assertProfile(1);
        assertRealtime(false);
        tap(KEYCODE_BUTTON_A);
        assertProfile(2);
        assertRealtime(true);
        assertTrue(activity.acceptsTouch(primary));
    }

    @Test public void missingPrimaryKeepsResumeSuspendedUntilTheSurfaceReturns() {
        open(true);
        tap(KEYCODE_DPAD_LEFT);
        long suspended = epoch();
        primary.surfaceDestroyed(primary.getHolder());
        assertFalse(primary.ready());
        assertEquals(suspended, epoch());
        assertEquals(0, draft().audio);
        activity.onBackPressed();
        assertProfile(1);
        assertNull(menu());
        assertFalse(activity.acceptsTouch(primary));
        assertEquals(suspended, epoch());
        primary.surfaceChanged(primary.getHolder(), 0, 1920, 1080);
        assertTrue(activity.acceptsTouch(primary));
        assertEquals(suspended + 1, epoch());
        assertEquals(0, activity.input().sample());
    }

    @Test public void nonFiniteCoordinatesAreNotControlHits() {
        for (float v : new float[]{Float.NaN, Float.NEGATIVE_INFINITY, Float.POSITIVE_INFINITY}) {
            assertEquals(-1, PlayerOptions.hit(v, 960));
            assertEquals(-1, PlayerOptions.hit(60, v));
        }
    }

    @Test public void cancelWithBBackAndTouchKeepsAllOriginalSettings() {
        for (int exit = 0; exit < 3; exit++) {
            long before = epoch();
            open(exit != 1);
            tap(KEYCODE_DPAD_RIGHT);
            rhythm();
            tap(KEYCODE_DPAD_LEFT);
            tap(KEYCODE_DPAD_UP);
            tap(KEYCODE_DPAD_RIGHT);
            tap(KEYCODE_DPAD_UP);
            tap(KEYCODE_DPAD_RIGHT);
            tap(KEYCODE_DPAD_UP);
            tap(KEYCODE_DPAD_RIGHT);
            assertEquals(2, draft().audio);
            assertTrue(!draft().smooth && !draft().adaptive && draft().depth && draft().realtime);
            if (exit == 0) tap(KEYCODE_BUTTON_B);
            if (exit == 1) activity.onBackPressed();
            if (exit == 2) {
                menu().layout(0, 0, 1240, 1080);
                click(menu(), 620, 928);
            }
            assertNull(menu());
            assertFalse(activity.isFinishing());
            assertEquals(before + 2, epoch());
            assertTrue((boolean) getField(activity, "smooth"));
            assertFalse((boolean) getField(activity, "depth"));
            assertTrue(activity.adaptive());
            assertProfile(1);
            assertRealtime(false);
            assertEquals(0, activity.input().sample());
        }
    }
}
