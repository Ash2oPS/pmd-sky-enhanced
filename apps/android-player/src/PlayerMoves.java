package org.skyfoundation.player;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.View;

/** Independent of the native panels. Only a changed diamond crosses JNI. */
final class PlayerMoves extends View {
    private static final int ENABLE = 16, RESERVE = 32, REALTIME = 64;
    private static final int HELD = 1 << 12, EDGE = 1 << 13, CANCEL = 1 << 17;
    private static final int DIRTY = 1 << 3, DUNGEON = 1 << 4;
    private static final int HINT = 1, OPEN = 2, CHOSEN = 3, REFUSED = 4;
    private static final int WIDTH = 920, HEIGHT = 540;
    private static final int[] LEFT = {1512, 1264, 1264, 1016};
    private static final int[] TOP = {718, 878, 558, 718};
    private static final int TRIGGER = 4;
    private final int[] argb = new int[WIDTH * HEIGHT];
    private final Bitmap image = Bitmap.createBitmap(WIDTH, HEIGHT, Bitmap.Config.ARGB_8888);
    private final Paint paint = new Paint(0);
    private boolean upload, refresh = true, touchHeld;
    private int epoch, sampled, pending, pointer = -1, device, pressed = -1;
    private int published, slide;
    private long changed;
    private int from, to;
    private boolean painted, inDungeon;
    private PlayerLayout original;

    PlayerMoves(Context context) {
        super(context);
        image.setDensity(Bitmap.DENSITY_NONE);
        paint.setFilterBitmap(false);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
    }

    private boolean choosing() {
        int mode = published & 7;
        return mode == OPEN || mode == REFUSED;
    }

    synchronized boolean inDungeon() { return inDungeon; }

    // Keep the passive message clear of the closing animation too.
    synchronized boolean reservesCorner() {
        return (published & 7) >= OPEN || (published == 0 && from > 0
                && SystemClock.uptimeMillis() - changed < 85);
    }

    int flags(int keys, boolean realtime) {
        return ENABLE | (realtime ? REALTIME : 0) | ((keys & EDGE) != 0 || reservesCorner() ? RESERVE : 0);
    }

    // The engine samples once per native step. Either the physical controller
    // or a touch on the reminder may own the modifier, never two selections.
    synchronized int sample(int pad) {
        sampled = epoch;
        int tap = pending;
        pending = 0;
        if ((pad & CANCEL) != 0 || (tap & CANCEL) != 0) {
            touchHeld = false;
            return CANCEL;
        }
        if ((pad & EDGE) != 0) touchHeld = false;
        if (touchHeld) return HELD | tap;
        return (pad >>> 14) != 0 ? pad : pad | tap;
    }

    synchronized boolean publish(long handle) {
        if (sampled != epoch) return true;
        int next = PlayerActivity.moves(handle, argb, refresh ? 1 : 0);
        if (next < 0) return false;
        inDungeon = (next & DUNGEON) != 0;
        next &= ~DUNGEON;
        if ((next & DIRTY) != 0) {
            upload = true;
            refresh = false;
            next &= ~DIRTY;
        } else if (next == published) return true;
        if (next != published) {
            if ((next & 7) != (published & 7)) pointer = -1;
            boolean expand = (published & 7) == HINT && (next & 7) >= OPEN;
            if (expand || (next == 0) != (published == 0)) {
                long now = SystemClock.uptimeMillis();
                from = expand ? 0 : opacity(now);
                to = next == 0 ? 0 : 255;
                changed = now;
            }
            if ((next & 7) == CHOSEN || next == 0) touchHeld = false;
            published = next;
        }
        postInvalidateOnAnimation();
        return true;
    }

    synchronized void reset() {
        inDungeon = false;
        resetGesture();
    }

    private void resetGesture() {
        ++epoch;
        pointer = -1;
        pending = published == 0 ? 0 : CANCEL;
        published = from = to = slide = 0;
        upload = painted = touchHeld = false;
        refresh = true;
        invalidate();
    }

    synchronized boolean dismiss() {
        if (!choosing()) return false;
        pointer = -1;
        pending = CANCEL;
        touchHeld = false;
        return true;
    }

