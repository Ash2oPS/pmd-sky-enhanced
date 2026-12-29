package org.skyfoundation.player;

import android.graphics.Bitmap;
import android.graphics.BitmapShader;
import android.graphics.Canvas;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.Shader;
import java.util.Arrays;

/** Per-renderer drawing state. Only the border, background and key caps
 * survive a sample. The live font and destination belong to the caller. */
final class PlayerInk {
    private static final int PAPER = 0xff212121;
    private static final int PANEL = 256 * 192;
    private static final int FIRST = 32, STRIDE = 13;
    private static final int[] KEY_Y = {70, 109, 83};
    private static final int[] OPENING_KEY_Y = {83, 96, 70};
    private static final int[] BLUE = {0x2929c6, 0x3131ff, 0x4252ff, 0x526bff,
            0x638cff, 0x73a5ff, 0x7bb5ff, 0xa5d6ff, 0xe7ffff};
    private static final int[] GREEN = {0x187b18, 0x21a521, 0x39b539, 0x4abd4a,
            0x5ace5a, 0x6bd66b, 0x84e784, 0xb5f7b5, 0xf7fff7};
    private final Paint ink = new Paint(0);
    private final Paint pattern = new Paint(0);
    private final Rect source = new Rect(), dest = new Rect();
    private final Bitmap blue = bitmap(17, 17), green = bitmap(17, 17);
    private final Bitmap tile = bitmap(8, 8), keys = bitmap(36, 12);
    private final int[] scratch = new int[36 * 12];
    private final int[] rimBlue = new int[17 * 17], rimGreen = new int[17 * 17];
    private final int[] oldTile = new int[64], oldKeys = new int[36 * 12];
    private Canvas canvas;
    private int[] font;

    PlayerInk() {
        BitmapShader shader = new BitmapShader(tile, Shader.TileMode.REPEAT, Shader.TileMode.REPEAT);
        Matrix matrix = new Matrix();
        matrix.setScale(3, 3);
        shader.setLocalMatrix(matrix);
        pattern.setShader(shader);
        pattern.setFilterBitmap(false);
        ink.setFilterBitmap(false);
        clear();
    }

    private static Bitmap bitmap(int width, int height) {
        Bitmap result = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        result.setDensity(Bitmap.DENSITY_NONE);
        return result;
    }

    void begin(Canvas c, int[] liveFont) {
        canvas = c;
        font = liveFont;
    }

    void end() {
        canvas = null;
        font = null;
    }

    void clear() {
        end();
        rim(null, 0, 17, 17, false);
        rim(null, 0, 17, 17, true);
        for (int i = 0; i < 64; ++i) {
            int x = i & 7, y = i >> 3;
            boolean bright = ((x ^ y) & 4) == 0;
            boolean bevel = (x & 3) == 0 || (y & 3) == 0;
            scratch[i] = bright ? (bevel ? 0xff948439 : 0xff7b6b31)
                    : (bevel ? 0xff4a3918 : 0xff635229);
        }
        upload(tile, oldTile);
        for (int i = 0; i < scratch.length; ++i) {
            scratch[i] = keyCap(i % 36 / 12, i % 12, i / 36);
        }
        upload(keys, oldKeys);
        Arrays.fill(scratch, 0);
    }

    // The guest may publish the same theme for many consecutive frames.
    private void upload(Bitmap image, int[] previous) {
        for (int i = 0; i < previous.length; ++i) {
            if (previous[i] == scratch[i]) continue;
            System.arraycopy(scratch, 0, previous, 0, previous.length);
            image.setPixels(previous, 0, image.getWidth(), 0, 0, image.getWidth(), image.getHeight());
            return;
        }
    }

    void sample(int[] panels, int offset, int x, int y, int w, int h,
                boolean useGreen, boolean controls) {
        if (panels == null || (offset != 0 && offset != PANEL) || panels.length < offset + PANEL) {
            return;
        }
        if (controls && offset == 0) {
            sampleTile(panels);
        }
        if (w < 17 || h < 17 || w > 256 || h > 192
                || x < 0 || y < 0 || x > 256 - w || y > 192 - h) return;
        int start = offset + y * 256 + x;
        // A fading window must not tint all later frames.
        if (panels[start + 3 * 256 + 8] != (useGreen ? 0xfff7fff7 : 0xffe7ffff)
                || panels[start + 7 * 256 + 8] != PAPER) return;
        rim(panels, start, w, h, useGreen);
    }

