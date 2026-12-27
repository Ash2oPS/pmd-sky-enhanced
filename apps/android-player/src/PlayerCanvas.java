package org.skyfoundation.player;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Rect;
import android.view.SurfaceHolder;

/** Recovery after an EGL failure. No second choice of layout, phase or touch
 * geometry. The atlas is allocated only when the main GL context is retired. */
final class PlayerCanvas implements PlayerTarget {
    private final SurfaceHolder holder;
    private final Bitmap texture = Bitmap.createBitmap(1024, 1024, Bitmap.Config.ARGB_8888);
    private final Paint paint = new Paint(0);
    private final Rect src = new Rect(), dst = new Rect();
    private int width, height;

    PlayerCanvas(SurfaceHolder holder) {
        this.holder = holder;
        paint.setFilterBitmap(false);
        texture.setDensity(Bitmap.DENSITY_NONE);
    }

    @Override public void resize(int w, int h) {
        if (w <= 0 || h <= 0) throw new IllegalArgumentException("Invalid display");
    }

    @Override public void upload(int[] pixels, int w, int h) {
        if (w <= 0 || w > 1024 || h <= 0 || h > 1024 || w*h > pixels.length)
            throw new IllegalArgumentException("Invalid texture");
        texture.setPixels(pixels, 0, w, 0, 0, w, h);
        width = w;
        height = h;
    }

    private static int position(int a, int b, int phase) {
        return (int) (((long) a * (65536 - phase) + (long) b * phase + 32768) >> 16);
    }

    @Override public void draw(int[] q, int count, int phase, boolean composite) {
        if (count < 0 || count > 256 || q.length < count * 10 || phase < 0 || phase > 65536)
            throw new IllegalArgumentException("Invalid commands");
        for (int p = 0; p < count * 10; p += 10) {
            int w = q[p+2], h = q[p+3], dw = q[p+8], dh = q[p+9];
            if (q[p] < 0 || q[p+1] < 0 || w <= 0 || h <= 0 || q[p] > width - w
                    || q[p+1] > height - h || dw <= 0 || dw > 65535 || dh <= 0 || dh > 65535
                    || w * dh != h * dw) throw new IllegalArgumentException("Invalid rectangle");
        }
        Canvas canvas = holder.lockHardwareCanvas();
        if (canvas == null) throw new IllegalStateException("Canvas unavailable");
        try {
            canvas.drawColor(Color.BLACK);
            for (int p = 0; p < count * 10; p += 10) {
                int x = position(q[p+4], q[p+6], phase);
                int y = position(q[p+5], q[p+7], phase);
                src.set(q[p], q[p+1], q[p]+q[p+2], q[p+1]+q[p+3]);
                dst.set(x, y, x + q[p+8], y + q[p+9]);
                canvas.drawBitmap(texture, src, dst, paint);
            }
        } finally {
            holder.unlockCanvasAndPost(canvas);
        }
    }
}
