package org.skyfoundation.player;

import java.util.Arrays;

/** Pure JVM checks for the two map sources and the transient frame suffix. */
public final class PlayerDungeonCheck {
    private static final int W = PlayerMap.WIDTH, H = PlayerMap.HEIGHT;
    private static final int PANEL = PlayerFrame.PANEL, FACE = PlayerFrame.FACE;
    private static final int HEADER = PlayerFrame.HEADER, WINDOW = PlayerFrame.WINDOW;
    private static final int A_BLUE = 0xff0000ff, B_BLUE = 0xff0000e7;
    private static final int GOLD = 0xffffff73, CYAN = 0xff00e7e7, RED = 0xffe70000;
    private static final int YELLOW = 0xffe7e700, SENTINEL = 0xff346281;
    private static final int STRIDE = 512, PLANE = 40;

    private final PlayerFrame f = new PlayerFrame();
    private final PlayerMap map = new PlayerMap();
    private int rejected;

    private static void check(boolean ok, String reason) {
        if (!ok) throw new AssertionError(reason);
    }

    private static boolean empty(int[] values) {
        for (int value : values) if (value != 0) return false;
        return true;
    }

    private int pixel(int x, int y) {
        return map.pixels[y * W + x];
    }

    private static int a(int x, int y) {
        return 224 * y + x;
    }

    private static int b(int x, int y) {
        return 256 * y + 16 + x;
    }

    private void reset() {
        f.recycle();
        Arrays.fill(f.data, 0);
        Arrays.fill(f.map, 0);
        Arrays.fill(f.commands, 0);
        Arrays.fill(f.panels, 0);
        f.data[0] = PlayerFrame.VERSION;
        f.data[13] = 1;
        f.data[14] = f.data[15] = -1;
    }

    private void extents() {
        reset();
        for (int height : new int[] {Integer.MIN_VALUE, 161, H + 1, Integer.MAX_VALUE}) {
            try {
                map.update(f, false, height);
                throw new AssertionError("Invalid map height accepted");
            } catch (IllegalArgumentException expected) {
                check(empty(map.pixels), "Invalid height changed the image");
            }
        }
        check(map.update(f, false, H), "Initial empty image");
        int[] blank = map.pixels.clone();
        check(!map.update(f, false, H), "Unchanged image");
        for (int q : blank) check(q >>> 24 == 255, "Transparent backdrop");

        // A single pixel in the last cell must use the whole aligned 4x4 box.
        f.map[a(223, 127)] = SENTINEL;
        check(map.update(f, false, H), "Last cell missing");
        int count = 0;
        for (int y = 0; y < H; ++y) {
            for (int x = 0; x < W; ++x) {
                if (pixel(x, y) != SENTINEL) continue;
                check(x >= 542 && x < 556 && y >= 340 && y < 354, "Single cell origin");
                count++;
            }
        }
        check(count == 196, "Single cell scale");

        // Corner coverage forces the full 224x128 extent. These three sizes
        // exercise scale 1, the four-member panel and the two-member panel.
        for (int k = 0; k < 4; ++k)
            f.map[a((k & 1) * 223, (k >> 1) * 127)] = SENTINEL + k;
        for (int[] v : new int[][] {{162, 1, 416, 17}, {410, 2, 304, 77}, {652, 4, 80, 70}}) {
            check(map.update(f, false, v[0]), "Resize must redraw");
            for (int k = 0; k < 4; ++k) {
                int x = v[2] + (k & 1) * 223 * v[1];
                int y = v[3] + (k >> 1) * 127 * v[1];
                for (int j = 0; j < v[1]; ++j)
                    for (int i = 0; i < v[1]; ++i)
                        check(pixel(x + i, y + j) == SENTINEL + k, "Corner ink");
                check(pixel(x - 1, y) != SENTINEL + k && pixel(x + v[1], y) != SENTINEL + k,
                        "Nonuniform zoom");
            }
            check(!map.update(f, false, v[0]), "Unchanged crop");
        }
        f.data[13] = 0;
        check(map.update(f, false, H) && Arrays.equals(map.pixels, blank), "Stale A map");
        f.data[13] = 1;
        Arrays.fill(f.map, 0);
        f.map[0] = 0x00e70000;
        f.map[1] = 0x80e70000;
        f.map[2] = 0xfee70000;
        map.update(f, false, H);
        check(Arrays.equals(map.pixels, blank), "Hidden source RGB survived zero alpha");
        map.clear();
        check(empty(map.pixels), "Clear retained map pixels");
    }

