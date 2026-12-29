package org.skyfoundation.player;

import java.util.Arrays;

/**
 * Reposition only the separated native window plane. The owner serializes
 * compose, submission, hit and clear. No reference into PlayerFeed survives.
 */
final class PlayerProjection {
    private static final int WORDS = PlayerFrame.WORDS;
    private static final int MENU = 1, OPTIONS = 4, BAG = 5, TEAM = 6;
    private static final int DIALOGUE = 8, PORTRAIT = 9, TEXT = 10, AREA = 11, ALERT = 13, RANK = 15;
    private static final int WIDTH = 256, HEIGHT = 192;
    final int[] commands = new int[256 * WORDS];
    private final long[] opaque = new long[WIDTH * HEIGHT / 64];
    private final int[] nativeY = new int[256];
    private final int[] roots = new int[20];
    private int first, count, windows, plane, width, height, belowHud, offsetX;

    void clear() {
        first = count = windows = 0;
        offsetX = 0;
        Arrays.fill(opaque, 0L);
    }

    /** Zero means submit the unmodified command list, with native touch routing. */
    int compose(PlayerFrame f, int w, int h) {
        clear();
        if (f == null || w < WIDTH || h < HEIGHT || w > 16384 || h > 16384
                || f.width != w || f.height != h) return 0;
        int[] d = f.data;
        int n = d[6], stride = d[4];
        if (d[0] != PlayerFrame.VERSION || d[17] != 1
                || (d[7] != PlayerFrame.GROUND && d[7] != PlayerFrame.DUNGEON)
                || n <= 0 || n > commands.length / WORDS || d[19] <= 0 || d[19] > roots.length
                || stride < WIDTH || stride > 1024 || d[5] < HEIGHT || d[5] > 1024) return 0;
        int last = (n - 1) * WORDS;
        plane = f.commands[last + 1];
        if (f.commands[last] != 0 || plane < 0 || plane > d[5] - HEIGHT
                || f.commands[last + 2] != WIDTH || f.commands[last + 3] != HEIGHT) return 0;
        width = w;
        height = h;
        belowHud = d[7] == PlayerFrame.DUNGEON && d[44] > 0
                ? Math.min(h, Math.min(h, d[44]) + scale(12)) : 0;
        if (d[45] != 0 && d[45] != 1) return 0;
        if (d[45] == 1) {
            if (belowHud == 0 || stride < 2 * WIDTH) return 0;
            offsetX = WIDTH;
        }
        first = count = n - 1;
        boolean placed = d[41] == 1
                ? place(d, f.atlas, plane * stride, stride, false, f.moveOverlay)
                : f.moveOverlay && d[41] == 0 && activeLog(f, last, stride);
        if (placed) {
            System.arraycopy(f.commands, 0, commands, 0, last);
            return count;
        }
        clear();
        return 0;
    }

    // Floating battle effects can share the last plane with the journal,
    // preventing the normal whole-window split. Keep the entire upper strip
    // at its original transform. Reject any other ink in the bottom strip.
    private boolean activeLog(PlayerFrame f, int last, int stride) {
        int[] d = f.data, q = f.commands;
        if (d[7] != PlayerFrame.DUNGEON || d[45] != 0 || belowHud == 0) return false;
        int alert = -1;
        for (int i = 0; i < d[19]; i++) {
            int p = PlayerFrame.HEADER + i * PlayerFrame.WINDOW;
            if (d[p + 32] == 1) continue;
            if (alert != -1 || d[p + 32] != 0 || d[p + 2] != ALERT
                    || !rect(d, p, 8, 128, 240, 56) || d[p + 16] != -1) return false;
            alert = p;
        }
        int s = q[last + 8] / WIDTH;
        if (alert == -1 || s < 1 || s > width / WIDTH || q[last + 8] != WIDTH * s
                || q[last + 9] != HEIGHT * s || q[last + 4] != q[last + 6]
                || q[last + 5] != q[last + 7]) return false;
        mark(0, 0, WIDTH, 128);
        mark(8, 128, 240, 56);
        return coverage(f.atlas, plane * stride, stride, true)
                && add(0, 0, WIDTH, 128, q[last + 6], q[last + 7], s)
                && battleLog();
    }

    /** Window-only commands, relative to a 256x192 texture. A relief overlay
     * can be isolated even when the ordinary 2D layers could not be separated. */
    int composeRelief(int[] d, int[] pixels, int offset, int w, int h) {
        return composeRelief(d, pixels, offset, w, h, false);
    }

