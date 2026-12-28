package org.skyfoundation.player;

import android.app.Activity;
import android.hardware.display.DisplayManager;
import android.os.SystemClock;
import android.view.Display;
import android.view.KeyEvent;
import android.view.MotionEvent;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.Robolectric;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.annotation.Config;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.shadows.ShadowBuild;
import org.robolectric.shadows.ShadowDisplayManager;
import org.robolectric.util.ReflectionHelpers;
import static org.junit.Assert.*;

/** No Activity.onCreate, window, GPU or session. Emulate only the last
 * successful presentation so the real surface and touch callbacks can run. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35)
public final class DisplaysTouchCheck {
    @Test public void actualDisplaySelectorChecksHostIdentityAmbiguityAndRemoval() {
        PlayerActivity owner = Robolectric.buildActivity(PlayerActivity.class).get();
        PlayerSurface main = new PlayerSurface(RuntimeEnvironment.getApplication(),owner,false);
        DisplayManager manager = RuntimeEnvironment.getApplication().getSystemService(DisplayManager.class);
        ReflectionHelpers.setField(owner,"primary",main);
        ReflectionHelpers.setField(owner,"displays",manager);
        int flags = Display.FLAG_PRESENTATION;
        // The second parameter is the display type (EXTERNAL), not its flags.
        int upper = ShadowDisplayManager.addDisplay("w1920dp-h1080dp-land-mdpi",2);
        int lower = ShadowDisplayManager.addDisplay("w1240dp-h1080dp-land-mdpi",2);
        org.robolectric.Shadows.shadowOf(manager.getDisplay(upper)).setFlags(flags);
        org.robolectric.Shadows.shadowOf(manager.getDisplay(lower)).setFlags(flags);
        try (ActivityController<Activity> shell = Robolectric.buildActivity(Activity.class).setup()) {
            // Borrow an Android attachment from an empty host. No GL surface
            // or PlayerActivity engine is ever started by this test.
            Object attach = ReflectionHelpers.getField(shell.get().getWindow().getDecorView(),"mAttachInfo");
            Display original = ReflectionHelpers.getField(attach,"mDisplay");
            try {
                ReflectionHelpers.setField(main,"mAttachInfo",attach);
                ReflectionHelpers.setField(attach,"mDisplay",manager.getDisplay(upper));
                ShadowBuild.setModel("unrelated");
                assertNull(ReflectionHelpers.callInstanceMethod(owner,"bottomDisplay"));
                ShadowBuild.setModel("Thor");
                org.robolectric.Shadows.shadowOf(android.os.Looper.getMainLooper()).idle();
                assertEquals(2,manager.getDisplays(DisplayManager.DISPLAY_CATEGORY_PRESENTATION).length);
                Display chosen = ReflectionHelpers.callInstanceMethod(owner,"bottomDisplay");
                assertNotNull(chosen);
                assertEquals(lower,chosen.getDisplayId());
                ReflectionHelpers.setField(attach,"mDisplay",manager.getDisplay(lower));
                assertNull(ReflectionHelpers.callInstanceMethod(owner,"bottomDisplay"));
                ReflectionHelpers.setField(attach,"mDisplay",manager.getDisplay(upper));
                int duplicate = ShadowDisplayManager.addDisplay("w1240dp-h1080dp-land-mdpi",2);
                org.robolectric.Shadows.shadowOf(manager.getDisplay(duplicate)).setFlags(flags);
                assertNull(ReflectionHelpers.callInstanceMethod(owner,"bottomDisplay"));
                ShadowDisplayManager.removeDisplay(duplicate);
                ShadowDisplayManager.removeDisplay(lower);
                assertNull(ReflectionHelpers.callInstanceMethod(owner,"bottomDisplay"));
            } finally {
                ReflectionHelpers.setField(attach,"mDisplay",original);
                ReflectionHelpers.setField(main,"mAttachInfo",null);
            }
        } finally { main.release(); }
    }

    private static void point(PlayerSurface p, int action, int x, int y) {
        long now = SystemClock.uptimeMillis();
        MotionEvent e = MotionEvent.obtain(now,now,action,x,y,0);
        try { assertTrue(p.onTouchEvent(e)); }
        finally { e.recycle(); }
    }

    private static void verify(boolean up, boolean other, boolean button) {
        PlayerActivity owner = Robolectric.buildActivity(PlayerActivity.class).get();
        PlayerSurface main = new PlayerSurface(RuntimeEnvironment.getApplication(),owner,false);
        PlayerSurface bottom = new PlayerSurface(RuntimeEnvironment.getApplication(),owner,true);
        try {
            ReflectionHelpers.setField(owner,"primary",main);
            ReflectionHelpers.setField(owner,"secondary",bottom);
            ReflectionHelpers.setField(owner,"running",true);
            main.layout(0,0,1240,1080);
            ReflectionHelpers.setField(main,"shown",new PlayerLayout(1240,1080,true));
            bottom.layout(0,0,1240,1080);
            bottom.surfaceChanged(bottom.getHolder(),0,1240,1080);
            PlayerLayout view = new PlayerLayout(1240,1080,false);
            ReflectionHelpers.setField(bottom,"shown",view);
            if (button) {
                PlayerBoard board = ReflectionHelpers.getField(bottom,"board");
                ReflectionHelpers.setField(bottom,"boardMode",PlayerBoard.START);
                ReflectionHelpers.setField(board,"shown",view);
                ReflectionHelpers.setField(board,"shownMode",PlayerBoard.START);
                ReflectionHelpers.setField(board,"scale",1f);
                assertEquals(PlayerBoard.KEY | 1,board.hit(1020,1020));
            }
            if (other) {
                point(main,MotionEvent.ACTION_DOWN,620,540);
                point(main,MotionEvent.ACTION_UP,620,540);
            }
            int x = button ? 1020 : 620, y = button ? 1020 : 540;
            point(bottom,MotionEvent.ACTION_DOWN,x,y);
            if (up) point(bottom,MotionEvent.ACTION_UP,x,y);
            bottom.surfaceChanged(bottom.getHolder(),0,1080,1240);
            int result = owner.input().sample();
            if (other) {
                assertEquals(128,PlayerInput.x(result));
                assertEquals(0,PlayerInput.y(result));
                assertEquals(0,result&4095);
            } else assertEquals("stale contact sampled after surface generation changed",0,result);
            assertEquals(0,owner.input().sample());
        } finally {
            bottom.release();
            main.release();
        }
    }

    @Test public void inFlightContact() { verify(false,false,false); }
    @Test public void queuedShortContact() { verify(true,false,false); }
    @Test public void queuedVirtualButton() { verify(true,false,true); }
    @Test public void preserveOtherPanelWithSameDeviceId() {
        verify(false,true,false);
        verify(true,true,false);
        verify(true,true,true);
    }

    @Test public void releaseMustNotAffectReplacementOrDisconnectedController() {
        PlayerInput in = new PlayerInput();
        PlayerInput.Contact first = new PlayerInput.Contact(true);
        PlayerInput.Contact next = new PlayerInput.Contact(true);
        in.point(first,5,4,8,true);
        in.point(next,5,6,9,true);
        in.point(first,5,11,12,false);
        in.release(first,true);
        in.release(next,false);
        int state = in.sample();
        assertEquals(6,PlayerInput.x(state));
        assertEquals(9,PlayerInput.y(state));
        assertEquals(0,in.sample());
        for (int bit : new int[]{1,2,1024}) {
            in.virtualKey(next,5,bit);
            in.release(next,false);
            in.onInputDeviceRemoved(5);
            assertEquals(0,in.sample());
            in.virtualKey(next,5,bit);
            in.release(next,false);
            assertEquals(bit,in.sample());
            assertEquals(0,in.sample());
        }
        in.point(next,5,2,3,true);
        in.release(next,false);
        in.onInputDeviceRemoved(5);
        assertEquals(0,in.sample());
    }

    @Test public void disconnectedPadAndLostFocusClearQueuedPulses() {
        PlayerInput in = new PlayerInput();
        long time = SystemClock.uptimeMillis();
        for (boolean detach : new boolean[]{true,false}) {
            for (int action : new int[]{KeyEvent.ACTION_DOWN,KeyEvent.ACTION_UP}) {
                assertTrue(in.key(new KeyEvent(time,time,action,KeyEvent.KEYCODE_BUTTON_A,0,0,7,0)));
            }
            if (detach) in.onInputDeviceRemoved(7);
            else in.clear();
            assertEquals(0,in.sample());
        }
    }
}