    private void markers() {
        reset();
        map.update(f, false, H);
        int[] blank = map.pixels.clone();
        // Keep all four cells visible across the blink. Source A supplies
        // its leader separately, while B already includes the marker.
        for (int y = 12; y < 16; ++y) {
            for (int x = 4; x < 20; ++x) {
                f.map[a(x, y)] = A_BLUE;
                f.panels[b(x, y)] = B_BLUE;
            }
        }
        int[] symbols = {CYAN, RED, YELLOW};
        for (int i = 0; i < symbols.length; ++i) {
            f.map[a(4 * i + 4, 12)] = symbols[i];
            f.panels[b(4 * i + 4, 12)] = symbols[i];
        }
        f.data[14] = 18;
        f.data[15] = 14;
        check(map.update(f, false, H), "A marker missing");
        int[] on = map.pixels.clone();
        check(pixel(444, 326) == 0xffffffff && pixel(450, 327) == 0xff58f7ff, "Cyan marker");
        check(pixel(500, 326) == 0xfffff0ac && pixel(506, 328) == 0xffff455e, "Red marker");
        check(pixel(556, 326) == 0xffffff79, "Yellow marker");
        check(pixel(612, 326) == 0xffffffff && pixel(631, 326) == 0xffffeb44, "A leader");
        f.data[14] = f.data[15] = -1;
        check(map.update(f, false, H), "A blink was ignored");
        int[] off = map.pixels.clone();
        check(!Arrays.equals(on, off) && pixel(612, 326) != 0xffffffff, "A blink remained");
        for (int[] xy : new int[][] {{3, 14}, {20, 14}, {18, 11}, {18, 16},
                {Integer.MIN_VALUE, Integer.MAX_VALUE}}) {
            f.data[14] = xy[0];
            f.data[15] = xy[1];
            map.update(f, false, H);
            check(Arrays.equals(map.pixels, off), "Off-map A marker");
        }
        f.data[48] = 2;
        f.panels[b(19, 15)] = GOLD;
        check(map.update(f, true, H) && Arrays.equals(map.pixels, on), "B leader alignment");
        f.data[14] = 6;
        f.data[15] = 14;
        f.map[a(0, 0)] = GOLD;
        f.panels[b(-1, 0)] = f.panels[b(224, 0)] = f.panels[b(17, 128)] = GOLD;
        f.panels[PANEL + b(4, 12)] = GOLD;
        check(!map.update(f, true, H), "B included another map, panel or row");
        f.panels[b(19, 15)] = B_BLUE;
        check(map.update(f, true, H) && Arrays.equals(map.pixels, off), "B blink");
        f.panels[b(16, 12)] = RED;
        f.panels[b(19, 15)] = GOLD;
        check(map.update(f, true, H) && Arrays.equals(map.pixels, on), "Leader priority");
        f.data[48] = 1;
        check(map.update(f, true, H) && Arrays.equals(map.pixels, blank), "Stale B map");
        check(!map.update(f, true, H), "Disabled map invalidated by old pixels");
        f.data[48] = 2;
        check(map.update(f, true, H) && Arrays.equals(map.pixels, on), "B reactivation");

        Arrays.fill(f.panels, 0);
        int[] background = {0xff7b6b31, 0xff635229, 0xff948439, 0xff4a3918};
        for (int i = 0; i < background.length; ++i) f.panels[b(i, 0)] = background[i];
        check(map.update(f, true, H) && Arrays.equals(map.pixels, blank), "B paper leaked");
        map.clear();
    }


    // Two lower portraits at opposite edges, a true upper one, an overlapping
    // lower window and one in the reserved header strip. Final entry is text.
    private static final int[][] PLACES = {{8, 16}, {216, 152}, {0, 0}, {24, 24}, {130, 0}};

