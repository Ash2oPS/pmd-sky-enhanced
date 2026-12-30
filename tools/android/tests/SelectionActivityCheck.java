package org.skyfoundation.player;

import static android.view.KeyEvent.*;
import static org.junit.Assert.*;
import static org.robolectric.util.ReflectionHelpers.*;
import static org.skyfoundation.player.PlayerSaves.*;

import android.app.Activity;
import android.graphics.Bitmap;
import android.graphics.Insets;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import android.widget.FrameLayout;
import java.time.Duration;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.Robolectric;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.LooperMode;

/** Drive the real Activity and its two overlays with deterministic replies.
 * The worker is stopped before creation. SelectionJniCheck exercises Rust. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35, shadows = OptionsActivityCheck.Focus.class)
@LooperMode(LooperMode.Mode.PAUSED)
public final class SelectionActivityCheck {
    private ActivityController<PlayerActivity> controller;
    private PlayerActivity owner;
    private PlayerSurface main;
    private PlayerSaves saves;
    private PlayerSavePanel top;
    private AtomicReference<Request> pending;
    private long time;
    private Thread engine;
    private static final int[] PIXELS = new int[CAPACITY];

    @Before public void start() throws Exception {
        OptionsActivityCheck.Focus.granted = false;
        controller = Robolectric.buildActivity(PlayerActivity.class);
        owner = controller.get();
        engine = getField(owner, "engine");
        callInstanceMethod(engine, "shutdown");
        controller.create().start().resume();
        engine.join(2000);
        assertFalse(engine.isAlive());
        main = getField(owner, "primary");
        saves = getField(owner, "saves");
        top = getField(saves, "top");
        pending = getField(saves, "pending");
        main.surfaceChanged(main.getHolder(), 0, WIDTH, HEIGHT);
        top.layout(0, 0, WIDTH, HEIGHT);
        assertNull(pending.get());
        focus(true);
        assertFalse(owner.acceptsTouch(main));
        time = SystemClock.uptimeMillis() + 100;
        key(KEYCODE_BUTTON_Y);
        Request first = take(DRAW);
        assertTrue(first.single);
        reply(first, STAY, null);
        assertTrue(saves.ready());
    }

    @After public void close() {
        assertEquals(0, owner.input().sample());
        assertNull(getField(engine, "output"));
        controller.pause().stop().destroy();
        assertNull(top.getParent());
        OptionsActivityCheck.Focus.granted = false;
    }

    private void focus(boolean active) {
        OptionsActivityCheck.Focus.granted = active;
        owner.onWindowFocusChanged(active);
    }

    private Request take(int code) {
        Request request = pending.getAndSet(null);
        assertNotNull("missing command " + code, request);
        assertEquals(code, request.code);
        return request;
    }

    private void reply(Request request, int status, String name) {
        if (status == STAY) {
            PIXELS[0] = name == null ? -1 : name.length();
            if (name != null) for (int i = 0; i < name.length(); i++) PIXELS[i + 1] = name.charAt(i);
            request.picture.read(PIXELS, request.single, null, null);
        }
        callInstanceMethod(saves, "complete", ClassParameter.from(Request.class, request),
                ClassParameter.from(int.class, status));
    }

    private KeyEvent pressed(int key, int repeat) {
        return new KeyEvent(time, ++time, ACTION_DOWN, key, repeat, 0, 8, 0, 0, InputDevice.SOURCE_GAMEPAD);
    }

    private void key(int code) {
        time = Math.max(time, SystemClock.uptimeMillis());
        KeyEvent down = pressed(code, 0);
        assertTrue(owner.dispatchKeyEvent(down));
        assertTrue(owner.dispatchKeyEvent(KeyEvent.changeAction(down, ACTION_UP)));
    }

    private void touch(PlayerSavePanel view, int action, float x, float y) {
        MotionEvent event = MotionEvent.obtain(time, ++time, action, x, y, 0);
        try { assertTrue(view.dispatchTouchEvent(event)); } finally { event.recycle(); }
    }

    private void tap(PlayerSavePanel view, float x, float y) {
        touch(view, MotionEvent.ACTION_DOWN, x, y);
        touch(view, MotionEvent.ACTION_UP, x, y);
    }

    private void stick(float x, float y) {
        MotionEvent e = MotionEvent.obtain(time, ++time, MotionEvent.ACTION_MOVE, x, y, 0);
        e.setSource(InputDevice.SOURCE_JOYSTICK);
        try { assertTrue(owner.dispatchGenericMotionEvent(e)); } finally { e.recycle(); }
    }

    @Test public void buttonAndKeyboardRoutesAreExclusive() {
        int[][] controls = {
            {KEYCODE_BUTTON_A, CONFIRM}, {KEYCODE_BUTTON_B, BACK},
            {KEYCODE_BUTTON_X, MANAGE}, {KEYCODE_BUTTON_Y, NEW}, {KEYCODE_BUTTON_R1, DETAILS},
            {KEYCODE_DPAD_UP, UP}, {KEYCODE_DPAD_DOWN, DOWN},
            {KEYCODE_DPAD_LEFT, LEFT}, {KEYCODE_DPAD_RIGHT, RIGHT},
            {KEYCODE_ENTER, CONFIRM}, {KEYCODE_ESCAPE, BACK}, {KEYCODE_X, MANAGE},
            {KEYCODE_Y, NEW}, {KEYCODE_R, DETAILS}, {KEYCODE_PAGE_UP, LEFT},
            {KEYCODE_PAGE_DOWN, RIGHT}
        };
        for (int[] pair : controls) {
            key(pair[0]);
            Request request = take(pair[1]);
            key(KEYCODE_BUTTON_A);
            assertNull(pending.get());
            reply(request, MISS, null);
            assertTrue(saves.ready());
        }
        key(KEYCODE_BUTTON_THUMBL);
        key(KEYCODE_BUTTON_THUMBR);
        assertNull(getField(owner, "options"));
        assertTrue(owner.adaptive());
        assertTrue((boolean) getField(owner, "smooth"));
        assertNull(pending.get());
    }

    @Test public void pauseFocusAndHotplugRevokeQueuedActionsOnly() {
        key(KEYCODE_BUTTON_Y);
        owner.onInputDeviceRemoved(7);
        assertNotNull(pending.get());
        owner.onInputDeviceRemoved(8);
        assertNull(pending.get());
        key(KEYCODE_BUTTON_A);
        focus(false);
        assertNull(pending.get());
        key(KEYCODE_BUTTON_A);
        focus(true);
        assertNull(pending.get());
        key(KEYCODE_BUTTON_B);
        controller.pause().resume();
        assertNull(pending.get());
        key(KEYCODE_BUTTON_X);
        Request accepted = take(MANAGE);
        focus(false);
        focus(true);
        assertFalse(saves.ready());
        reply(accepted, STAY, null);
        assertTrue(saves.ready());
        assertTrue(owner.dispatchKeyEvent(pressed(KEYCODE_BUTTON_A, 2)));
        assertNull(pending.get());
        owner.onBackPressed();
        reply(take(BACK), QUIT, null);
        assertTrue(owner.isFinishing());
    }

    @Test public void joystickNeedsNeutralEvenAfterPlayAndWake() {
        stick(0, -.8f);
        reply(take(UP), STAY, null);
        stick(0, -.9f);
        assertNull(pending.get());
        stick(0, 0);
        stick(1, .2f);
        reply(take(RIGHT), STAY, null);
        key(KEYCODE_BUTTON_A);
        Request launch = take(CONFIRM);
        focus(false);
        reply(launch, PLAY, null);
        assertNull(getField(owner, "saves"));
        assertFalse(owner.acceptsTouch(main));
        focus(true);
        assertTrue(owner.acceptsTouch(main));
        stick(1, .2f);
        assertEquals(0, owner.input().sample());
        stick(0, 0);
        controller.pause().resume();
        assertNull(getField(owner, "saves"));
        assertTrue(owner.acceptsTouch(main));
    }

    @Test public void launchButtonMustReturnUpBeforeItCanActInTheGame() {
        KeyEvent held = pressed(KEYCODE_BUTTON_A, 0);
        assertTrue(owner.dispatchKeyEvent(held));
        reply(take(CONFIRM), PLAY, null);
        waitForFrames(180);
        time = Math.max(time, SystemClock.uptimeMillis());
        assertNull(getField(owner, "saves"));
        assertTrue(owner.acceptsTouch(main));
        assertTrue(owner.dispatchKeyEvent(pressed(KEYCODE_BUTTON_A, 0)));
        assertEquals(0, owner.input().sample());
        assertTrue(owner.dispatchKeyEvent(KeyEvent.changeAction(pressed(KEYCODE_BUTTON_A, 0), ACTION_UP)));
        key(KEYCODE_BUTTON_A);
        assertEquals(1, owner.input().sample());
    }

    @Test public void touchBoundsSwipeCancelAndHalfScaleLetterbox() {
        top.layout(0, 0, 1600, 540);
        for (float x : new float[]{0,319,1280,Float.NaN,Float.POSITIVE_INFINITY}) tap(top, x, 197);
        assertNull(pending.get());
        tap(top, 320, 0);
        Request start = take(TAP);
        assertEquals(0, start.first);
        assertEquals(0, start.last);
        reply(start, MISS, null);
        tap(top, 1279.9f, 539.9f);
        Request last = take(TAP);
        assertEquals(WIDTH * HEIGHT - 1, last.last);
        reply(last, MISS, null);
        touch(top, MotionEvent.ACTION_DOWN, 518, 398);
        touch(top, MotionEvent.ACTION_UP, 518, 147);
        Request scroll = take(SCROLL);
        assertEquals(3, scroll.first);
        reply(scroll, STAY, null);
        touch(top, MotionEvent.ACTION_DOWN, 500, 480);
        touch(top, MotionEvent.ACTION_UP, 500, 240);
        assertNull("an action bar cannot start a swipe", pending.get());
        touch(top, MotionEvent.ACTION_DOWN, 580, 280);
        MotionEvent move = MotionEvent.obtain(time, ++time, MotionEvent.ACTION_MOVE, 1320, 280, 0);
        try {
            move.addBatch(++time, 580, 280, 1, 1, 0);
            assertTrue(top.dispatchTouchEvent(move));
        } finally { move.recycle(); }
        touch(top, MotionEvent.ACTION_UP, 580, 280);
        assertNull(pending.get());
    }

    @Test public void noContactSurvivesItsViewRevision() {
        for (int cause = 0; cause < 6; cause++) {
            top.layout(0, 0, WIDTH, HEIGHT);
            touch(top, MotionEvent.ACTION_DOWN, 370, 948);
            switch (cause) {
                case 0: focus(false); focus(true); break;
                case 1: controller.pause().resume(); break;
                case 2: top.layout(0, 0, WIDTH - 2, HEIGHT); break;
                case 3: main.surfaceChanged(main.getHolder(), 0, WIDTH, HEIGHT); break;
                case 4: owner.onInputDeviceChanged(0); break;
                case 5: touch(top, MotionEvent.ACTION_CANCEL, 370, 948); break;
            }
            touch(top, MotionEvent.ACTION_UP, 370, 948);
            assertNull("stale gesture " + cause, pending.get());
        }
        touch(top, MotionEvent.ACTION_DOWN, 370, 948);
        key(KEYCODE_BUTTON_X);
        reply(take(MANAGE), STAY, null);
        touch(top, MotionEvent.ACTION_UP, 370, 948);
        assertNull(pending.get());
    }

    @Test public void secondaryIsReadOnlyAndRetiredResultsRedrawOnlyOnce() {
        PlayerSurface other = new PlayerSurface(owner, owner, true);
        FrameLayout host = new FrameLayout(owner);
        host.addView(other);
        setField(owner, "secondary", other);
        other.surfaceChanged(other.getHolder(), 0, DETAIL, HEIGHT);
        Request update = take(DRAW);
        assertFalse(update.single);
        reply(update, STAY, null);
        PlayerSavePanel lower = getField(saves, "bottom");
        assertSame(host, lower.getParent());
        assertFalse(owner.acceptsTouch(other));
        lower.layout(0, 0, DETAIL, HEIGHT);
        tap(lower, 300, 950);
        assertNull(pending.get());
        key(KEYCODE_BUTTON_X);
        Request old = take(MANAGE);
        owner.onDisplayRemoved(3);
        assertNull(lower.getParent());
        assertNull(getField(saves, "bottom"));
        assertNull(pending.get());
        reply(old, STAY, null);
        Request redraw = take(DRAW);
        assertTrue(redraw.single);
        reply(redraw, STAY, null);
        assertTrue(saves.ready());
        assertNull(pending.get());
        assertSame(main.getParent(), top.getParent());
    }

    @Test public void renameDraftIsLocalSurvivesPauseAndHasOneSubmitPath() {
        key(KEYCODE_BUTTON_X);
        reply(take(MANAGE), STAY, null);
        key(KEYCODE_BUTTON_A);
        reply(take(CONFIRM), STAY, "Écume");
        EditText field = getField(top, "editor");
        assertEquals("Écume", field.getText().toString());
        assertFalse(field.isSaveEnabled());
        assertEquals(View.IMPORTANT_FOR_AUTOFILL_NO, field.getImportantForAutofill());
        FrameLayout.LayoutParams p = (FrameLayout.LayoutParams) field.getLayoutParams();
        assertEquals(288, p.leftMargin);
        assertEquals(432, p.topMargin);
        assertEquals(1344, p.width);
        assertEquals(140, p.height);
        assertFalse(saves.key(pressed(KEYCODE_A, 0)));
        field.setText("abcdefghijklmnopqrstuvwxyz");
        assertEquals(24, field.length());
        field.setText("  E\u0301quipe de test ");
        controller.pause().resume();
        assertSame(field, getField(top, "editor"));
        field.onEditorAction(EditorInfo.IME_ACTION_DONE);
        Request rename = take(RENAME);
        assertEquals("Équipe de test", rename.name);
        field.onEditorAction(EditorInfo.IME_ACTION_DONE);
        assertNull(pending.get());
        reply(rename, STAY, "Écume");
        assertSame("invalid draft should remain editable", field, getField(top, "editor"));
        tap(top, 300, 940);
        Request tap = take(TAP);
        assertEquals("Équipe de test", tap.name);
        reply(tap, MISS, null);
        key(KEYCODE_BUTTON_B);
        reply(take(BACK), STAY, null);
        assertNull(getField(top, "editor"));
        assertNull(field.getParent());
        assertNull(pending.get());
    }

    @Test public void dockedKeyboardDoesNotCoverTheDraftOrActions() {
        key(KEYCODE_BUTTON_A);
        reply(take(CONFIRM), STAY, "Écume");
        EditText field = getField(top, "editor");
        touch(top, MotionEvent.ACTION_DOWN, 300, 960);
        WindowInsets keyboard = new WindowInsets.Builder()
                .setInsets(WindowInsets.Type.ime(), Insets.of(0, 0, 0, 540))
                .setVisible(WindowInsets.Type.ime(), true).build();
        assertEquals(540, keyboard.getInsets(WindowInsets.Type.ime()).bottom);
        top.dispatchApplyWindowInsets(keyboard);
        assertEquals(540, (int) getField(top, "keyboardHeight"));
        assertEquals(1080, top.getHeight());
        FrameLayout.LayoutParams p = (FrameLayout.LayoutParams) field.getLayoutParams();
        assertEquals(624, p.leftMargin);
        assertEquals(216, p.topMargin);
        assertEquals(672, p.width);
        assertEquals(70, p.height);
        touch(top, MotionEvent.ACTION_UP, 630, 480);
        assertNull("an inset change must cancel the old touch", pending.get());
        tap(top, 630, 480);
        Request validate = take(TAP);
        assertEquals(960 * WIDTH + 300, validate.first);
        assertEquals("Écume", validate.name);
        reply(validate, STAY, null);
        assertNull(getField(top, "editor"));
        tap(top, 300, 960);
        Request restored = take(TAP);
        assertEquals(validate.first, restored.first);
    }

    @Test public void transitionsRunOnTheSimulatedDisplayWithoutBlockingTheCaller() {
        // Robolectric disables animations by default. Advance a 60 Hz
        // simulated clock instead of relying on desktop wall-clock timing.
        callStaticMethod(android.animation.ValueAnimator.class, "setDurationScale",
                ClassParameter.from(float.class, 1f));
        org.robolectric.shadows.ShadowChoreographer.setPaused(true);
        org.robolectric.shadows.ShadowChoreographer.setFrameDelay(Duration.ofMillis(16));
        try (ActivityController<Activity> shell = Robolectric.buildActivity(Activity.class).setup()) {
            FrameLayout host = new FrameLayout(shell.get());
            shell.get().setContentView(host);
            PlayerSavePanel panel = new PlayerSavePanel(host, saves, WIDTH);
            assertTrue(panel.isAttachedToWindow());
            assertEquals("no black flash during loading", 0f, panel.getAlpha(), 0f);
            assertEquals(125, panel.animate().getDuration());
            panel.present(Bitmap.createBitmap(2, 2, Bitmap.Config.ARGB_8888), null, true, null, null);
            assertEquals(0f, panel.getAlpha(), 0f);
            org.robolectric.shadows.ShadowLooper clock = org.robolectric.Shadows.shadowOf(Looper.getMainLooper());
            for (int n = 0; n < 5; n++) clock.idleFor(Duration.ofMillis(16));
            assertTrue("opening midpoint " + panel.getAlpha(), panel.getAlpha() > 0 && panel.getAlpha() < 1);
            for (int n = 0; n < 6; n++) clock.idleFor(Duration.ofMillis(16));
            assertEquals(1f, panel.getAlpha(), 0f);
            AtomicInteger count = new AtomicInteger();
            panel.fadeOut(count::incrementAndGet);
            assertEquals(0, count.get());
            for (int n = 0; n < 5; n++) clock.idleFor(Duration.ofMillis(16));
            assertTrue("closing midpoint " + panel.getAlpha(), panel.getAlpha() > 0 && panel.getAlpha() < 1);
            assertEquals(0, count.get());
            for (int n = 0; n < 6; n++) clock.idleFor(Duration.ofMillis(16));
            assertEquals(0f, panel.getAlpha(), 0f);
            assertEquals(1, count.get());
            panel.detach();
            clock.idleFor(Duration.ofMillis(500));
            assertEquals(1, count.get());
        }
    }

    private static void waitForFrames(int ms) {
        org.robolectric.Shadows.shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(ms));
    }

    private static boolean scheduled(PlayerSavePanel panel) {
        Handler clock = getField(panel, "clock");
        Runnable tick = getField(panel, "tick");
        return clock.hasCallbacks(tick);
    }

    private static boolean alternate(PlayerSavePanel panel) { return getField(panel, "alternate"); }

    private static boolean smiling(PlayerSavePanel panel) { return getField(panel, "smiling"); }

    @Test public void receiptFollowsTheLargestTranscriptWithoutOverlappingPortraits() {
        PlayerFrame f = new PlayerFrame();
        int[] data = f.data;
        data[0] = PlayerFrame.VERSION;
        data[16] = 1;
        data[19] = 20;
        for (int extra = 0; extra <= 1; ++extra) {
            int end = PlayerFrame.HEADER + 20 * PlayerFrame.WINDOW;
            for (int i = 0; i < 20; ++i) {
                int at = PlayerFrame.HEADER + i * PlayerFrame.WINDOW;
                data[at + 2] = 9;
                data[at + 10] = data[at + 11] = 40;
                data[at + 27] = end;
                data[at + 28] = i < 4 ? 512 : i == 4 ? extra : 0;
                end += data[at + 28] * PlayerFrame.GLYPH;
            }
            data[42] = end;
            end += f.font.length;
            data[53] = end;
            end += 4 * PlayerFrame.FACE;
            data[58] = end;
            data[59] = 1;
            end += PlayerFrame.DECOR;
            for (int i = 0; i < 20; ++i) {
                data[PlayerFrame.HEADER + i * PlayerFrame.WINDOW + 34] = end;
                end += PlayerFrame.FACE;
            }
            data[end] = PlayerNotice.SAVED;
            data[end + 1] = 0x76543210;
            data[end + 2] = 0xfedcba98;
            if (extra == 0) {
                assertEquals(1184, data.length - end);
                f.finish(1, 1, 0, 0, 0);
                assertEquals(0, f.noticeStatus);
                assertEquals(0L, f.noticeRevision);
                f.finish(1, 1, 0, 0, 0, true);
                assertEquals(PlayerNotice.SAVED, f.noticeStatus);
                assertEquals(0xfedcba9876543210L, f.noticeRevision);
                data[end] = 4;
                assertThrows(IllegalStateException.class, () -> f.finish(1, 1, 0, 0, 0, true));
            } else {
                assertThrows(IllegalStateException.class, () -> f.finish(1, 1, 0, 0, 0, true));
            }
        }
        f.recycle();
        assertEquals(0L, f.noticeRevision);
        assertEquals(0, f.noticeStatus);
    }

    private void portraits(Request r) {
        PIXELS[SMILE_MS] = 552;
        PIXELS[SMILE_X] = 165;
        PIXELS[SMILE_Y] = 248;
        PIXELS[SMILE_WIDTH] = 546;
        PIXELS[SMILE_HEIGHT] = 132;
        PIXELS[NEW_SMILE] = 1;
        try { reply(r, STAY, null); }
        finally { java.util.Arrays.fill(PIXELS, SMILE_MS, HEADER, 0); }
    }

    @Test public void happyPortraitWaitsForOneSelectionAndIgnoresBackgroundTime() {
        top.onVisibilityAggregated(true);
        key(KEYCODE_DPAD_DOWN);
        portraits(take(DOWN));
        waitForFrames(400);
        key(KEYCODE_DPAD_UP);
        portraits(take(UP));
        waitForFrames(200);
        assertFalse(smiling(top));
        focus(false);
        waitForFrames(5000);
        assertFalse(smiling(top));
        focus(true);
        waitForFrames(351);
        assertFalse(smiling(top));
        touch(top, MotionEvent.ACTION_DOWN, 300, 360);
        waitForFrames(1);
        assertTrue(smiling(top));
        waitForFrames(1200);
        assertTrue(smiling(top));
        touch(top, MotionEvent.ACTION_UP, 300, 360);
        reply(take(TAP), STAY, null);
        assertFalse(smiling(top));
        assertNull(getField(top, "smile"));
        assertNull(pending.get());
        assertEquals(0L, (long) getField(engine, "serial"));
    }

    private void animate(Request r) {
        PIXELS[FIRST_MS] = 250;
        PIXELS[SECOND_MS] = 375;
        PIXELS[NEW_POSE] = 1;
        try { reply(r, STAY, null); }
        finally { PIXELS[FIRST_MS] = PIXELS[SECOND_MS] = PIXELS[NEW_POSE] = 0; }
    }

    @Test public void sleepClockStopsOnPauseAndDoesNotAdvanceTheGuestOrConsumeTouches() {
        top.onVisibilityAggregated(true);
        assertFalse(scheduled(top));
        key(KEYCODE_BUTTON_R1);
        animate(take(DETAILS));
        assertTrue(scheduled(top));
        assertFalse(alternate(top));
        waitForFrames(249);
        assertFalse(alternate(top));
        touch(top, MotionEvent.ACTION_DOWN, 1680, 922);
        waitForFrames(1);
        assertTrue(alternate(top));
        touch(top, MotionEvent.ACTION_UP, 1680, 922);
        assertFalse(scheduled(top));
        reply(take(TAP), MISS, null);
        waitForFrames(150);
        controller.pause();
        assertFalse(scheduled(top));
        waitForFrames(5000);
        assertTrue(alternate(top));
        controller.resume();
        assertTrue(scheduled(top));
        waitForFrames(224);
        assertTrue(alternate(top));
        waitForFrames(1);
        assertFalse(alternate(top));
        focus(false);
        assertFalse(scheduled(top));
        focus(true);
        assertTrue(scheduled(top));
        key(KEYCODE_BUTTON_B);
        assertFalse(scheduled(top));
        reply(take(BACK), STAY, null);
        assertFalse(scheduled(top));
        waitForFrames(1000);
        assertFalse(alternate(top));
        assertEquals(0L, (long) getField(engine, "serial"));
        assertNull(pending.get());
    }

    @Test public void sleepCannotCrossSelectionOrSecondaryRemoval() {
        PlayerSurface other = new PlayerSurface(owner, owner, true);
        FrameLayout host = new FrameLayout(owner);
        host.addView(other);
        setField(owner, "secondary", other);
        other.surfaceChanged(other.getHolder(), 0, DETAIL, HEIGHT);
        animate(take(DRAW));
        PlayerSavePanel lower = getField(saves, "bottom");
        lower.layout(0, 0, DETAIL, HEIGHT);
        lower.onVisibilityAggregated(true);
        assertTrue(scheduled(lower));
        assertFalse(scheduled(top));
        waitForFrames(250);
        assertTrue(alternate(lower));
        key(KEYCODE_DPAD_DOWN);
        assertFalse(scheduled(lower));
        reply(take(DOWN), STAY, null);
        assertFalse(alternate(lower));
        assertFalse(scheduled(lower));
        key(KEYCODE_DPAD_UP);
        animate(take(UP));
        assertTrue(scheduled(lower));
        lower.onVisibilityAggregated(false);
        assertFalse(scheduled(lower));
        lower.onVisibilityAggregated(true);
        assertTrue(scheduled(lower));
        owner.onDisplayRemoved(3);
        assertFalse(scheduled(lower));
        assertNull(getField(lower, "sleep"));
        reply(take(DRAW), STAY, null);
        waitForFrames(1000);
        assertFalse(alternate(lower));
        assertFalse(scheduled(top));
        assertNull(pending.get());
    }

    @Test public void attachedSleepPanelFollowsWindowVisibilityAndRemoval() {
        try (ActivityController<Activity> shell = Robolectric.buildActivity(Activity.class).setup()) {
            FrameLayout host = new FrameLayout(shell.get());
            shell.get().setContentView(host);
            // The headless shell attaches the view with GONE window status.
            // Simulate the visible window before Android attaches the panel.
            Object attach = getField(host, "mAttachInfo");
            setField(attach, "mWindowVisibility", View.VISIBLE);
            PlayerSavePanel panel = new PlayerSavePanel(host, saves, DETAIL);
            panel.layout(0, 0, DETAIL, HEIGHT);
            PIXELS[FIRST_MS] = 250;
            PIXELS[SECOND_MS] = 375;
            Sleep sleep;
            try { sleep = new Sleep(PIXELS, false); }
            finally { PIXELS[FIRST_MS] = PIXELS[SECOND_MS] = 0; }
            panel.present(Bitmap.createBitmap(DETAIL, HEIGHT, Bitmap.Config.ARGB_8888), null, false, sleep, null);
            assertTrue(scheduled(panel));
            panel.setVisibility(View.INVISIBLE);
            assertFalse(scheduled(panel));
            panel.setVisibility(View.VISIBLE);
            assertTrue(scheduled(panel));
            host.removeView(panel);
            assertFalse(scheduled(panel));
            waitForFrames(1000);
            assertFalse(alternate(panel));
        }
    }
}
