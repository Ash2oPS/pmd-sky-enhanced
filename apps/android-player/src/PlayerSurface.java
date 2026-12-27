package org.skyfoundation.player;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Rect;
import android.os.Handler;
import android.os.HandlerThread;
import android.util.Log;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;

/** One output with a single replaceable pending frame. No simulation on this thread. */
final class PlayerSurface extends SurfaceView implements SurfaceHolder.Callback, Runnable {
    private static final int PANEL_PIXELS = 256 * 192;
    private final PlayerActivity owner;
    private final boolean bottom;
    private final HandlerThread thread;
    private final Handler worker;
    private final Bitmap image;
    private final int[] pending;
    private final Paint paint = new Paint();
    private final Rect source = new Rect(), dest = new Rect();
    private final Object fence = new Object();
    private boolean stacked, released, queued, dirty, failed;
    private PlayerLayout layout;
    private volatile PlayerLayout shown;
    private int pointer = -1, device;

    PlayerSurface(Context context, PlayerActivity activity, boolean bottom) {
        super(context);
        this.owner = activity;
        this.bottom = bottom;
        stacked = !bottom;
        paint.setFilterBitmap(false);
        image = Bitmap.createBitmap(256, bottom ? 192 : 384, Bitmap.Config.ARGB_8888);
        image.setHasAlpha(false);
        pending = new int[bottom ? PANEL_PIXELS : 2 * PANEL_PIXELS];
        thread = new HandlerThread(bottom ? "SkyBottom" : "SkyTop");
        thread.start();
        worker = new Handler(thread.getLooper());
        getHolder().addCallback(this);
    }

    boolean ready() { return layout != null && !released; }
    boolean showing() { return ready() && shown != null; }

    @Override public void surfaceCreated(SurfaceHolder holder) { }

    @Override public void surfaceChanged(SurfaceHolder holder, int format, int w, int h) {
        if (released) return;
        configure(w, h);
    }

    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        configure(0, 0);
    }

    void stack(boolean value) {
        if (value == stacked || bottom || released) return;
        stacked = value;
        if (layout != null) configure(layout.surfaceWidth, layout.surfaceHeight);
    }

    private void configure(int width, int height) {
        cancelTouch();
        boolean wasActive = layout != null;
        PlayerLayout next = width > 0 && height > 0 ? new PlayerLayout(width, height, stacked) : null;
        if (next != null && next.width == 0) next = null;
        // A retiring surface waits for at most the current canvas submission.
        synchronized (fence) {
            synchronized (pending) {
                dirty = false;
                layout = next;
                shown = null;
            }
        }
        if (wasActive != (next != null)) {
            Log.i(PlayerActivity.TAG, (bottom ? "secondary" : "primary")
                    + (next == null ? " inactive" : " active"));
        }
        owner.surfaceChanged(this);
    }

    void release() {
        if (released) return;
        released = true;
        getHolder().removeCallback(this);
        configure(0, 0);
        thread.quitSafely();
    }

    void offer(int[] pixels) {
        synchronized (pending) {
            if (layout == null) return;
            System.arraycopy(pixels, bottom ? PANEL_PIXELS : 0, pending, 0, layout.rows * 256);
            dirty = true;
            if (!queued) queued = worker.post(this);
        }
    }

    @Override public void run() {
        synchronized (fence) {
            PlayerLayout current;
            synchronized (pending) {
                queued = false;
                if (!dirty || layout == null) return;
                current = layout;
                image.setPixels(pending, 0, 256, 0, 0, 256, current.rows);
                dirty = false;
            }
            source.set(0, 0, 256, current.rows);
            dest.set(current.left, current.top, current.left + current.width, current.top + current.height);
            SurfaceHolder holder = getHolder();
            try {
                Canvas canvas = holder.lockHardwareCanvas();
                try {
                    canvas.drawColor(Color.BLACK);
                    canvas.drawBitmap(image, source, dest, paint);
                } finally {
                    holder.unlockCanvasAndPost(canvas);
                }
                owner.submitted(bottom);
                boolean first = shown == null;
                shown = current;
                if (bottom && first) post(() -> owner.surfaceChanged(this));
                failed = false;
            } catch (RuntimeException unavailable) {
                if (!failed) Log.w(PlayerActivity.TAG, "surface submission failed");
                shown = null;
                if (bottom && !failed) post(() -> owner.surfaceChanged(this));
                failed = true;
            }
        }
    }

    void cancelTouch() {
        if (pointer != -1) owner.input().release(true);
        pointer = -1;
    }

    @Override public boolean onTouchEvent(MotionEvent event) {
        PlayerLayout view = shown;
        if (!owner.acceptsTouch(this) || view == null || (!bottom && !stacked)) {
            cancelTouch();
            return false;
        }
        int action = event.getActionMasked();
        if (action == MotionEvent.ACTION_CANCEL || event.getPointerCount() != 1) {
            cancelTouch();
            return true;
        }
        if (action == MotionEvent.ACTION_DOWN) {
            cancelTouch();
            pointer = event.getPointerId(0);
            device = event.getDeviceId();
        }
        if (pointer == -1 || device != event.getDeviceId() || pointer != event.getPointerId(0))
            return true;
        if (action == MotionEvent.ACTION_UP) {
            pointer = -1;
            owner.input().release(false);
            return true;
        }
        // Surface and view sizes can diverge during a resize.
        int hit = view.hit(event.getX() * view.surfaceWidth / getWidth(),
                event.getY() * view.surfaceHeight / getHeight());
        if (hit < 0) {
            cancelTouch();
        } else {
            owner.input().point(device, hit & 255, hit >>> 8, action == MotionEvent.ACTION_DOWN);
        }
        return true;
    }
}
