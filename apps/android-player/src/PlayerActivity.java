package org.skyfoundation.player;

import android.app.Activity;
import android.app.Presentation;
import android.hardware.display.DisplayManager;
import android.hardware.input.InputManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.view.Display;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.window.OnBackInvokedDispatcher;
import java.util.Locale;
import java.util.concurrent.atomic.AtomicLong;
import java.util.concurrent.locks.LockSupport;

/** Local foreground host. All guest state and game pixels belong to Rust. */
public final class PlayerActivity extends Activity implements DisplayManager.DisplayListener {
    static final String TAG = "SkyPlayer";
    private static final Object SESSION = new Object();
    private static native long open(String filesDir);
    private static native int frame(long handle, int keys, int touchX, int touchY,
                                    int[] pixels, short[] samples);
    private static native int flush(long handle);
    private static native void close(long handle);

    private final PlayerInput input = new PlayerInput();
    private final AtomicLong primaryPosts = new AtomicLong(), secondaryPosts = new AtomicLong();
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Engine engine = new Engine();
    private DisplayManager displays;
    private InputManager devices;
    private PlayerSurface primary;
    private volatile PlayerSurface secondary;
    private Presentation presentation;
    private boolean resumed;
    private volatile boolean running;

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        displays = getSystemService(DisplayManager.class);
        devices = getSystemService(InputManager.class);
        primary = new PlayerSurface(this, this, false);
        setContentView(primary);
        fullscreen(getWindow());
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::finishAndRemoveTask);
        }
        engine.start();
    }

    @SuppressWarnings("deprecation") // Root activities may otherwise remain in the background.
    @Override public void onBackPressed() {
        finishAndRemoveTask();
    }

    @SuppressWarnings("deprecation") // Immersive mode on API 26..29 and edge-to-edge on 30..34.
    private static void fullscreen(Window window) {
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        WindowManager.LayoutParams params = window.getAttributes();
        params.preferredRefreshRate = 60f;
        window.setAttributes(params);
        if (Build.VERSION.SDK_INT >= 30) {
            if (Build.VERSION.SDK_INT < 35) window.setDecorFitsSystemWindows(false);
            WindowInsetsController c = window.getInsetsController();
            if (c != null) {
                c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                c.hide(WindowInsets.Type.systemBars());
            }
        } else {
            window.getDecorView().setSystemUiVisibility(0x1706);
        }
    }

    @Override public void onResume() {
        super.onResume();
        resumed = true;
        displays.registerDisplayListener(this, main);
        devices.registerInputDeviceListener(input, main);
        refreshDisplay();
        updateSession();
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused && primary != null) {
            fullscreen(getWindow());
            refreshDisplay();
        }
        updateSession();
    }

    @Override public void onPause() {
        resumed = false;
        displays.unregisterDisplayListener(this);
        devices.unregisterInputDeviceListener(input);
        updateSession();
        dropSecondary();
        super.onPause();
    }

    @Override public void onDestroy() {
        engine.shutdown();
        dropSecondary();
        primary.release();
        super.onDestroy();
    }

    private void updateSession() {
        boolean next = resumed && hasWindowFocus() && !isFinishing() && primary != null && primary.ready();
        if (next == running) return;
        running = next;
        primary.cancelTouch();
        if (secondary != null) secondary.cancelTouch();
        input.clear();
        Log.i(TAG, running ? "resume" : "pause");
        engine.activate(running);
    }

    void surfaceChanged(PlayerSurface panel) {
        if (panel == secondary) primary.stack(!panel.showing());
        if (panel == primary) updateSession();
    }

    void submitted(boolean bottom) {
        (bottom ? secondaryPosts : primaryPosts).incrementAndGet();
    }

    boolean acceptsTouch(PlayerSurface panel) {
        return running && (panel == primary || panel == secondary);
    }

    PlayerInput input() { return input; }

    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        // Leave Back, Home, volume and other system actions to Android.
        return (running && input.key(event)) || super.dispatchKeyEvent(event);
    }

    @Override public boolean dispatchGenericMotionEvent(MotionEvent event) {
        return (running && input.axes(event)) || super.dispatchGenericMotionEvent(event);
    }

    @Override public void onDisplayAdded(int id) { refreshDisplay(); }
    @Override public void onDisplayChanged(int id) { refreshDisplay(); }
    @Override public void onDisplayRemoved(int id) { refreshDisplay(); }

    private void dropSecondary() {
        PlayerSurface panel = secondary;
        Presentation old = presentation;
        secondary = null;
        presentation = null;
        if (panel != null) panel.release();
        if (old != null) old.dismiss();
        primary.stack(true);
    }

    private Display bottomDisplay() {
        Display host = primary.getDisplay();
        if (host == null || !Build.MODEL.toLowerCase(Locale.ROOT).contains("thor")) return null;
        Display candidate = null;
        for (Display d : displays.getDisplays(DisplayManager.DISPLAY_CATEGORY_PRESENTATION)) {
            if (!d.isValid() || d.getDisplayId() == host.getDisplayId()
                    || d.getState() != Display.STATE_ON) continue;
            // Do not pick a generic projector, monitor or capture destination.
            Display.Mode mode = d.getMode();
            int w = mode.getPhysicalWidth(), h = mode.getPhysicalHeight();
            if (Math.min(w,h) != 1080 || Math.max(w,h) != 1240
                    || (d.getFlags() & Display.FLAG_PRIVATE) != 0) continue;
            if (candidate != null) return null;
            candidate = d;
        }
        return candidate;
    }

    private void refreshDisplay() {
        if (!resumed || isFinishing()) return;
        Display target = bottomDisplay();
        if (presentation != null && presentation.isShowing() && target != null
                && presentation.getDisplay().getDisplayId() == target.getDisplayId()) return;
        dropSecondary();
        if (target == null) return;
        try {
            Presentation current = new Presentation(this, target,
                    android.R.style.Theme_Material_NoActionBar_Fullscreen);
            presentation = current;
            Window window = current.getWindow();
            window.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE);
            secondary = new PlayerSurface(current.getContext(), this, true);
            current.setContentView(secondary);
            current.setOnDismissListener(ignored -> {
                if (current == presentation) dropSecondary();
            });
            current.show();
            window.setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT);
            fullscreen(window);
        } catch (WindowManager.InvalidDisplayException | WindowManager.BadTokenException
                | SecurityException unavailable) {
            Log.w(TAG, "secondary unavailable");
            dropSecondary();
        }
    }

    // One session owns JNI. A retiring activity releases the handle before a
    // successor may open the same files, without joining a thread on the UI.
    private final class Engine extends Thread {
        private volatile boolean done;
        // Even generations are suspended. A quick pause/resume still ends the old epoch.
        private volatile long generation;
        private volatile PlayerAudio output;
        private final int[] pixels = new int[256 * 192 * 2];
        private final short[] samples = new short[2048];

        Engine() { super("SkyEngine"); }

        void activate(boolean active) {
            if (active != ((generation & 1) != 0)) generation++;
            LockSupport.unpark(this);
            PlayerAudio audio = output;
            if (!active && audio != null) audio.suspend();
        }

        void shutdown() {
            done = true;
            LockSupport.unpark(this);
        }

        @Override public void run() {
            synchronized (SESSION) {
                try {
                    execute();
                } catch (RuntimeException | LinkageError error) {
                    fail("engine failure");
                }
            }
        }

        private void fail(String error) {
            Log.e(TAG, error);
            done = true;
            main.post(() -> {
                if (!isDestroyed() && !isFinishing()) finishAndRemoveTask();
            });
        }

        private void execute() {
            long handle = 0;
            try {
                while (!done) {
                    long epoch = generation;
                    if ((epoch & 1) == 0) {
                        LockSupport.park();
                        continue;
                    }
                    if (handle == 0) {
                        System.loadLibrary("sky_player");
                        handle = open(getFilesDir().getAbsolutePath());
                        if (handle == 0) {
                            fail("open failed");
                            return;
                        }
                    }
                    if (done || generation != epoch) continue;
                    try (PlayerAudio audio = new PlayerAudio(PlayerActivity.this)) {
                        output = audio;
                        play(handle, epoch, audio);
                    } finally {
                        output = null;
                        if (flush(handle) < 0) Log.e(TAG, "flush failed");
                    }
                }
            } finally {
                if (handle != 0) close(handle);
            }
        }

        private void play(long handle, long epoch, PlayerAudio audio) {
            long start = System.nanoTime();
            PlayerClock clock = new PlayerClock(start);
            long first = primaryPosts.get(), second = secondaryPosts.get();
            int count = 0;
            while (!done && generation == epoch) {
                long wait = clock.remaining(System.nanoTime());
                if (wait > 0) {
                    LockSupport.parkNanos(wait);
                    continue;
                }
                if (count == 300) {
                    // Report complete guest periods and accepted canvas posts separately.
                    long now = System.nanoTime();
                    long a = primaryPosts.get(), b = secondaryPosts.get();
                    Log.i(TAG, "frames=300 elapsed_ns=" + (now - start)
                            + " primary_posts=" + (a - first) + " secondary_posts=" + (b - second));
                    start = now;
                    first = a;
                    second = b;
                    count = 0;
                }
                int state = input.sample();
                int frames = frame(handle, state & 4095, PlayerInput.x(state), PlayerInput.y(state),
                        pixels, samples);
                if (frames < 0 || frames > samples.length / 2) {
                    fail("frame failed");
                    return;
                }
                if (done || generation != epoch) return;
                audio.submit(samples, frames);
                primary.offer(pixels);
                PlayerSurface other = secondary;
                if (other != null) other.offer(pixels);
                clock.next(System.nanoTime());
                count++;
            }
        }
    }
}