    synchronized void cancelDevice(int id) {
        if (device == id) {
            pointer = -1;
            if (touchHeld || pending != 0) pending = CANCEL;
            touchHeld = false;
        }
    }

    private int opacity(long now) {
        float t = Math.min(1f, Math.max(0, now - changed) / (to == 0 ? 85f : 95f));
        return to + Math.round((from - to) * (1 - t) * (1 - t));
    }

    // The native layout keeps wide black margins. Prefer those to covering
    // the battle or the command guide. Keep touch and drawing on one transform.
    synchronized void place(PlayerLayout original) {
        this.original = original;
        // A resize does not retire the live floor or its disconnect guard.
        resetGesture();
    }

    private float scale() {
        float full = Math.min(getWidth() / 1920f, getHeight() / 1080f);
        if (original == null) return full;
        int margin = getWidth() - original.left - original.width;
        float minimum = full * (original.rows == 384 ? .66f : .6f);
        return Math.max(minimum, Math.min(full, margin / (float)WIDTH));
    }

    private float left(float s) { return (getWidth() - 1920*s) * (original == null ? .5f : 1f); }
    private float top(float s) { return (getHeight() - 1080*s) * (original == null ? .5f : 1f); }

    @Override protected void onDraw(Canvas canvas) {
        drawStep(canvas, SystemClock.uptimeMillis());
    }

    void drawStep(Canvas canvas, long now) {
        int alpha, target;
        synchronized (this) {
            if (upload) {
                image.setPixels(argb, 0, WIDTH, 0, 0, WIDTH, HEIGHT);
                upload = false;
                painted = true;
            }
            if (!painted) return;
            alpha = opacity(now);
            target = to;
        }
        if (alpha != target) postInvalidateOnAnimation();
        float s = scale();
        if (alpha == 0 || s <= 0) return;
        int saved = canvas.save();
        canvas.translate(left(s), top(s));
        canvas.scale(s, s);
        paint.setAlpha(alpha);
        slide = Math.round(14f * (255 - alpha) / 255);
        canvas.drawBitmap(image, 1000, 540 + slide, paint);
        canvas.restoreToCount(saved);
    }

    private int hit(float x, float y) {
        float s = scale();
        if (s <= 0) return -1;
        x = (x - left(s)) / s;
        y = (y - top(s)) / s - slide;
        if ((published & 7) == HINT)
            return x >= 1450 && x < 1882 && y >= 922 && y < 1038 ? TRIGGER : -1;
        if (!choosing()) return -1;
        for (int i = 0; i < 4; i++)
            if (x >= LEFT[i] && x < LEFT[i] + 380 && y >= TOP[i] && y < TOP[i] + 142) return i;
        return x >= 1396 && x < 1512 && y >= 700 && y < 878 ? TRIGGER : -1;
    }

    @Override public synchronized boolean onTouchEvent(MotionEvent event) {
        int action = event.getActionMasked();
        int at = hit(event.getX(), event.getY());
        if (action == MotionEvent.ACTION_DOWN) {
            if (pointer != -1 || event.getPointerCount() != 1) {
                pointer = -1;
                return true;
            }
            if (at < 0 && !choosing()) return reservesCorner();
            pointer = event.getPointerId(0);
            device = event.getDeviceId();
            pressed = at;
        } else if (event.getPointerCount() != 1 || action == MotionEvent.ACTION_CANCEL
                || pointer != event.getPointerId(0) || device != event.getDeviceId() || at != pressed) {
            pointer = -1;
        } else {
            for (int i = 0; i < event.getHistorySize(); i++) {
                if (hit(event.getHistoricalX(i), event.getHistoricalY(i)) != pressed) pointer = -1;
            }
            if (action == MotionEvent.ACTION_UP && pointer != -1) {
                pointer = -1;
                if (pending != 0) return true;
                if ((published & 7) == HINT && at == TRIGGER) {
                    pending = EDGE;
                    touchHeld = true;
                } else if (choosing()) {
                    if (at < 0 || at == TRIGGER) dismiss();
                    else pending = (at + 1) << 14;
                }
            }
        }
        return true;
    }
}