    int composeRelief(int[] d, int[] pixels, int offset, int w, int h, boolean diamond) {
        clear();
        if (pixels == null || offset < 0 || offset > pixels.length - WIDTH * HEIGHT
                || w < WIDTH || h < HEIGHT || w > 16384 || h > 16384) return 0;
        width = w;
        height = h;
        plane = 0;
        // A uniform transition has no interactive area. Sample one texel
        // over the entire output, without changing ordinary overlay geometry.
        if (d != null && d.length >= PlayerFrame.HEADER && d[0] == PlayerFrame.VERSION
                && d[7] == PlayerFrame.GROUND && uniformFade(pixels, offset)) {
            int side = Math.max(w, h);
            commands[0] = commands[1] = 0;
            commands[2] = commands[3] = 1;
            commands[4] = commands[5] = commands[6] = commands[7] = 0;
            commands[8] = commands[9] = side;
            return 1;
        }
        if (d != null && d.length >= PlayerFrame.HEADER && d[0] == PlayerFrame.VERSION
                && PlayerFrame.supportsRelief(d[7]) && d[17] == 1 && d[19] > 0 && d[19] <= roots.length
                && d.length >= PlayerFrame.HEADER + d[19] * PlayerFrame.WINDOW) {
            // Same physical HUD as the lens pass, including top padding on a narrow panel.
            int k = Math.min(w / 16, h / 9);
            belowHud = d[7] == PlayerFrame.DUNGEON && d[44] > 0
                    ? (h - 9 * k + 1) / 2 + (67 * k + 119) / 120 + scale(12) : 0;
            if (place(d, pixels, offset, WIDTH, true, diamond)) return count;
            clear();
        }
        // Keep every pixel, including effects outside known window bounds.
        Arrays.fill(opaque, -1L);
        coverage(pixels, offset, WIDTH, true);
        int s = Math.min(scale(5), Math.min(w / WIDTH, h / HEIGHT));
        add(0, 0, WIDTH, HEIGHT, (w - WIDTH * s) / 2, (h - HEIGHT * s) / 2, s);
        return count;
    }

    private static boolean uniformFade(int[] pixels, int offset) {
        int color = pixels[offset], rgb = color & 0xffffff;
        if ((color >>> 24) == 0 || (rgb != 0 && rgb != 0xffffff)) return false;
        for (int i = 1; i < PlayerFrame.PANEL; i++) {
            if (pixels[offset + i] != color) return false;
        }
        return true;
    }

    private boolean place(int[] d, int[] pixels, int offset, int stride, boolean straight,
                          boolean diamond) {
        int menu = -1, bag = -1, area = -1, rank = -1, detail = -1;
        boolean dialogue = false, moves = false;
        for (int i = 0; i < d[19]; i++) {
            int p = PlayerFrame.HEADER + i * PlayerFrame.WINDOW;
            if (d[p + 32] == 1) continue; // B is independently presented.
            if (d[p + 32] != 0 || !valid(d, p)) return false;
            // The first eight rows on the right are reserved for the live HUD.
            if (offsetX != 0 && d[p + 5] < 8) return false;
            if (d[p + 16] != -1) {
                // Embedded badges already occupy their own pixels in the parent.
                if (!embedded(d, p)) return false;
                continue;
            }
            roots[windows++] = p;
            mark(d[p + 4], d[p + 5], d[p + 6], d[p + 7]);
            switch (d[p + 2]) {
                case MENU: menu = p; break;
                case BAG: bag = p; break;
                case AREA: area = p; break;
                case RANK: rank = p; break;
                case TEXT: detail = p; break;
                case DIALOGUE:
                case ALERT: dialogue = true; break;
                case 14: moves |= d[p + 33] == -2; break;
                default: break;
            }
        }
        if (windows == 0 || !coverage(pixels, offset, stride, straight)) return false;
        if (diamond && d[7] == PlayerFrame.DUNGEON && windows == 1
                && d[roots[0] + 2] == ALERT && rect(d, roots[0], 8, 128, 240, 56)
                && battleLog()) return true;
        if (bag >= 0) return inventory(d, pixels, offset, stride, bag, detail, menu);
        if (menu >= 0 && area >= 0 && rank >= 0 && windows == 3)
            return mainMenu(d, menu, area, rank);
        return group(d, dialogue && !moves);
    }

    // Only the passive combat log can coexist with the move diamond.
    // Retain every native pixel and its hit coordinates on the left.
    private boolean battleLog() {
        int s = Math.min(width / 480, scale(4));
        if (s == 0) return false;
        int x = Math.min(scale(24), Math.max(0, width/2 - 240*s + width / 80));
        int y = height - scale(42) - 56*s;
        return y >= belowHud && add(8, 128, 240, 56, x, y, s);
    }

