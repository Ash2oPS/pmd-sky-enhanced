package org.skyfoundation.probe;

import android.app.Activity;
import android.app.Presentation;
import android.content.Context;
import android.hardware.display.DisplayManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.Looper;
import android.os.SystemClock;
import android.util.Log;
import android.view.Choreographer;
import android.view.Display;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import java.util.Arrays;
import java.util.Locale;
import java.util.concurrent.CountDownLatch;

// Test-only host. Exits automatically. No launcher, runtime permissions or game UI.
public final class LabActivity extends Activity implements DisplayManager.DisplayListener {
    static { System.loadLibrary("android_lab"); }
    private static native int attach(Surface surface, int width, int height);
    private static native int frame();
    private static native int detach();
    private static native int advance(long elapsedNs);
    String tag = "SkyLab";
    final Handler main = new Handler(Looper.getMainLooper());
    DisplayManager displays;
    Panel primary;
    Presentation presentation;
    Panel secondary;
    boolean active, suppressSecond, injecting;
    long prior, ticks, elapsed;
    int primaryHz, secondaryHz;

    @SuppressWarnings("deprecation") // Explicit edge-to-edge for API 30 through 34.
    static void fullscreen(Window window) {
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= 30) {
            if (Build.VERSION.SDK_INT < 35) window.setDecorFitsSystemWindows(false);
            WindowInsetsController c = window.getInsetsController();
            if (c != null) c.hide(WindowInsets.Type.systemBars());
        }
    }

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        String run = getIntent().getStringExtra("run");
        if (run != null && run.matches("[0-9a-f]{12}")) tag += run;
        primaryHz = getIntent().getIntExtra("primaryHz", 60) == 120 ? 120 : 60;
        secondaryHz = getIntent().getIntExtra("secondaryHz", 60) == 120 ? 120 : 60;
        displays = getSystemService(DisplayManager.class);
        primary = new Panel(this, "primary", primaryHz);
        setContentView(primary);
        // Android 13 needs an installed DecorView before getInsetsController().
        fullscreen(getWindow());
        int seconds = Math.max(4, Math.min(1800, getIntent().getIntExtra("seconds", 10)));
        Log.i(tag, "create seconds=" + seconds + " primaryHz=" + primaryHz + " secondaryHz=" + secondaryHz);
        main.postDelayed(() -> {
            Log.i(tag,"end ticks=" + ticks + " elapsed_ns=" + elapsed);
            finishAndRemoveTask();
        }, seconds * 1000L);
        if (getIntent().getBooleanExtra("cycle", false)) {
            main.postDelayed(() -> { suppressSecond = true; hideSecond(); }, 2300);
            main.postDelayed(() -> { suppressSecond = false; refreshSecond(); }, 3300);
        }
        if (getIntent().getBooleanExtra("recreate", false) && saved == null) {
            main.postDelayed(() -> { if (active) recreate(); }, 4100);
        }
        if (getIntent().getBooleanExtra("inputs", false)) {
            main.postDelayed(() -> {
                if (!active) return;
                Log.i(tag, "synthetic input begin");
                injecting = true;
                try {
                    primary.syntheticTouch();
                    if (secondary != null) secondary.syntheticTouch();
                    dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN,KeyEvent.KEYCODE_BUTTON_A));
                    dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_UP,KeyEvent.KEYCODE_BUTTON_A));
                } finally {
                    injecting = false;
                }
                Log.i(tag, "synthetic input end");
            }, 1700);
        }
    }

    // One foreground simulation clock, irrespective of how many panels exist.
    final Choreographer.FrameCallback simulation = new Choreographer.FrameCallback() {
        public void doFrame(long now) {
            if (!active) return;
            if (prior != 0 && now > prior) {
                int n = advance(now - prior);
                if (n < 0) Log.e(tag, "clock error=" + n);
                else ticks += n;
                elapsed += now - prior;
            }
            prior = now;
            Choreographer.getInstance().postFrameCallback(this);
        }
    };

    @Override public void onResume() {
        super.onResume();
        active = true;
        prior = 0;
        if (elapsed == 0) advance(-1);
        displays.registerDisplayListener(this, main);
        primary.resume();
        refreshSecond();
        Choreographer.getInstance().postFrameCallback(simulation);
        Log.i(tag, "resume");
    }

    @Override public void onPause() {
        active = false;
        displays.unregisterDisplayListener(this);
        Choreographer.getInstance().removeFrameCallback(simulation);
        hideSecond();
        primary.suspend();
        Log.i(tag, "pause ticks=" + ticks + " elapsed_ns=" + elapsed);
        super.onPause();
    }

    @Override public void onDestroy() {
        main.removeCallbacksAndMessages(null);
        primary.close();
        Log.i(tag,"destroy");
        super.onDestroy();
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        Log.i(tag,"focus=" + focused);
        if (focused && primary != null) {
            fullscreen(getWindow());
            refreshSecond();
        }
    }

    // Let the owner reclaim either display immediately. Do not log touch
    // positions, device identifiers or button values from a real interaction.
    void stopOnInput() {
        if (!isFinishing()) {
            Log.i(tag, "interrupted by input");
            finishAndRemoveTask();
        }
    }

    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        if (KeyEvent.isGamepadButton(event.getKeyCode())) {
            if (!injecting) stopOnInput();
            else if (event.getRepeatCount() == 0) Log.i(tag,"gamepad action=" + event.getAction() + " code=" + event.getKeyCode());
            return true;
        }
        return super.dispatchKeyEvent(event);
    }

    @Override public void onDisplayAdded(int id) { refreshSecond(); }
    @Override public void onDisplayRemoved(int id) { refreshSecond(); }
    @Override public void onDisplayChanged(int id) { refreshSecond(); }

    void hideSecond() {
        Presentation old = presentation;
        Panel panel = secondary;
        presentation = null;
        secondary = null;
        if (panel != null) panel.close();
        if (old != null) old.dismiss();
    }

    void refreshSecond() {
        if (!active || suppressSecond || getIntent().getBooleanExtra("single", false)) return;
        Display host = primary.getDisplay();
        if (host == null) return;
        Display candidate = null;
        for (Display d : displays.getDisplays(DisplayManager.DISPLAY_CATEGORY_PRESENTATION)) {
            if (!d.isValid() || d.getDisplayId() == host.getDisplayId() || d.getState() != Display.STATE_ON) continue;
            if (candidate != null) {
                Log.w(tag, "ambiguous outputs, keeping primary only");
                hideSecond();
                return;
            }
            candidate = d;
        }
        if (presentation != null && candidate != null && presentation.isShowing()
                && presentation.getDisplay().getDisplayId() == candidate.getDisplayId()) return;
        hideSecond();
        if (candidate == null) return;
        try {
            presentation = new Presentation(this, candidate, android.R.style.Theme_Material_NoActionBar_Fullscreen);
            // SurfaceFlinger labels an untitled Presentation as SurfaceView[].
            // Give the lab its own identity without claiming other anonymous layers.
            Window output = presentation.getWindow();
            WindowManager.LayoutParams attributes = output.getAttributes();
            attributes.setTitle(getPackageName() + "/Secondary");
            output.setAttributes(attributes);
            secondary = new Panel(presentation.getContext(), "secondary", secondaryHz);
            presentation.setContentView(secondary);
            presentation.show();
            fullscreen(presentation.getWindow());
            secondary.resume();
        } catch (WindowManager.InvalidDisplayException | WindowManager.BadTokenException e) {
            Log.w(tag, "secondary unavailable " + e.getClass().getSimpleName());
            hideSecond();
        }
    }

    final class Panel extends SurfaceView implements SurfaceHolder.Callback {
        final String role;
        final int hz;
        final HandlerThread thread;
        final Handler worker;
        boolean active, closed, started;
        int width, height;
        volatile int generation;
        Panel(Context context, String role, int hz) {
            super(context);
            this.role = role;
            this.hz = hz;
            thread = new HandlerThread("SkyLab-" + role);
            thread.start();
            worker = new Handler(thread.getLooper());
            getHolder().addCallback(this);
        }
        public void surfaceCreated(SurfaceHolder holder) { Log.i(tag, role + " created"); }
        public void surfaceChanged(SurfaceHolder holder,int format,int w,int h) {
            stopRender();
            width=w;
            height=h;
            startRender();
        }
        public void surfaceDestroyed(SurfaceHolder holder) {
            stopRender();
            width=height=0;
            Log.i(tag,role + " destroyed");
        }
        void resume() { active=true; startRender(); }
        void suspend() { active=false; stopRender(); }
        void close() {
            if (closed) return;
            closed=true;
            suspend();
            getHolder().removeCallback(this);
            thread.quitSafely();
        }
        void syntheticTouch() {
            long now=SystemClock.uptimeMillis();
            for (int action : new int[]{MotionEvent.ACTION_DOWN,MotionEvent.ACTION_UP}) {
                MotionEvent event = MotionEvent.obtain(now,now,action,width/2f,height/2f,0);
                try { dispatchTouchEvent(event); }
                finally { event.recycle(); }
            }
        }
        @Override public boolean onTouchEvent(MotionEvent event) {
            if (event.getActionMasked() == MotionEvent.ACTION_DOWN) {
                if (!injecting) {
                    stopOnInput();
                    return true;
                }
                Display source = getDisplay();
                if (source != null) Log.i(tag, role + " pointer x=" + (int)event.getX() + " y=" + (int)event.getY()
                        + " display=" + source.getDisplayId());
            }
            return true;
        }

        // All fields below are confined to the panel Looper.
        Choreographer.FrameCallback callback;
        final long[] periods = new long[8192];
        final long[] work = new long[8192];
        long next, last, first, missed;
        int submitted, skipped, n, errors;

        void startRender() {
            Surface target = getHolder().getSurface();
            if (closed || started || !active || width <= 0 || height <= 0 || !target.isValid()) return;
            final int epoch=++generation, w=width, h=height;
            started=true;
            if (Build.VERSION.SDK_INT >= 30) {
                try { target.setFrameRate(hz, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT); }
                catch (IllegalStateException e) { Log.w(tag,role + " rate rejected"); }
            }
            Display source = getDisplay();
            if (source == null) { started=false; return; }
            Log.i(tag,role + " display=" + source.getDisplayId() + " width=" + w + " height=" + h
                    + " requested=" + hz + " reported=" + source.getRefreshRate());
            worker.post(() -> {
                n=submitted=skipped=errors=0;
                next=last=first=missed=0;
                if (generation != epoch) return;
                int status=attach(target,w,h);
                if (status != 1) { errors++; Log.e(tag,role + " attach=" + status); return; }
                callback=new Choreographer.FrameCallback() {
                    public void doFrame(long vsync) {
                        if (generation != epoch) return;
                        long step = 1_000_000_000L/hz;
                        if (next == 0) next=vsync;
                        if (vsync + 500_000L >= next) {
                            long late = Math.max(0,vsync + 500_000L - next) / step;
                            missed += late;
                            next += (late + 1) * step;
                            long start=System.nanoTime();
                            int code=frame();
                            long now=System.nanoTime();
                            if (code > 0) {
                                if (first == 0) first=now;
                                if (last!=0) {
                                    periods[n % periods.length] = now-last;
                                    work[n % work.length] = now-start;
                                    n++;
                                }
                                last=now;
                                submitted++;
                            } else if (code == 0) {
                                skipped++;
                            } else if (code == -16 && generation == epoch && target.isValid()) {
                                skipped++;
                                int retry=attach(target,w,h);
                                if (retry != 1) { errors++; Log.e(tag,role + " reattach=" + retry); return; }
                            } else { errors++; Log.e(tag,role + " frame=" + code); return; }
                        }
                        if (generation == epoch) Choreographer.getInstance().postFrameCallback(this);
                    }
                };
                Choreographer.getInstance().postFrameCallback(callback);
            });
        }

        void stopRender() {
            if (!started) return;
            started=false;
            generation++;
            CountDownLatch stopped = new CountDownLatch(1);
            worker.post(() -> {
                try {
                    if (callback != null) Choreographer.getInstance().removeFrameCallback(callback);
                    callback=null;
                    int status = detach();
                    if (status<0) {errors++;Log.e(tag,role+" detach="+status);}
                    int count = Math.min(n,periods.length);
                    double rate = last>first ? 1e9*(submitted-1)/(last-first) : 0;
                    Log.i(tag,String.format(Locale.ROOT,
                        "%s result submitted=%d fps=%.3f missed=%d skipped=%d errors=%d samples=%d period_us=%s work_us=%s",
                        role,submitted,rate,missed,skipped,errors,count,summary(periods,count),summary(work,count)));
                } finally { stopped.countDown(); }
            });
            boolean interrupted=false;
            for (;;) {
                try { stopped.await(); break; }
                catch (InterruptedException e) { interrupted=true; }
            }
            if (interrupted) Thread.currentThread().interrupt();
        }
        String summary(long[] samples,int count) {
            if (count==0) return "none";
            long[] sorted=Arrays.copyOf(samples,count);
            Arrays.sort(sorted);
            long total=0;
            for (long x : sorted) total+=x;
            String answer = "" + total/count/1000;
            for (int q : new int[]{500,950,990,999,1000}) answer += "/" + sorted[(q*count+999)/1000-1]/1000;
            return answer;
        }
    }
}
