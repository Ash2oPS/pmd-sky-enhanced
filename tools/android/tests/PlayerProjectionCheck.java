package org.skyfoundation.player;

import java.util.Arrays;

/** Host-only synthetic checks. No Android, renderer, game files or screenshots. */
public final class PlayerProjectionCheck {
    private static final int PLANE = 31, STRIDE = 352, PREFIX = 2;
    private static final int[][] SIZES = {
        {256,192}, {390,820}, {853,480}, {1280,720}, {1392,1080}, {1920,1080},
        {2560,1080}, {3840,2160}, {5120,2160}, {7680,2160}
    };
    private final PlayerFrame f = new PlayerFrame();
    private final PlayerProjection view = new PlayerProjection();

    private static void check(boolean ok) {
        if (!ok) throw new AssertionError("Projection invariant failed");
    }

    private void reset() {
        f.moveOverlay = false;
        Arrays.fill(f.data, 0);
        Arrays.fill(f.atlas, 0, STRIDE * (PLANE + 192), 0);
        Arrays.fill(f.commands, 0);
        f.data[0] = PlayerFrame.VERSION;
        f.data[17] = f.data[41] = 1;
        f.data[4] = STRIDE;
        f.data[5] = PLANE + 192;
        f.data[6] = PREFIX + 1;
        f.data[7] = PlayerFrame.GROUND;
        for (int i = 0; i < PREFIX * 10; i++) f.commands[i] = 13 * i;
        f.commands[PREFIX * 10 + 1] = PLANE;
        f.commands[PREFIX * 10 + 2] = 256;
        f.commands[PREFIX * 10 + 3] = 192;
    }

    private static int pixel(int x, int y) { return (y + PLANE) * STRIDE + x; }
    private static int point(int x, int y) { return x | (y << 8); }

    private int window(int kind, int x, int y, int w, int h) {
        int i = f.data[19]++;
        int p = PlayerFrame.HEADER + i * PlayerFrame.WINDOW;
        f.data[p] = i;
        f.data[p + 2] = kind;
        f.data[p + 4] = x;
        f.data[p + 5] = y;
        f.data[p + 6] = w;
        f.data[p + 7] = h;
        f.data[p + 16] = -1;
        for (int v = y; v < y + h; v++) {
            for (int u = x; u < x + w; u++) f.atlas[pixel(u, v)] = 0xff000000 | point(u, v);
        }
        return p;
    }

    private void compose(int w, int h, int pieces) {
        f.width = w;
        f.height = h;
        int n = view.compose(f, w, h);
        check(n == PREFIX + pieces);
        int[] a = view.commands;
        for (int i = 0; i < PREFIX * 10; i++) check(a[i] == 13 * i);
        for (int i = PREFIX * 10; i < n * 10; i += 10) {
            int x = a[i + 6], y = a[i + 7], dw = a[i + 8], dh = a[i + 9];
            check(x == a[i + 4] && y == a[i + 5]);
            check(x >= 0 && y >= 0 && x + dw <= w && y + dh <= h);
            check(a[i] >= 0 && a[i + 1] >= PLANE && a[i] + a[i + 2] <= 256
                    && a[i + 1] + a[i + 3] <= PLANE + 192);
            check(dw > 0 && dh > 0 && dw % a[i + 2] == 0 && dw * a[i + 3] == dh * a[i + 2]);
            for (int j = PREFIX * 10; j < i; j += 10) {
                check(x + dw <= a[j + 6] || y + dh <= a[j + 7]
                        || x >= a[j + 6] + a[j + 8] || y >= a[j + 7] + a[j + 9]);
            }
            int s = dw / a[i + 2], piece = i / 10 - PREFIX;
            boolean shared = pieces >= 5 && (piece == 2 || piece == 3);
            for (int v = 0; v < a[i + 3]; v++) {
                for (int u = 0; u < a[i + 2]; u++) {
                    int source = a[i] + u, row = a[i + 1] + v - PLANE;
                    int expected = (f.atlas[pixel(source, row)] >>> 24) == 0
                            ? -1 : point(source, shared ? 152 + v : row);
                    check(view.hit(x + u * s, y + v * s) == expected);
                    check(view.hit(x + (u + 1) * s - 1, y + (v + 1) * s - 1) == expected);
                }
            }
        }
    }

