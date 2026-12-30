package org.skyfoundation.player;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import android.os.SystemClock;
import android.view.View;

/** Pass-through primary overlay. The engine submits only a changed status.
 * The UI thread owns both presentation times and the immutable images. */
final class PlayerNotice extends View {
    // Opt into a trailing state and full event number in the packet.
    // The JNI return value remains the number of stereo pairs.
    static final int REQUEST = 128;
    static final int SAVING = 1, SAVED = 2, FAILED = 3;
    static final int WIDTH = 420, HEIGHT = 116;
    private static final int INTRO = 115, MIN_PENDING = 640, OUTRO = 150;

    static final class Art {
        private final Bitmap[] frames = new Bitmap[3];

        // Once per selection, on the engine thread before the menu is released.
        Art(int[] source, int offset) {
            for (int i = 0; i < frames.length; ++i) {
                Bitmap image = Bitmap.createBitmap(source, offset, WIDTH, WIDTH, HEIGHT,
                        Bitmap.Config.ARGB_8888);
                image.setDensity(Bitmap.DENSITY_NONE);
                image.prepareToDraw();
                frames[i] = image;
                offset += WIDTH * HEIGHT;
            }
        }
    }

    private final Paint paint = new Paint(0);
    private final Rect bounds = new Rect();
    private final Runnable redraw = this::invalidate;
    private Art art;
    private int state;
    private long opened, reveal;

    PlayerNotice(Context context) {
        super(context);
        paint.setFilterBitmap(false);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
    }

    void install(Art value) {
        clear();
        art = value;
    }

    void clear() {
        removeCallbacks(redraw);
        if (state != 0) {
            state = 0;
            invalidate();
        }
    }

    @Override protected void onDetachedFromWindow() {
        clear();
        super.onDetachedFromWindow();
    }

    void show(int next) {
        showAt(next, SystemClock.uptimeMillis());
    }

    void showAt(int next, long now) {
        if (art == null || next < SAVING || next > FAILED) {
            clear();
            return;
        }
        removeCallbacks(redraw);
        if (next == SAVED && state == SAVING) {
            // Only a storage receipt can set SAVED. Keep a fast operation
            // legible without delaying play, and show failures immediately.
            reveal = Math.max(now, opened + MIN_PENDING);
        } else {
            opened = reveal = now;
        }
        state = next;
        invalidate();
    }

    @Override protected void onDraw(Canvas canvas) {
        drawAt(canvas, SystemClock.uptimeMillis());
    }

    void drawAt(Canvas canvas, long now) {
        if (state == 0 || art == null) return;
        removeCallbacks(redraw);
        long end = reveal + (state == FAILED ? 3000 : 1080);
        boolean finished = state != SAVING;
        if (finished && now >= end + OUTRO) {
            state = 0;
            return;
        }
        float progress = Math.min(1f, Math.max(0, now - opened) / (float) INTRO);
        float alpha = 1f - (1f - progress) * (1f - progress);
        if (finished && now > end) {
            float t = (now - end) / (float) OUTRO;
            alpha = 1f - t * t;
        }
        if (progress < 1f || (finished && now >= end)) postInvalidateOnAnimation();
        else if (finished) postDelayed(redraw, (now < reveal ? reveal : end) - now);
        int w = getWidth(), h = getHeight();
        float scale = Math.min(w / 1920f, h / 1080f);
        int right = w - Math.round(w * .0175f);
        // On 4:3 panels stay below the HP strip instead of covering it.
        int top = Math.round(h * (w * 9 < h * 14 ? .10f : .03f) - (1f - alpha) * 10 * scale);
        bounds.set(right - Math.round(scale * WIDTH), top, right, top + Math.round(scale * HEIGHT));
        paint.setAlpha(Math.round(alpha * 255));
        int shown = now < reveal ? SAVING : state;
        canvas.drawBitmap(art.frames[shown - 1], null, bounds, paint);
    }
}