    // A genuine repeat of four beveled squares. Other control screens may
    // have a landscape behind the window instead of this pattern.
    private void sampleTile(int[] pixels) {
        for (int y = 0; y < 8; ++y) {
            for (int x = 0; x < 8; ++x) {
                int color = pixels[y * 256 + x];
                if (color != pixels[y * 256 + x + 8] || color != pixels[(y + 8) * 256 + x]
                        || (color >>> 24) != 255) return;
                int anchor = (((x ^ y) & 4) == 0 ? 0 : 4)
                        + ((x & 3) == 0 || (y & 3) == 0 ? 0 : 257);
                if (color != pixels[anchor]) return;
                scratch[y * 8 + x] = color;
            }
        }
        if ((scratch[0] & 0xffffff) <= (scratch[9] & 0xffffff)
                || (scratch[9] & 0xffffff) <= (scratch[13] & 0xffffff)
                || (scratch[13] & 0xffffff) <= (scratch[4] & 0xffffff)
                || (scratch[0] >> 16 & 255) < 128) return;
        upload(tile, oldTile);
    }

    // Identical-looking control pages list different actions. The caller
    // verifies the heading and first line before selecting one of these rows.
    void sampleKeys(int[] pixels, boolean opening) {
        if (pixels == null || pixels.length < PANEL) return;
        int[] positions = opening ? OPENING_KEY_Y : KEY_Y;
        for (int key = 0; key < 3; ++key) {
            int paper = 0, white = 0, gray = 0;
            for (int y = 0; y < 12; ++y) {
                int row = (positions[key] + y) * 256 + 145;
                for (int x = 0; x < 12; ++x) {
                    int color = pixels[row + x];
                    if ((color >>> 24) != 255 || (color & 0xffff) != (color >> 8 & 0xffff)) return;
                    if (color == PAPER) ++paper;
                    else if (color == 0xffffffff) ++white;
                    else if ((color & 255) >= 128) ++gray;
                    scratch[y * 36 + key * 12 + x] = color;
                }
            }
            if (paper != 56 || white != 5 || gray < 24) return;
        }
        upload(keys, oldKeys);
    }

    // Procedural controls stay legible even before the guest loads its font.
    private static int keyCap(int key, int x, int y) {
        int dx = 2 * x - 11, dy = 2 * y - 10;
        if (dx * dx + dy * dy > 100) {
            return dx * dx + (dy - 2) * (dy - 2) > 100 ? PAPER : 0xff424242;
        }
        if (stroke(key, x - 3, y - 2)) return 0xff000000;
        if (stroke(key, x - 3, y - 3)) return 0xff181818;
        int light = (x - 4) * (x - 4) + (y - 2) * (y - 2);
        int gray = Math.max(156, 255 - 25 * (light / 8));
        return 0xff000000 | 0x010101 * gray;
    }

    private static boolean stroke(int key, int x, int y) {
        if (x < 0 || x >= 6 || y < 0 || y >= 7) return false;
        int side = Math.min(x, 5 - x);
        switch (key) {
            case 0: return x < 2 || (y % 3 == 0 ? x < 5 : x >= 4); // B
            case 1: return Math.abs(2 * side - Math.min(y, 6 - y) * 2 + 1) <= 1; // X
            default: // A
                int inset = Math.max(0, (4 - y) / 2);
                return y == 4 || (side >= inset && side <= inset + 1);
        }
    }

    // Store four corners and one central sample of each constant strip.
    // The corner cutouts exclude the live scenery behind the window.
    private void rim(int[] pixels, int start, int w, int h, boolean useGreen) {
        int[] colors = useGreen ? GREEN : BLUE;
        for (int y = 0; y < 17; ++y) {
            int dy = Math.min(y, 16 - y);
            int cut = dy < 2 ? 9 : dy == 2 ? 4 : dy == 3 ? 2 : dy < 6 ? 1 : 0;
            int row = start + (y <= 8 ? y : h - 17 + y) * 256;
            for (int x = 0; x < 17; ++x) {
                int dx = Math.min(x, 16 - x);
                int color;
                if (dx < cut || (dx == 8 && dy == 8)) color = 0;
                else if (pixels != null) color = pixels[row + (x <= 8 ? x : w - 17 + x)];
                else color = bevel(colors, x, y, dx, dy);
                scratch[y * 17 + x] = color;
            }
        }
        upload(useGreen ? green : blue, useGreen ? rimGreen : rimBlue);
    }