    private void destination(int piece, int x, int y, int w, int h) {
        int i = (PREFIX + piece) * 10;
        int[] a = view.commands;
        check(a[i + 6] == x && a[i + 7] == y && a[i + 8] == w && a[i + 9] == h);
    }

    private void mainMenu() {
        reset();
        window(1, 8, 8, 72, 88);
        window(11, 96, 24, 152, 32);
        int parent = window(15, 8, 128, 240, 56);
        f.data[window(10, 24, 144, 32, 32) + 16] = f.data[parent];
        f.data[window(12, 8, 8, 32, 32) + 32] = 1;
        f.atlas[pixel(8, 8)] = 0;
        for (int[] size : SIZES) compose(size[0], size[1], 3);
        compose(1920, 1080, 3);
        destination(0, 65, 46, 432, 528);
        destination(1, 1095, 46, 760, 160);
        destination(2, 895, 810, 960, 224);
        check(view.hit(65, 46) == -1 && view.hit(70, 51) == -1);
        check(view.hit(71, 46) == point(9, 8));
        check(view.hit(496, 573) == point(79, 95) && view.hit(497, 573) == -1);
        check(view.hit(895 + 16 * 4, 810 + 16 * 4) == point(24, 144));
        check(view.hit(1854, 1033) == point(247, 183));
        // The producer can immediately recycle its slot.
        Arrays.fill(f.data, 0);
        Arrays.fill(f.commands, 0);
        Arrays.fill(f.atlas, 0);
        check(view.hit(496, 573) == point(79, 95));
        view.clear();
        check(view.hit(496, 573) == -1);
    }

    private int bag(boolean paged, boolean actions) {
        reset();
        int p = window(5, 8, 8, 160, 152);
        window(10, 8, 152, 160, 32);
        f.data[p + 17] = actions ? 2 : 1;
        f.data[p + 19] = 45;
        if (actions) {
            int q = window(1, 168, 8, 80, 72);
            f.data[q + 17] = 1;
        }
        for (int y = 152; y < 160; y++) {
            for (int x = 8; x < 168; x++) {
                f.atlas[pixel(x, y)] = f.atlas[pixel(x, (x & 1) == 0 ? y - 144 : y + 24)];
            }
        }
        for (int y = 56; y < 136; y++) Arrays.fill(f.atlas, pixel(8, y), pixel(168, y), 0xff555555);
        if (paged) {
            f.data[p + 20] = 16;
            f.data[p + 21] = 13 * 256;
            f.data[p + 23] = f.data[p + 24] = 8;
            f.data[p + 25] = 1;
            f.data[p + 26] = 24;
        }
        return p;
    }

    private void inventory() {
        for (boolean paged : new boolean[]{false, true}) {
            int cut = paged ? 136 : 58;
            for (boolean actions : new boolean[]{false, true}) {
                bag(paged, actions);
                for (int[] size : SIZES) {
                    compose(size[0], size[1], actions ? 6 : 5);
                    int p = PREFIX * 10;
                    int x = view.commands[p + 6], y = view.commands[p + 7];
                    int s = view.commands[p + 8] / 160;
                    destination(0, x, y, 160 * s, (cut - 8) * s);
                    destination(1, x, y + (cut - 8) * s, 160 * s, 16 * s);
                    destination(3, x, y + (cut + 16) * s, 160 * s, 8 * s);
                    check(view.hit(x + s, y + (cut - 8) * s) == point(9, 136));
                    check(view.hit(x + 10 * s, y + (cut + 24) * s) == point(18, 160));
                    if (actions) {
                        destination(5, x + 164 * s, y, 80 * s, 72 * s);
                        check(view.hit(x + 163 * s, y) == -1);
                        check(view.hit(x + 164 * s, y) == point(168, 8));
                    }
                    if (size[0] == 2560) check(x == 88 && y == 55 && s == 5);
                    if (size[0] == 5120) check(x == 176 && y == 110 && s == 10);
                }
            }
        }
        bag(false, true);
        // Unexplained marks at the end of the body must not disappear.
        f.atlas[pixel(151, 134)] ^= 7;
        compose(2560, 1080, 6);
        destination(0, 88, 55, 800, 640);
        f.atlas[pixel(41, 154)] = 0xffabcdef;
        check(view.compose(f, f.width, f.height) == 0 && view.hit(88, 55) == -1);
    }

