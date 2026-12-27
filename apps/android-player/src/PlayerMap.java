package org.skyfoundation.player;

import java.util.Arrays;

/**
 * Render only the discovered map currently posted by the game. Logical pixels
 * are expanded uniformly inside the map window. Avoid a Canvas call per pixel.
 */
final class PlayerMap {
    static final int WIDTH = 1056, HEIGHT = 652;
    private static final int COLS = 224, ROWS = 128;
    private static final int TILE = 4;
    private static final int BACK = 0x111f38;
    final int[] pixels = new int[WIDTH * HEIGHT];
    private final int[] source = new int[COLS * ROWS];
    private final byte[] cells = new byte[COLS * ROWS / 16];
    private int height, left, top, right, bottom, scale, ox, oy;
    private int markerX, markerY;

    void clear() {
        height = 0;
        Arrays.fill(pixels, 0);
        Arrays.fill(source, 0);
        Arrays.fill(cells, (byte) 0);
    }

    private static int sample(int color, boolean secondary) {
        if ((color >>> 24) != 255) return 0;
        int rgb = color & 0xffffff;
        if (secondary) {
            switch (rgb) {
                case 0x7b6b31: case 0x635229: case 0x948439: case 0x4a3918: return 0;
                default: return color;
            }
        }
        // A uses transparent entries and a brighter blue ink.
        return rgb == 0x0000ff ? 0xff0000e7 : color;
    }

    /** The source can blink even while all other team information is unchanged. */
    boolean update(PlayerFrame f, boolean secondary, int available) {
        if (available < 162 || available > HEIGHT) throw new IllegalArgumentException();
        boolean blank = secondary ? f.data[48] != 2 : f.data[13] != 1;
        int mx = secondary || blank ? -1 : f.data[14], my = secondary || blank ? -1 : f.data[15];
        boolean changed = height != available || markerX != mx || markerY != my;
        height = available;
        markerX = mx;
        markerY = my;
        int[] src = secondary ? f.panels : f.map;
        for (int y = 0; y < ROWS; ++y) {
            int at = secondary ? 256 * y + 16 : COLS * y;
            for (int x = 0; x < COLS; ++x) {
                int p = y * COLS + x;
                int next = blank ? 0 : sample(src[at + x], secondary);
                if (source[p] != next) {
                    source[p] = next;
                    changed = true;
                }
            }
        }
        if (!changed) return false;
        layout();
        backdrop();
        if (left < right && top < bottom) {
            terrain(0);
            terrain(1);
            terrain(2);
            symbols();
        }
        return true;
    }

    private static int symbol(int rgb) {
        switch (rgb) {
            case 0x00e7e7: return 1;
            case 0xe70000: return 2;
            case 0xe7e700: return 3;
            case 0xffff73: return 4;
            default: return 0;
        }
    }

    private void layout() {
        left = COLS;
        top = ROWS;
        right = bottom = 0;
        Arrays.fill(cells, (byte) 0);
        for (int y = 0; y < ROWS; ++y) {
            for (int x = 0; x < COLS; ++x) {
                int q = source[y * COLS + x];
                if (q == 0) continue;
                left = Math.min(left, x & -TILE);
                right = Math.max(right, (x & -TILE) + TILE);
                top = Math.min(top, y & -TILE);
                bottom = Math.max(bottom, (y & -TILE) + TILE);
                int i = y / TILE * (COLS / TILE) + x / TILE;
                cells[i] = (byte) Math.max(cells[i], 1 + symbol(q & 0xffffff));
            }
        }
        if (left > right) left = top = 0;
        int w = Math.max(1, right - left), h = Math.max(1, bottom - top);
        scale = Math.min(14, Math.min((WIDTH - 48) / w, (height - 34) / h));
        ox = (WIDTH - (right - left) * scale) / 2 - left * scale;
        oy = (height - (bottom - top) * scale) / 2 - top * scale;
    }

    private void fill(int x, int y, int w, int h, int color) {
        int begin = Math.max(x, 0), end = Math.min(WIDTH, x + w);
        if (begin >= end) return;
        for (int j = Math.max(0, y); j < Math.min(y + h, height); ++j) {
            int offset = j * WIDTH;
            Arrays.fill(pixels, offset + begin, offset + end, 0xff000000 | color);
        }
    }