    private static int bevel(int[] colors, int x, int y, int dx, int dy) {
        int shade;
        if (dx == 8) {
            if (dy == 7) return PAPER;
            shade = dy == 2 ? (y < 8 ? 4 : 3) : dy == 3 && y > 8 ? 7
                    : dy <= 4 ? 8 : dy == 5 ? 2 : 0;
        } else if (dy == 8) {
            if (dx == 7) return PAPER;
            shade = dx == 0 ? (x < 8 ? 3 : 0) : dx == 1 ? 7 : dx <= 4 ? 8
                    : dx == 5 ? (x < 8 ? 1 : 3) : 0;
        } else {
            // Rounded diagonal bevel, lit from above and left.
            int d = dx + dy;
            shade = Math.min(7, Math.min(d - 4, 14 - d + Math.min(dx, dy) / 2));
            if (dx <= 1 && x > 8) --shade;
            if (dy <= 2 && y > 8) --shade;
        }
        return 0xff000000 | colors[Math.max(0, shade)];
    }

    void tile() {
        canvas.drawRect(0, 0, 1240, 1080, pattern);
    }

    private void blit(Bitmap image, int a, int b, int u, int v, int x, int y, int r, int d) {
        if (r <= x || d <= y) return;
        source.set(a, b, u, v);
        dest.set(x, y, r, d);
        canvas.drawBitmap(image, source, dest, ink);
    }

    void box(boolean useGreen, int x, int y, int w, int h, int scale) {
        if (scale <= 0 || w <= 0 || h <= 0) return;
        int m = Math.min(8 * scale, Math.min(w, h) / 2);
        Bitmap frame = useGreen ? green : blue;
        ink.setColor(PAPER);
        canvas.drawRect(x + m, y + m, x + w - m, y + h - m, ink);
        for (int j = 0; j < 3; ++j) {
            int top = j == 0 ? y : j == 1 ? y + m : y + h - m;
            int bottom = j == 0 ? y + m : j == 1 ? y + h - m : y + h;
            for (int i = 0; i < 3; ++i) {
                if (i == 1 && j == 1) continue;
                int left = i == 0 ? x : i == 1 ? x + m : x + w - m;
                int right = i == 0 ? x + m : i == 1 ? x + w - m : x + w;
                blit(frame, i == 0 ? 0 : i + 7, j == 0 ? 0 : j + 7,
                        i == 2 ? 17 : i + 8, j == 2 ? 17 : j + 8, left, top, right, bottom);
            }
        }
    }

    private int glyph(char c) {
        if (font == null || c < FIRST || c > 255) return -1;
        int at = (c - FIRST) * STRIDE;
        return at + STRIDE <= font.length && font[at] > 0 && font[at] <= 16 ? at : -1;
    }

    private int position(char c) {
        int at = glyph(c);
        return at >= 0 || c == ' ' ? at : glyph('?');
    }

    private int space() {
        int at = glyph(' ');
        return at < 0 ? 4 : font[at];
    }

    int len(CharSequence t) {
        int width = 0;
        for (int i = 0; i < t.length(); ++i) {
            int at = position(t.charAt(i));
            width += at < 0 ? space() : font[at];
        }
        return width;
    }

    void line(CharSequence t, int x, int y, int s, int color) {
        line(t, x, y, s, color, s);
    }

    void line(CharSequence t, int x, int y, int s, int color, int shadowX) {
        if (s <= 0 || font == null) return;
        for (int pass = 1; pass >= 0; --pass) {
            int left = x + pass * shadowX;
            ink.setColor(pass == 0 ? 0xff000000 | color : 0xff080808);
            for (int n = 0; n < t.length(); ++n) {
                int at = position(t.charAt(n));
                if (at < 0) {
                    left += space() * s;
                    continue;
                }
                int width = font[at];
                int mask = (1 << width) - 1;
                for (int j = 0; j < 12; ++j) {
                    int row = font[at + 1 + j] & mask;
                    int top = y + (j + pass) * s;
                    while (row != 0) {
                        int start = Integer.numberOfTrailingZeros(row);
                        int rest = row >>> start;
                        int limit = start + Integer.numberOfTrailingZeros(~rest);
                        canvas.drawRect(left + start * s, top, left + limit * s, top + s, ink);
                        row &= -1 << limit;
                    }
                }
                left += width * s;
            }
        }
    }

    void middle(CharSequence t, int centerX, int centerY, int s, int color) {
        line(t, centerX - len(t) * s / 2, centerY - 6 * s, s, color);
    }

    void icon(int i, int x, int y, int s) {
        if (i < 0 || i > 2 || s <= 0) return;
        blit(keys, i * 12, 0, i * 12 + 12, 12, x, y, x + 12 * s, y + 12 * s);
    }
}