    private static int faceColor(int id, int k) {
        int alpha = k % 5 == 1 ? 0 : k % 5 == 2 ? 128 : k % 5 == 3 ? 254 : 255;
        return (alpha << 24) | ((id + 1) << 16) | k;
    }

    private void packet(boolean expanded, boolean split, boolean overlay) {
        reset();
        Arrays.fill(f.atlas, SENTINEL);
        Arrays.fill(f.panels, SENTINEL);
        int[] d = f.data;
        d[1] = 0x8123fedc;
        d[2] = 5;
        if (expanded) {
            d[4] = STRIDE;
            d[5] = PLANE + 192;
            d[6] = 2;
            d[7] = PlayerFrame.DUNGEON;
            f.commands[2] = STRIDE;
            f.commands[3] = PLANE;
            f.commands[11] = PLANE;
            f.commands[12] = 256;
            f.commands[13] = 192;
        }
        d[16] = 7;
        d[19] = PLACES.length + 1;
        d[41] = split ? 1 : 0;
        d[45] = overlay ? 1 : 0;
        d[48] = 2;
        int[] rows = {1, 3, 0, 2};
        int[] expressions = {0, 20, 3, 1};
        for (int i = 0; i < 4; ++i) {
            int p = 20 + i * 5;
            d[p] = 10 + i;
            d[p + 1] = i == 0 ? 1 : 0;
            d[p + 2] = 11;
            d[p + 3] = 17;
            d[p + 4] = 28;
            d[49 + i] = rows[i];
            d[54 + i] = expressions[i];
        }
        int end = HEADER + d[19] * WINDOW;
        for (int i = 0; i < PLACES.length; ++i) {
            int p = HEADER + i * WINDOW;
            d[p + 1] = d[p + 32] = i == 2 ? 1 : 0;
            d[p + 2] = 9;
            d[p + 4] = d[p + 8] = PLACES[i][0];
            d[p + 5] = d[p + 9] = PLACES[i][1];
            d[p + 6] = d[p + 7] = d[p + 10] = d[p + 11] = 40;
            d[p + 27] = end;
        }
        int text = HEADER + WINDOW * PLACES.length;
        d[text + 2] = 10;
        d[text + 27] = end;
        d[text + 28] = 2;
        end += 2 * PlayerFrame.GLYPH;
        d[42] = end;
        for (int i = 0; i < f.font.length; ++i) d[end++] = 1 + i % 255;
        d[53] = end;
        Arrays.fill(d, end, end + 4 * FACE, 0xff123456);
        end += 4 * FACE;
        d[58] = end;
        d[59] = 1;
        for (int i = 0; i < 288; ++i) d[end + i] = i % 27;
        end += PlayerFrame.DECOR;
        for (int i = 0; i < PLACES.length; ++i) {
            d[HEADER + WINDOW * i + 34] = end;
            for (int k = 0; k < FACE; ++k) d[end++] = faceColor(i, k);
        }
    }

    // Build an independent expected image from fixed locations. Only 2 of
    // the 5 synthetic alpha samples are opaque, including the last pixel.
    private static void paint(int[] pixels, int start, int stride, int id) {
        for (int k = 0; k < FACE; ++k) {
            if (k % 5 != 0 && k % 5 != 4) continue;
            pixels[start + k % 40 + (k / 40) * stride] = faceColor(id, k);
        }
    }

    private void publish() {
        f.finish(3, 7, 17, 1920, 1080);
    }

