package org.skyfoundation.player;

/** Fit one or two original panels. The inverse uses the same half-open bounds. */
final class PlayerLayout {
    final int left, top, width, height, rows, surfaceWidth, surfaceHeight;

    PlayerLayout(int w, int h, boolean stacked) {
        rows = stacked ? 384 : 192;
        surfaceWidth = w;
        surfaceHeight = h;
        int scale = Math.min(w / 256, h / rows);
        // Prefer exact pixels. Preserve the aspect ratio in small split windows too.
        int unit = scale > 0 ? 64 * scale : Math.min(w / 4, h / (rows / 64));
        width = unit * 4;
        height = unit * (rows / 64);
        left = (w - width) / 2;
        top = (h - height) / 2;
    }

    int hit(float x, float y) {
        if (!(x >= left && x < left + width && y >= top && y < top + height)) return -1;
        int u = (int) (((double)x - left) * 256 / width);
        int v = (int) (((double)y - top) * rows / height) - (rows - 192);
        return v < 0 ? -1 : (v << 8) | u;
    }
}