    private void groups() {
        for (int[] spec : new int[][]{{1,144,80}, {1,72,96}, {4,216,176}, {6,144,80}}) {
            reset();
            window(spec[0], 8, 8, spec[1], spec[2]);
            for (int[] size : SIZES) compose(size[0], size[1], 1);
        }
        reset();
        window(9, 8, 24, 56, 56);
        window(8, 8, 128, 240, 56);
        for (int[] size : SIZES) compose(size[0], size[1], 1);
        compose(1920, 1080, 1);
        destination(0, 360, 234, 1200, 800);
        check(view.hit(360, 234) == point(8, 24));
        check(view.hit(360, 624) == -1);
        check(view.hit(1559, 1033) == point(247, 183));
    }

    private void rejection() {
        bag(false, true);
        compose(1920, 1080, 6);
        for (int i : new int[]{0, 4, 5, 6, 7, 17, 19, 41}) {
            int old = f.data[i];
            f.data[i] = 0;
            check(view.compose(f, f.width, f.height) == 0);
            f.data[i] = old;
        }
        f.data[7] = Integer.MAX_VALUE;
        check(view.compose(f, f.width, f.height) == 0);
        f.data[7] = PlayerFrame.DUNGEON;
        compose(1920, 1080, 6);
        check(view.compose(f, 1921, 1080) == 0);
        f.atlas[pixel(255, 191)] = 0xffffffff;
        check(view.compose(f, 1920, 1080) == 0);
        f.atlas[pixel(255, 191)] = 0;
        f.atlas[pixel(10, 12)] = 0x7fabcdef;
        check(view.compose(f, 1920, 1080) == 0);
        bag(false, true);
        f.data[6] = 256;
        System.arraycopy(f.commands, PREFIX * 10, f.commands, 2550, 10);
        check(view.compose(f, 1920, 1080) == 0 && view.hit(66, 55) == -1);
        f.commands[2551] = Integer.MAX_VALUE;
        check(view.compose(f, 1920, 1080) == 0);
    }

    private void moves() {
        for (int[] size : SIZES) {
            for (int rows = 4; rows <= 6; rows++) {
                reset();
                f.data[7] = PlayerFrame.DUNGEON;
                f.data[44] = Math.max(8, size[1] / 16);
                window(8, 8, 120, 240, 48);
                int p = window(14, 8, 8, 160, 112);
                f.data[p + 33] = -2;
                if (rows > 4) window(1, 168, 8, 80, rows * 16 + 8);
                compose(size[0], size[1], 1);
                int q = PREFIX * 10;
                check(view.commands[q + 7] >= f.data[44]);
                int s = view.commands[q + 8] / 240;
                check(view.hit(view.commands[q+6] + 8*s, view.commands[q+7] + 28*s)
                        == point(16, 36));
            }
        }
    }

    private void translucent() {
        for (int[] size : SIZES) {
            reset();
            int p = window(13, 8, 128, 240, 56);
            f.width = size[0];
            f.height = size[1];
            f.data[7] = PlayerFrame.DUNGEON;
            f.data[44] = 15;
            f.data[45] = 1;
            check(view.compose(f, f.width, f.height) == 0); // No second plane.
            int stride = f.data[4] = 512;
            for (int v = 191; v >= 0; v--) {
                int row = (PLANE + v) * stride;
                System.arraycopy(f.atlas, pixel(0, v), f.atlas, row, 256);
                for (int u = 0; u < 256; u++) {
                    int original = f.atlas[row + u];
                    f.atlas[row + 256 + u] = original == 0 ? 0 : 0x9f001234;
                }
            }
            f.atlas[(PLANE + 129) * stride + 9] = 0;
            f.atlas[(PLANE + 129) * stride + 265] = 0;
            check(view.compose(f, f.width, f.height) == PREFIX + 1);
            int i = PREFIX * 10;
            int x = view.commands[i + 6], y = view.commands[i + 7];
            int s = view.commands[i + 8] / 240;
            check(view.commands[i] == 264 && view.commands[i + 1] == PLANE + 128);
            check(view.hit(x + s, y + s) == -1);
            check(view.hit(x + 2 * s, y + 3 * s) == point(10, 131));
            check(view.hit(x + s * 240 - 1, y + s * 56 - 1) == point(247, 183));
            f.data[45] = 0;
            check(view.compose(f, f.width, f.height) == PREFIX + 1);
            check(view.commands[i] == 8 && view.hit(x, y) == point(8, 128));
            f.data[45] = 1;
            f.data[p + 5] = 0;
            check(view.compose(f, f.width, f.height) == 0 && view.hit(x, y) == -1);
        }
    }