    private static boolean valid(int[] d, int p) {
        int x = d[p + 4], y = d[p + 5], w = d[p + 6], h = d[p + 7];
        return w > 0 && h > 0 && x >= 0 && y >= 0 && x <= WIDTH - w && y <= HEIGHT - h;
    }

    private boolean embedded(int[] d, int p) {
        for (int i = 0; i < windows; i++) {
            int q = roots[i];
            if (d[q] == d[p + 16] && d[p + 4] >= d[q + 4] && d[p + 5] >= d[q + 5]
                    && d[p + 4] + d[p + 6] <= d[q + 4] + d[q + 6]
                    && d[p + 5] + d[p + 7] <= d[q + 5] + d[q + 7]) return true;
        }
        return false;
    }

    private void mark(int x, int y, int w, int h) {
        for (int i = x / 64; i <= (x + w - 1) / 64; i++) {
            int lo = Math.max(0, x - i * 64), hi = Math.min(64, x + w - i * 64);
            long bits = (-1L << lo) & (-1L >>> (64 - hi));
            for (int j = y; j < y + h; j++) opaque[4 * j + i] |= bits;
        }
    }

    // The mask initially covers window bounds. Refuse any stray pixel (HUD,
    // transition, foreign object), then keep alpha coverage only for touch.
    private boolean coverage(int[] atlas, int offset, int stride, boolean straight) {
        boolean ink = false;
        for (int y = 0; y < HEIGHT; y++) {
            int row = offset + y * stride;
            for (int i = 0; i < 4; i++) {
                long bits = 0;
                for (int b = 0; b < 64; b++) {
                    int alpha = atlas[row++] >>> 24;
                    if (alpha == 0) continue;
                    if (!straight && alpha != 255) return false;
                    bits |= 1L << b;
                }
                int at = 4 * y + i;
                if ((bits & ~opaque[at]) != 0) return false;
                opaque[at] = bits;
                ink |= bits != 0;
            }
        }
        return ink;
    }

    private static boolean rect(int[] d, int p, int x, int y, int w, int h) {
        return p >= 0 && d[p + 4] == x && d[p + 5] == y && d[p + 6] == w && d[p + 7] == h;
    }

    private int scale(int at1080) {
        return Math.max(1, (height * at1080 + 540) / 1080);
    }

    private boolean mainMenu(int[] d, int menu, int area, int rank) {
        if (!rect(d, menu, 8, 8, 72, 88) || !rect(d, area, 96, 24, 152, 32)
                || !rect(d, rank, 8, 128, 240, 56)) return false;
        int list = scale(6), place = scale(5), badge = scale(4);
        int span, rise;
        for (;;) {
            int gap = 4 * Math.min(list, badge);
            span = Math.max(72 * list + 152 * place + gap, 240 * badge);
            rise = Math.max(88 * list, 32 * place) + 56 * badge + gap;
            if (span <= width && rise <= height) break;
            list = Math.max(1, list - 1);
            place = Math.max(1, place - 1);
            badge = Math.max(1, badge - 1);
        }
        int x = Math.min((65 * width + 960) / 1920, (width - span) / 2);
        int y = Math.min(scale(46), (height - rise) / 2);
        return add(8, 8, 72, 88, x, y, list)
                && add(96, 24, 152, 32, width - x - 152 * place, y, place)
                && add(8, 128, 240, 56, width - x - 240 * badge, height - y - 56 * badge, badge);
    }

    private boolean inventory(int[] d, int[] pixels, int offset, int stride, int bag, int detail, int menu) {
        if (windows != (menu < 0 ? 2 : 3) || !rect(d, bag, 8, 8, 160, 152)
                || !rect(d, detail, 8, 152, 160, 32)
                || (menu >= 0 && !rect(d, menu, 168, 8, 80, 72))) return false;
        int start = offset + 8;
        // The two native frames share eight rows. Split them only when every
        // pixel belongs to one of the intact matching decorative borders.
        for (int j = 0; j < 8; j++) {
            int at = start + (152 + j) * stride;
            for (int i = at; i < at + 160; i++) {
                int value = pixels[i];
                if (value != pixels[i - 144 * stride] && value != pixels[i + 24 * stride])
                    return false;
            }
        }
        // Reserve room for the action menu even before opening it.
        int s = Math.min(scale(5), Math.min(width / 244, (height - belowHud) / 184));
        int x = Math.min((88 * width + 1280) / 2560, (width - 244 * s) / 2);
        if (s <= 0) return false;
        int y = Math.max(belowHud, Math.min(scale(55), (height - 184 * s) / 2));
        int cut = firstBlank(d, pixels, bag, stride, start);
        int foot = y + (cut - 8) * s;
        if (!add(8, 8, 160, cut - 8, x, y, s)
                || !add(8, 136, 160, 16, x, foot, s)
                || !add(8, 176, 160, 8, x, foot + 16 * s, s)) return false;
        nativeY[count - 1] = 152;
        if (!add(8, 8, 160, 8, x, foot + 24 * s, s)) return false;
        nativeY[count - 1] = 152;
        return add(8, 160, 160, 24, x, foot + 32 * s, s)
                && (menu < 0 || add(168, 8, 80, 72, x + 164 * s, y, s));
    }