    private void backdrop() {
        Arrays.fill(pixels, 0, height * WIDTH, 0xff000000 | BACK);
        int gap = TILE * scale;
        while (gap < 28) gap *= 2;
        for (int x = Math.floorMod(ox + left * scale, gap); x < WIDTH; x += gap) {
            for (int y = Math.floorMod(oy + top * scale, gap); y < height; y += gap) {
                if (x <= 4 || y <= 4 || x + 5 >= WIDTH || y + 5 >= height) continue;
                fill(x - 3, y, 8, 2, 0x21395a);
                fill(x, y - 3, 2, 8, 0x21395a);
            }
        }
    }

    private void terrain(int pass) {
        int z = scale, e = Math.max(1, z / 5);
        for (int y = top; y < bottom; ++y) {
            for (int x = left; x < right; ++x) {
                int pos = COLS * y + x;
                if (source[pos] == 0) continue;
                int l = ox + x * z, t = oy + y * z;
                if (pass == 0) {
                    fill(l - e * 2, t + e, z + 4 * e, z + 4 * e, 0x070e23);
                } else if (pass == 1) {
                    fill(l - e, t + e, z + 2 * e, z + 2 * e, 0x245d9c);
                } else {
                    int q = source[pos] & 0xffffff;
                    int cell = cells[y / 4 * (COLS / 4) + x / 4];
                    boolean edge = q == 0xffffff && (cell != 5 || x % 4 == 0 || x % 4 == 3
                            || y % 4 == 0 || y % 4 == 3);
                    int color = edge ? 0xa9e6ff : (((x / 4 + y / 4) & 1) == 0 ? 0x335dab : 0x3764b1);
                    // Unknown symbols (traps, stairs, special states) keep their own ink.
                    if (q != 0xffffff && q != 0x0000e7 && symbol(q) == 0) color = q;
                    fill(l, t, z, z, color);
                    if (edge && y > 0 && source[pos - COLS] == 0) fill(l, t, z, e, 0xddfaff);
                }
            }
        }
    }

    private void symbols() {
        for (int y = top; y < bottom; y += TILE) {
            for (int x = left; x < right; x += TILE) {
                int type = cells[y / TILE * (COLS / TILE) + x / TILE] - 1;
                if (type <= 0) continue;
                mark(type, ox + (x + 2) * scale, oy + (y + 2) * scale,
                        Math.max(4, (type == 4 ? 17 : 14) * scale / 10));
            }
        }
        if (markerX >= left && markerX < right && markerY >= top && markerY < bottom) {
            mark(4, ox + markerX * scale, oy + markerY * scale, Math.max(4, 17 * scale / 10));
        }
    }

    private void mark(int kind, int x, int y, int r) {
        int a = Math.max(1, r / 5);
        int color = kind == 1 ? 0x58f7ff : kind == 2 ? 0xff455e : 0xffc42b;
        int light = kind == 1 ? 0xecffff : kind == 2 ? 0xffabba : kind == 3 ? 0xffff79 : 0xffffff;
        int edge = kind == 1 ? 0x063e60 : kind == 2 ? 0x73142b : 0x884000;
        if (kind <= 2) {
            int b = kind == 1 ? Math.max(1, r * 3 / 4) : r;
            for (int pass = 0; pass <= 1; ++pass) {
                for (int t = -b; t <= b; t += a) {
                    int h = (b - Math.abs(t)) / a * a;
                    if (pass == 0) fill(x-h-a, y+t-a, 2*h+3*a, 3*a, 0x0b162e);
                    else fill(x-h, y+t, 2*h+a, a, t == b ? edge : t < 0 ? light : color);
                }
            }
            fill(x-a, y-a, 2*a, 2*a, kind == 1 ? 0xffffff : 0xfff0ac);
            return;
        }
        int b = kind == 4 ? r+1 : r-1;
        for (int i = 0; i < 4; ++i) {
            int z = b - i * a;
            if (z < 1) break;
            int c = i == 0 ? 0x101833 : i == 1 ? (kind == 4 ? 0xffeb44 : edge)
                    : i == 2 ? (kind == 4 ? 0xf78a24 : color) : light;
            int d = Math.max(1, z / 2);
            fill(x-z, y-d, 2*z, 2*d, c);
            fill(x-d, y-z, 2*d, 2*z, c);
            if (z >= 4) fill(x-z+a, y-z+a, 2*z-2*a, 2*z-2*a, c);
        }
        if (kind == 4) {
            fill(x-a, y-3*a, 2*a, 6*a, 0xffffff);
            fill(x-3*a, y-a, 6*a, 2*a, 0xffffff);
        }
    }
}