    private void portraits(boolean expanded, boolean split, boolean overlay) {
        packet(expanded, split, overlay);
        int[] panels = f.panels.clone(), atlas = f.atlas.clone(), data = f.data.clone();
        for (int i = 0; i < PLACES.length; ++i) {
            int x = PLACES[i][0], y = PLACES[i][1];
            paint(panels, (i == 2 ? 0 : PANEL) + 256 * y + x, 256, i);
            if (i == 2) continue;
            if (expanded) {
                paint(atlas, (PLANE + y) * STRIDE + x, STRIDE, i);
                if (overlay && i != 4) paint(atlas, (PLANE + y) * STRIDE + 256 + x, STRIDE, i);
            } else if (split) {
                paint(atlas, PANEL + y * 256 + x, 256, i);
            }
        }
        publish();
        check(f.epoch == 3 && f.serial == 7 && f.due == 0x58123fedcL + 17, "Frame stamp");
        PlayerLayout view = new PlayerLayout(1920, 1080, false);
        check(f.fits(view) == expanded && !f.fits(new PlayerLayout(1920, 1081, false)), "Resize");
        check(view.hit(view.left + 8 * 5, view.top + 16 * 5) == (16 << 8 | 8), "Portrait hit");
        check(Arrays.equals(f.panels, panels), "Panel side, overlap, bounds or alpha");
        check(Arrays.equals(f.atlas, atlas), "Atlas stride, planes, overlay or alpha");
        check(Arrays.equals(f.data, data), "Packet mutated");
        for (int i = 0; i < f.font.length; ++i) check(f.font[i] == 1 + i % 255, "Font copy");
        f.recycle();
        check(empty(f.font) && empty(f.data), "Stale frame suffix after recycling");
        f.data[0] = PlayerFrame.VERSION;
        publish();
        check(f.data[48] == 0 && f.data[53] == 0 && f.data[58] == 0, "Previous team persisted");
    }

    private void reject(int field, int bad) {
        int good = f.data[field];
        f.data[field] = bad;
        try {
            publish();
            throw new AssertionError("Invalid packet accepted at " + field + " value " + bad);
        } catch (IllegalStateException expected) {
            check(empty(f.font), "Font copied before suffix validation");
            ++rejected;
        } finally {
            f.data[field] = good;
        }
    }

    private void invalidPackets() {
        packet(true, true, true);
        int[] panels = f.panels.clone(), atlas = f.atlas.clone();
        int[] d = f.data;
        int p = HEADER + (PLACES.length - 1) * WINDOW;
        reject(0, -1);
        reject(4, 1025);
        reject(6, 257);
        reject(7, 0);
        reject(19, 21);
        reject(HEADER + 27, d[HEADER + 27] + 1);
        reject(p + WINDOW + 28, -1);
        reject(p + WINDOW + 28, 513);
        reject(42, d[42] - 1);
        reject(48, -1);
        reject(48, 3);
        reject(49, 4);
        reject(50, -2);
        reject(49, d[50]);
        reject(20, 0);
        reject(16, 0);
        reject(53, 0);
        reject(53, d[53] + 1);
        reject(54, -1);
        reject(57, 21);
        reject(58, d[58] - 1);
        reject(59, 0);
        reject(d[58], -1);
        reject(d[58] + 287, 27);
        reject(p + 1, 2);
        reject(p + 2, 10);
        reject(p + 32, 2);
        reject(p + 8, -1);
        reject(p + 8, 217);
        reject(p + 9, -1);
        reject(p + 9, 153);
        reject(p + 10, 39);
        reject(p + 11, 41);
        reject(p + 34, Integer.MAX_VALUE);
        reject(p + 34, d[p + 34] - 1);
        check(Arrays.equals(f.panels, panels) && Arrays.equals(f.atlas, atlas),
                "Partial portrait update on rejection");

        // A missing fourth member is valid when there is no corresponding row.
        d[48] = 1;
        d[50] = -1;
        d[35] = 0;
        publish();
        f.recycle();
        check(empty(f.font) && empty(f.data), "Sparse team suffix retained");

        // Every glyph record fits individually, but there is no room left
        // for even a contiguous font suffix.
        reset();
        d[19] = 20;
        int end = HEADER + d[19] * WINDOW;
        for (int i = 0; i < d[19]; ++i) {
            d[HEADER + i * WINDOW + 27] = end;
            d[HEADER + i * WINDOW + 28] = 512;
            end += 512 * PlayerFrame.GLYPH;
        }
        check(end <= d.length && end + f.font.length > d.length, "Capacity fixture");
        reject(42, end);
    }

    public static void main(String[] args) {
        PlayerDungeonCheck c = new PlayerDungeonCheck();
        c.extents();
        c.markers();
        c.portraits(true, true, true);
        c.portraits(true, true, false);
        c.portraits(false, true, false);
        c.portraits(false, false, false);
        c.invalidPackets();
        System.out.println("PlayerDungeonCheck OK. Map A/B, four portrait paths, "
                + c.rejected + " malformed packets rejected.");
    }
}
