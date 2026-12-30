package org.skyfoundation.player;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Rect;
import android.os.Build;
import android.os.Handler;
import android.os.HandlerThread;
import android.util.Log;
import android.view.Choreographer;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;

import java.util.concurrent.CountDownLatch;

/** A single render owner per Surface. Only the main display samples display VSYNC. */
final class PlayerSurface extends SurfaceView implements SurfaceHolder.Callback,
        Choreographer.FrameCallback, Runnable {
    private final PlayerActivity owner;
    private final boolean bottom;
    private final PlayerInput.Contact contact;
    private final HandlerThread thread;
    private final Handler worker;
    private final Bitmap image;
    private final PlayerBoard board;
    private final Paint paint = new Paint();
    private final Rect source = new Rect(), dest = new Rect();
    private final Object fence = new Object();
    private final Object queue = new Object();
    private boolean stacked, released, queued, failed;
    private volatile PlayerLayout layout, shown;
    private volatile boolean world, smooth;
    private int pointer = -1, device, pressed = -1, boardMode;
    // The following objects live exclusively on the rendering thread.
    private PlayerGl gl;
    private PlayerBlitter blitter;
    private Choreographer callbacks;
    private volatile boolean canvasOnly;
    private long canvasEpoch = -1, canvasSerial = -1;

    PlayerSurface(Context context, PlayerActivity activity, boolean bottom) {
        super(context);
        this.owner = activity;
        this.bottom = bottom;
        contact = new PlayerInput.Contact(bottom);
        board = bottom ? new PlayerBoard() : null;
        stacked = !bottom;
        paint.setFilterBitmap(false);
        image = Bitmap.createBitmap(256, bottom ? 192 : 384, Bitmap.Config.ARGB_8888);
        image.setHasAlpha(false);
        thread = new HandlerThread(bottom ? "SkyBottom" : "SkyTop");
        thread.start();
        worker = new Handler(thread.getLooper());
        getHolder().addCallback(this);
    }

    boolean ready() { return layout != null && !released; }
    boolean showing() { return ready() && shown != null; }
    boolean projects() { return world; }
    PlayerLayout requested() { return projects() ? layout : null; }
    PlayerLayout originalPanels() { return projects() ? null : layout; }

    /** Main-thread policy. Frequency and projection are independent requests. */
    void output(boolean project, boolean interpolate) {
        if (released) return;
        world = project;
        smooth = interpolate && !bottom;
        if (layout != null) {
            rateHint();
            configure(layout.surfaceWidth, layout.surfaceHeight);
        }
    }

    private void rateHint() {
        Surface surface = getHolder().getSurface();
        if (Build.VERSION.SDK_INT >= 30 && surface != null && surface.isValid()) {
            try {
                surface.setFrameRate(smooth ? 120f : 60f, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT);
            } catch (RuntimeException ignored) {
                Log.w(PlayerActivity.TAG, "frame rate hint unavailable");
            }
        }
    }

    @Override public void surfaceCreated(SurfaceHolder holder) { rateHint(); }

    @Override public void surfaceChanged(SurfaceHolder holder, int format, int w, int h) {
        if (!released) configure(w, h);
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
        synchronized (fence) {
            layout = next;
            shown = null;
        }
        if (next == null && wasActive) detach();
        if (wasActive != (next != null)) {
            Log.i(PlayerActivity.TAG, (bottom ? "secondary" : "primary")
                    + (next == null ? " inactive" : " active " + width + "x" + height));
        }
        owner.surfaceChanged(this);
    }

    /** The holder may invalidate its native window immediately on return. */
    private void detach() {
        CountDownLatch ended = new CountDownLatch(1);
        if (!worker.postAtFrontOfQueue(() -> {
            try {
                if (callbacks != null) callbacks.removeFrameCallback(this);
                worker.removeCallbacks(this);
                synchronized (queue) { queued = false; }
                retireGl();
                blitter = null;
                if (bottom) board.clear();
                canvasOnly = false;
                canvasEpoch = canvasSerial = -1;
            } finally {
                ended.countDown();
            }
        })) return;
        boolean interrupted = false;
        while (true) {
            try {
                ended.await();
                break;
            } catch (InterruptedException again) {
                interrupted = true;
            }
        }
        if (interrupted) Thread.currentThread().interrupt();
    }

    void release() {
        if (released) return;
        released = true;
        getHolder().removeCallback(this);
        configure(0, 0);
        thread.quitSafely();
    }

    void offer() {
        synchronized (queue) {
            if (layout != null && !queued) queued = worker.post(this);
        }
    }

    @Override public void run() {
        if (!bottom) {
            if (callbacks == null) callbacks = Choreographer.getInstance();
            callbacks.postFrameCallback(this);
        } else {
            doFrame(System.nanoTime());
        }
    }

    private void retireGl() {
        if (gl == null) return;
        try {
            gl.close();
        } catch (RuntimeException ignored) {
            Log.w(PlayerActivity.TAG, "GL retirement failed");
        }
        gl = null;
    }

    private void connectGl(PlayerLayout current) {
        if (gl != null) return;
        gl = new PlayerGl(getHolder().getSurface(), current.surfaceWidth, current.surfaceHeight);
        blitter = new PlayerBlitter(gl);
    }

    // Queue before the first publication. As for draw, detach waits for
    // this worker before the holder can invalidate its window. Never hold
    // the UI fence or a frame from the feed during shader compilation.
    void warmRelief() {
        if (bottom || !world || canvasOnly) return;
        worker.post(() -> {
            PlayerLayout current = layout;
            if (current == null || !world || canvasOnly || gl != null) return;
            try {
                connectGl(current);
                gl.warmRelief();
            } catch (RuntimeException | OutOfMemoryError error) {
                retireGl();
                blitter = null;
                Log.w(PlayerActivity.TAG, "Deferring relief setup to the first scene", error);
            }
        });
    }

    @Override public void doFrame(long vsync) {
        synchronized (queue) { queued = false; }
        boolean paced = smooth && world;
        long sample = paced ? vsync - PlayerFeed.LAG_NS : vsync;
        synchronized (fence) {
            PlayerLayout current = layout;
            if (current == null) return;
            PlayerFrame f = owner.feed.acquire(sample, paced);
            if (f == null) return;
            try {
                int post;
                if (!bottom && !canvasOnly) {
                    try {
                        connectGl(current);
                        post = blitter.draw(f, current, world, paced, sample, owner.input().look(), vsync);
                    } catch (RuntimeException error) {
                        retireGl();
                        Log.w(PlayerActivity.TAG, "using projection canvas after GL failure");
                        PlayerCanvas fallback = new PlayerCanvas(getHolder());
                        if (blitter == null) blitter = new PlayerBlitter(fallback);
                        else blitter.replaceTarget(fallback);
                        canvasOnly = true;
                        post = blitter.draw(f, current, world, paced, sample);
                    }
                } else if (bottom) {
                    post = canvas(f, current);
                } else {
                    post = blitter.draw(f, current, world, paced, sample);
                }
                if (post != 0) {
                    owner.submitted(bottom, post == 2);
                    boolean first = shown == null;
                    shown = current;
                    if (bottom && first) post(() -> owner.surfaceChanged(this));
                    failed = false;
                }
                // Follow VSYNC while the engine is publishing. The next publication
                // also wakes us after suspension or a prolonged host delay.
                if ((paced && vsync - f.due < 50000000L)
                        || (!bottom && !canvasOnly && blitter.cameraMoving() && owner.acceptsTouch(this))) offer();
            } catch (RuntimeException unavailable) {
                if (!failed) Log.w(PlayerActivity.TAG, "surface submission failed");
                shown = null;
                if (bottom && !failed) post(() -> owner.surfaceChanged(this));
                failed = true;
            } finally {
                owner.feed.release(f);
            }
        }
    }

    private int canvas(PlayerFrame f, PlayerLayout current) {
        if (shown == current && canvasEpoch == f.epoch && canvasSerial == f.serial) return 0;
        int mode = PlayerBoard.NATIVE;
        if (bottom) {
            mode = board.select(f, world && owner.adaptive());
            if (shown == current && board.unchanged(f, mode, current)) return 0;
        }
        if (mode == PlayerBoard.NATIVE) {
            image.setPixels(f.panels, bottom ? PlayerFrame.PANEL : 0, 256, 0, 0, 256, current.rows);
            source.set(0, 0, 256, current.rows);
            dest.set(current.left, current.top, current.left + current.width, current.top + current.height);
        }
        SurfaceHolder holder = getHolder();
        Canvas canvas = holder.lockHardwareCanvas();
        if (canvas == null) throw new IllegalStateException("Canvas unavailable");
        try {
            canvas.drawColor(Color.BLACK);
            if (mode == PlayerBoard.NATIVE) canvas.drawBitmap(image, source, dest, paint);
            else board.draw(canvas, f, current, mode);
        } finally {
            holder.unlockCanvasAndPost(canvas);
        }
        if (bottom) board.posted(f, mode, current);
        boardMode = mode;
        canvasEpoch = f.epoch;
        canvasSerial = f.serial;
        return 1;
    }

    void cancelDevice(int id) {
        if (pointer != -1 && device == id) cancelTouch();
    }

    void cancelTouch() {
        owner.input().release(contact, true);
        pointer = -1;
        pressed = -1;
    }

    private int hit(PlayerLayout view, float x, float y) {
        if (!(x >= 0 && x < view.surfaceWidth && y >= 0 && y < view.surfaceHeight)) return -1;
        synchronized (fence) {
            if (view != shown) return -1;
            if (bottom && boardMode != PlayerBoard.NATIVE) return board.hit((int)x, (int)y);
            if (!bottom && blitter != null) return blitter.hit((int)x, (int)y);
            return bottom || stacked ? view.hit(x, y) : -1;
        }
    }

    @Override public boolean onTouchEvent(MotionEvent event) {
        PlayerLayout view = shown;
        if (!owner.acceptsTouch(this) || view == null || getWidth() <= 0 || getHeight() <= 0) {
            cancelTouch();
            return false;
        }
        int action = event.getActionMasked();
        if (action == MotionEvent.ACTION_CANCEL || event.getPointerCount() != 1) {
            cancelTouch();
            return true;
        }
        if (action == MotionEvent.ACTION_DOWN) {
            if (pointer != -1) cancelTouch();
            pointer = event.getPointerId(0);
            device = event.getDeviceId();
        }
        if (pointer == -1 || device != event.getDeviceId() || pointer != event.getPointerId(0))
            return true;
        int pos = hit(view, event.getX() * view.surfaceWidth / getWidth(),
                event.getY() * view.surfaceHeight / getHeight());
        if (action == MotionEvent.ACTION_UP) {
            boolean change = pressed == PlayerBoard.SWITCH && pos == pressed;
            pointer = pressed = -1;
            owner.input().release(contact, false);
            if (change) owner.toggleLayout();
            return true;
        }
        boolean first = action == MotionEvent.ACTION_DOWN;
        if (first) pressed = pos;
        if (pos < 0 || ((pressed >= PlayerBoard.KEY || pos >= PlayerBoard.KEY) && pos != pressed)) {
            cancelTouch();
        } else if (pos < PlayerBoard.KEY) {
            owner.input().point(contact, device, pos & 255, pos >>> 8, first);
        } else if (first && pos != PlayerBoard.SWITCH) {
            owner.input().virtualKey(contact, device, pos & 4095);
        }
        return true;
    }
}