    private static int firstBlank(int[] d, int[] pixels, int bag, int stride, int start) {
        int visible = d[bag + 23], capacity = d[bag + 24];
        if (d[bag + 25] != 0 || d[bag + 26] > capacity || visible < 0 || visible > capacity
                || capacity > 8 || d[bag + 19] < 32 || d[bag + 19] > 123
                || (visible != 0 && (d[bag + 20] != 16 || d[bag + 21] != 13 * 256))) return 136;
        // Never shorten a scroll bar, a line of text, or an active row. Some
        // contexts lack a row count. Measure only complete repeated blank rows.
        int ref = start + 135 * stride;
        int paper = pixels[ref + 8];
        if (paper >>> 24 != 255) return 136;
        for (int i = 9; i < 152; i++) if (pixels[ref + i] != paper) return 136;
        int end = Math.max(32 + 13 * Math.max(1, visible), d[bag + 19] + 13);
        int first = 135;
        outer: while (first > end) {
            int row = start + (first - 1) * stride;
            for (int i = 0; i < 160; i++) if (pixels[row + i] != pixels[ref + i]) break outer;
            first--;
        }
        return Math.min(136, 32 + 13 * ((first - 32 + 12) / 13));
    }

    // Keep related controls and portrait/dialogue pairs in one coordinate
    // system. Their native overlap, if any, has already been resolved.
    private boolean group(int[] d, boolean dialogue) {
        int left = WIDTH, top = HEIGHT, right = 0, bottom = 0;
        for (int i = 0; i < windows; i++) {
            int p = roots[i], kind = d[p + 2];
            if (kind < MENU || kind > 14 || kind == AREA || (kind == PORTRAIT && !dialogue))
                return false;
            left = Math.min(left, d[p + 4]);
            top = Math.min(top, d[p + 5]);
            right = Math.max(right, d[p + 4] + d[p + 6]);
            bottom = Math.max(bottom, d[p + 5] + d[p + 7]);
        }
        int w = right - left, h = bottom - top;
        int kind = d[roots[0] + 2];
        int preferred = !dialogue && (kind == MENU || kind == TEAM) && h <= 96 ? 6 : 5;
        int s = Math.min(scale(preferred), Math.min(width / w, (height - belowHud) / h));
        if (s <= 0) return false;
        int mx = Math.min((65 * width + 960) / 1920, (width - w * s) / 2);
        int my = Math.min(scale(46), (height - belowHud - h * s) / 2);
        int x = dialogue || kind == OPTIONS ? (width - w * s) / 2 : mx;
        int y = dialogue ? height - my - h * s : Math.max(belowHud, my);
        return add(left, top, w, h, x, y, s);
    }

    private boolean add(int x, int y, int w, int h, int left, int top, int s) {
        int dw = w * s, dh = h * s;
        if (count >= nativeY.length || left < 0 || top < 0 || left + dw > width
                || top + dh > height || s <= 0) return false;
        int p = count * WORDS;
        commands[p] = x + offsetX;
        commands[p + 1] = plane + y;
        commands[p + 2] = w;
        commands[p + 3] = h;
        commands[p + 4] = commands[p + 6] = left;
        commands[p + 5] = commands[p + 7] = top;
        commands[p + 8] = dw;
        commands[p + 9] = dh;
        nativeY[count++] = y;
        return true;
    }

    /** Native x | (y << 8), or -1 outside the last projected opaque pixels. */
    int hit(int x, int y) {
        for (int i = first; i < count; i++) {
            int p = i * WORDS;
            int dx = x - commands[p + 6], dy = y - commands[p + 7];
            if (dx < 0 || dy < 0 || dx >= commands[p + 8] || dy >= commands[p + 9]) continue;
            int s = commands[p + 8] / commands[p + 2];
            int u = commands[p] - offsetX + dx / s, v = commands[p + 1] - plane + dy / s;
            if ((opaque[4 * v + u / 64] & (1L << (u & 63))) == 0) return -1;
            return u | ((nativeY[i] + dy / s) << 8);
        }
        return -1;
    }
}