    private void groundFade() {
        reset();
        int[] pixels = new int[PlayerFrame.PANEL + 11];
        for (int[] size : SIZES) {
            int w = size[0], h = size[1];
            for (int color : new int[]{0xff000000, 0x87000000, 0x48ffffff}) {
                Arrays.fill(pixels, color);
                check(view.composeRelief(f.data, pixels, 11, w, h) == 1);
                int[] q = view.commands;
                check(q[6] <= 0 && q[7] <= 0 && q[6] + q[8] >= w && q[7] + q[9] >= h);
                check(view.hit(0, 0) == -1 && view.hit(w / 2, h / 2) == -1);
                pixels[pixels.length - 1] ^= 1;
                check(view.composeRelief(f.data, pixels, 11, w, h) == 1);
                check(q[2] == 256 && q[3] == 192 && view.hit(w / 2, h / 2) != -1);
            }
        }
    }

    private void battleLog() {
        reset();
        int p = window(13, 8, 128, 240, 56);
        f.data[7] = PlayerFrame.DUNGEON;
        f.data[44] = 67;
        f.width = 1920;
        f.height = 1080;
        int at = PREFIX * 10;
        f.commands[at+4] = f.commands[at+6] = 320;
        f.commands[at+5] = f.commands[at+7] = 60;
        f.commands[at+8] = 1280;
        f.commands[at+9] = 960;
        check(view.compose(f, f.width, f.height) == PREFIX+1);
        int[] q = view.commands;
        check(q[at+6] == 360 && q[at+8] == 1200);
        f.moveOverlay = true;
        check(view.compose(f, f.width, f.height) == PREFIX+1);
        check(q[at+6]+q[at+8] <= 1000 && q[at+8] == 960);
        check(view.hit(q[at+6]+4, q[at+7]+8) == point(9,130));
        int[] pixels = new int[PlayerFrame.PANEL];
        for (int y=128;y<184;y++) Arrays.fill(pixels,y*256+8,y*256+248,0x99000427);
        check(view.composeRelief(f.data,pixels,0,1920,1080,true) == 1);
        check(q[6]+q[8] <= 1000 && q[8] == 960);
        check(view.hit(q[6]+4,q[7]+8) == point(9,130));
        // The unseparated 2D visible layer includes an effect near the party.
        f.data[41] = 0;
        f.atlas[pixel(86,70)] = 0xffffffff;
        check(view.compose(f,f.width,f.height) == PREFIX+2);
        check(q[at+6] == 320 && q[at+7] == 60 && q[at+8] == 1280);
        check(view.hit(320+5*86,60+5*70) == point(86,70));
        check(q[at+16]+q[at+18] <= 1000 && q[at+18] == 960);
        check(view.hit(q[at+16]+4,q[at+17]+8) == point(9,130));
        f.atlas[pixel(252,144)] = 0xffff0000;
        check(view.compose(f,f.width,f.height) == 0);
        f.atlas[pixel(252,144)] = 0;
        f.data[p+2] = 8; // A dialogue never moves.
        check(view.compose(f,f.width,f.height) == 0);
        f.data[p+2] = 13;
        f.moveOverlay = false;
        check(view.compose(f,f.width,f.height) == 0);
    }

    public static void main(String[] args) {
        PlayerProjectionCheck suite = new PlayerProjectionCheck();
        suite.mainMenu();
        suite.inventory();
        suite.groups();
        suite.moves();
        suite.translucent();
        suite.battleLog();
        suite.groundFade();
        suite.rejection();
        System.out.println("PASS sizes=" + SIZES.length + " bag_gap=4*s touch=isolated");
    }
}
