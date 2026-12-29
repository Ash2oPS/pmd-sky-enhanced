package org.skyfoundation.player;

import java.util.Arrays;

/** Exercise the real publication, draw and touch path with a synthetic target on the JVM. */
public final class PlayerReliefCheck implements PlayerTarget {
    private static final int ONE = PlayerFrame.ONE;
    private static final long HALF = (PlayerClock.STEP + 1) / 2;
    private static final int HUD = 16 + 640 * 512;
    private static final int USED = 16 + 739 * 512 + 12;
    private static final int WITH_OVERLAY = USED + PlayerFrame.PANEL;
    private static final int[] COLUMNS = {8, 63, 64, 127, 128, 191, 192, 255};
    private static final IllegalStateException FAULT = new IllegalStateException("Injected upload failure");
    private static int hits;
    private int width, height, calls, passes, uploads, draws, phase, texture;
    private final int[] batch = new int[6 * PlayerFrame.WORDS];
    private int pieces;
    private boolean refuse, failUpload, fresh, blended;
    private float dx, dy, leanX, leanY;

    private static void check(boolean ok, String reason) {
        if (!ok) throw new AssertionError(reason);
    }

    @Override public void resize(int w, int h) {
        width = w;
        height = h;
    }

    @Override public boolean relief(int[] words, int used, int t, boolean update,
            int[] overlay, int n, PlayerCamera camera) {
        check(width > 0 && height > 0 && used == (n == 0 ? USED : WITH_OVERLAY) + words[2] * PlayerFrame.RELIEF_WORDS
                && words[0] == 0x524c4631 && (words[9] == 0) == (n == 0), "relief packet");
        calls++;
        fresh = update;
        if (refuse) return false;
        dx = camera.panX;
        dy = camera.panY;
        leanX = camera.leanX;
        leanY = camera.leanY;
        System.arraycopy(overlay, 0, batch, 0, n * PlayerFrame.WORDS);
        pieces = n;
        passes++;
        phase = t;
        return true;
    }

    @Override public void upload(int[] pixels, int w, int h) {
        if (failUpload) throw FAULT;
        check(w == 256 && (h == 192 || h == 384), "2D dimensions");
        texture = pixels[0];
        uploads++;
    }

    @Override public void draw(int[] commands, int count, int t, boolean composite) {
        check(count == 1 && uploads > 0, "missing 2D upload");
        draws++;
        phase = t;
        blended = composite;
    }

    private static void publish(PlayerFrame f, PlayerLayout view, int id, int role, boolean enabled) {
        f.recycle();
        check(f.reliefWords == 0, "stale relief after recycling");
        int[] d = f.data;
        d[0] = PlayerFrame.VERSION;
        d[4] = 256;
        d[5] = 192;
        d[6] = d[8] = d[60] = 1;
        d[7] = d[43] = role;
        d[9] = view.left;
        d[10] = view.top;
        d[11] = view.width;
        d[12] = view.height;
        int[] command = {0, 0, 256, 192, view.left, view.top, view.left, view.top, view.width, view.height};
        System.arraycopy(command, 0, f.commands, 0, command.length);
        f.atlas[0] = id;
        f.panels[0] = -id;
        f.finish(3, id, 0, view.surfaceWidth, view.surfaceHeight);
        f.continuous = true;
        if (!enabled) return;
        if (f.relief == null) f.relief = new int[PlayerFrame.RELIEF_CAPACITY];
        f.reliefWords = USED;
        f.relief[0] = 0x524c4631;
        f.relief[1] = 1;
        f.relief[5] = 12;
        f.relief[6] = -24;
        f.relief[7] = id;
        f.relief[8] = f.relief[9] = 0;
        for (int y = 0; y < 8; ++y) {
            for (int x : COLUMNS) f.relief[HUD + 512 * y + x] = 0x80000000;
            // Alternating gaps switch rows with each publication, outside the native ground.
            if ((y + id) % 2 == 0) f.relief[HUD + 512 * y + 8] = 0;
            f.relief[HUD + 512 * y + 194] = 0x7fffffff;
        }
    }

    private static void hit(PlayerBlitter b, int x, int y, int expected) {
        int actual = b.hit(x, y);
        if (actual != expected)
            throw new AssertionError("Touch at " + x + "," + y + " expected " + expected + " got " + actual);
        hits++;
    }

    // Project the center of a native ground pixel forwards, independently of the inverse in hit().
    private static void ground(PlayerBlitter b, PlayerLayout v, int x, int y, double remaining) {
        int k = Math.min(v.surfaceWidth / 16, v.surfaceHeight / 9);
        double u = x + .5 - 128 + 12 * remaining;
        double q = y + .5 - 92 - 24 * remaining;
        double w = 1 - .00135 * q * Math.sqrt(11) / 6;
        int px = (v.surfaceWidth - 16 * k) / 2 + (int)Math.floor(k * (160 + u / w) / 20);
        int py = v.surfaceHeight - 1 - (v.surfaceHeight - 9 * k) / 2
                - (int)Math.floor(k * (90 - q * 5 / (6 * w)) / 20);
        hit(b, px, py, x < 0 || x >= 256 || y < 0 || y >= 192 ? -1 : x | y << 8);
    }

    private static void hud(PlayerBlitter b, PlayerLayout v, int id) {
        int k = Math.min(v.surfaceWidth / 16, v.surfaceHeight / 9);
        int left = (v.surfaceWidth - 16 * k) / 2;
        int top = v.surfaceHeight - 9 * k - (v.surfaceHeight - 9 * k) / 2;
        for (int x : COLUMNS) {
            for (int y = 0; y < 8; ++y) {
                int px = left + (int)((32 + 5 * (x - 8 + .5)) * k / 120);
                int py = top + (int)((27 + 5 * (y + .5)) * k / 120);
                hit(b, px, py, x == 8 && (y + id) % 2 == 0 ? -1 : x | y << 8);
            }
        }
        hit(b, left - 1, top + 4 * k, -1);
        hit(b, left + 16 * k, top + 4 * k, -1);
        hit(b, left + 8 * k, top - 1, -1);
        hit(b, left + 8 * k, top + 9 * k, -1);
    }

    private static void geometry(int w, int h) {
        PlayerLayout v = new PlayerLayout(w, h, false);
        PlayerFrame f = new PlayerFrame();
        PlayerReliefCheck t = new PlayerReliefCheck();
        PlayerBlitter b = new PlayerBlitter(t);
        publish(f, v, 1, PlayerFrame.DUNGEON, true);
        check(b.draw(f, v, true, true, 0) == 1 && t.phase == ONE && t.fresh, "cold publication");
        check(t.width == w && t.height == h && t.passes == 1 && t.uploads == 0, "exclusive relief");
        for (int x : new int[]{-1, 0, 1, 41, 128, 197, 255, 256})
            for (int y : new int[]{-1, 0, 30, 92, 176, 191, 192}) ground(b, v, x, y, 0);
        hud(b, v, 1);
        publish(f, v, 2, PlayerFrame.DUNGEON, true);
        check(b.draw(f, v, true, true, 0) == 1 && t.phase == 0 && t.fresh, "next publication");
        if (w == 1920) ground(b, v, 116, 13, 1); // Transparent HUD texel at (194,7).
        ground(b, v, 61, 43, 1);
        check(b.draw(f, v, true, true, HALF) == 2 && !t.fresh && t.phase == ONE / 2, "half phase");
        check(b.draw(f, v, true, true, HALF - 1) == 0 && t.calls == 3, "stale sample");
        // A consumer may receive touch after the producer has overwritten the released packet.
        f.recycle();
        Arrays.fill(f.relief, 0);
        ground(b, v, 61, 43, .5);
        hud(b, v, 2);
        publish(f, v, 4, PlayerFrame.DUNGEON, true);
        f.paired = true;
        check(b.draw(f, v, true, true, 2 * HALF) == 1 && t.phase == ONE / 2 && t.fresh, "paired");
        check(t.passes == 4 && t.draws == 0, "relief submissions");
        t = new PlayerReliefCheck();
        b.replaceTarget(t);
        check(b.draw(f, v, true, true, HALF) == 1 && t.phase == ONE / 2 && t.fresh, "stale retry");
        check(b.draw(f, v, true, true, 4 * HALF) == 2 && t.phase == ONE && !t.fresh, "end phase");
        check(b.draw(f, v, true, true, 5 * HALF) == 0 && t.passes == 2 && t.draws == 0, "held");
        check(b.draw(f, v, true, false, 0) == 1 && t.fresh && t.phase == ONE, "smoothing off");
    }

    private static void minimap() {
        PlayerLayout v = new PlayerLayout(1920, 1080, false);
        PlayerFrame f = new PlayerFrame();
        PlayerBlitter b = new PlayerBlitter(new PlayerReliefCheck());
        publish(f, v, 1, PlayerFrame.DUNGEON, true);
        f.relief[8] = 1;
        int[] points = {0, 63, 64, 224 * 127 + 223};
        for (int p : points) {
            f.relief[16 + (320 + 128 + p / 224) * 512 + 224 + p % 224] |= 0xff000000;
        }
        check(b.draw(f, v, true, false, 0) == 1, "flat minimap");
        Arrays.fill(f.relief, 0);
        for (int p : points) {
            int x = p % 224, y = p / 224;
            hit(b, 362 + 5 * x, 102 + 5 * y, (8 + x) | ((8 + y) << 8));
        }
        publish(f, v, 2, PlayerFrame.DUNGEON, true);
        check(b.draw(f, v, true, false, 0) == 1, "map moved");
        check(b.hit(362, 102) != (8 | 8 << 8), "stale map ink");
    }

    private static void paintedViews() {
        PlayerLayout v = new PlayerLayout(1920, 1080, false);
        for (int kind = 1; kind <= 5; ++kind) {
            PlayerFrame f = new PlayerFrame();
            PlayerReliefCheck t = new PlayerReliefCheck();
            PlayerBlitter b = new PlayerBlitter(t);
            boolean ground = (kind & 1) != 0;
            int role = ground ? PlayerFrame.GROUND : PlayerFrame.DUNGEON;
            publish(f, v, kind, role, true);
            int[] d = f.relief;
            d[5] = d[6] = 0;
            d[12] = kind;
            int split = kind == 2 || kind == 3 ? 72 : 1;
            d[13] = split;
            d[14] = 552;
            d[15] = 576;
            check(f.finishRelief(USED), "valid painted view");
            check(b.draw(f, v, true, true, 0) == 1 && t.fresh && t.passes == 1, "painted view drawn");
            double u = .5 - (ground ? 16 : 0), q = .5 - (ground ? 20 : 0);
            double w = 1 - .00135 * q * Math.sqrt(11) / 6;
            hit(b, (int)((160 + u / w) * 6), 1079 - (int)((90 - 5 * q / (6 * w)) * 6), 128 | 92 << 8);
            f.data[7] = ground ? PlayerFrame.DUNGEON : PlayerFrame.GROUND;
            check(!f.finishRelief(USED), "wrong scene type");
            f.data[7] = role;
            d[13] = split + 2;
            check(!f.finishRelief(USED), "invalid split or summit");
            d[13] = split;
            d[14] = 551;
            check(!f.finishRelief(USED), "invalid painted width");
            d[14] = 552;
            d[3] = 297;
            check(!f.finishRelief(USED), "camera past last column");
            d[3] = 296;
            d[8] = 1;
            check(f.finishRelief(USED) == !ground, "map and second plane ownership");
            d[8] = 0;
            d[9] = 2;
            d[USED + 8 * 256 + 8] = 0xff000000;
            f.serial++;
            check(f.finishRelief(WITH_OVERLAY) && b.draw(f, v, true, true, 0) == 1
                    && t.passes == 2 && t.pieces == 1 && t.draws == 0, "menu on painted view");
            hit(b, 960, 540, -1);
        }
    }

    private static void routes() {
        PlayerLayout v = new PlayerLayout(1920, 1080, false);
        PlayerFrame f = new PlayerFrame();
        PlayerReliefCheck t = new PlayerReliefCheck();
        PlayerBlitter b = new PlayerBlitter(t);
        publish(f, v, 1, PlayerFrame.DUNGEON, true);
        t.refuse = true;
        check(b.draw(f, v, true, true, 0) == 1 && t.calls == 1 && t.draws == 1
                && t.blended && t.texture == 1 && t.passes == 0, "initial refusal");
        hit(b, v.left, v.top, 0);
        t.refuse = false;
        publish(f, v, 2, PlayerFrame.DUNGEON, true);
        check(b.draw(f, v, true, true, 0) == 1 && t.fresh && t.passes == 1, "activation");
        check(b.draw(f, v, false, true, 0) == 1 && t.calls == 2 && t.texture == -2, "native");
        hit(b, v.left, v.top, -1);
        check(b.draw(f, v, true, true, 0) == 1 && t.fresh && t.passes == 2, "restore");
        publish(f, v, 3, PlayerFrame.DUNGEON, false);
        check(b.draw(f, v, true, true, 0) == 1 && t.calls == 3 && t.texture == 3, "disabled");
        hit(b, v.left, v.top, 0);
        publish(f, v, 4, PlayerFrame.GROUND, true);
        check(b.draw(f, v, true, true, 0) == 1 && t.calls == 3 && t.texture == 4, "ground");
        publish(f, v, 5, PlayerFrame.DUNGEON, true);
        PlayerLayout changed = new PlayerLayout(1921, 1081, false);
        check(b.draw(f, changed, true, true, 0) == 1 && t.calls == 3 && t.texture == -5, "resize");
    }

    private static int window(PlayerFrame f, int i, int kind, int x, int y, int w, int h) {
        int[] d = f.data;
        int p = PlayerFrame.HEADER + i * PlayerFrame.WINDOW;
        d[p] = i;
        d[p + 2] = kind;
        d[p + 4] = x;
        d[p + 5] = y;
        d[p + 6] = w;
        d[p + 7] = h;
        d[p + 16] = -1;
        d[p + 27] = PlayerFrame.HEADER + d[19] * PlayerFrame.WINDOW;
        return p;
    }

    private static void overlays() {
        PlayerLayout v = new PlayerLayout(1920, 1080, false);
        PlayerFrame f = new PlayerFrame();
        PlayerReliefCheck t = new PlayerReliefCheck();
        PlayerBlitter b = new PlayerBlitter(t);
        publish(f, v, 1, PlayerFrame.DUNGEON, true);
        f.data[17] = f.data[19] = 1;
        f.data[44] = 67;
        window(f, 0, 1, 8, 8, 72, 88);
        f.finish(3, 1, 0, 1920, 1080);
        f.relief[9] = 2;
        f.relief[USED + 8 * 256 + 8] = 0x01000000;
        check(!f.finishRelief(-1) && f.reliefWords == 0, "transient transfer failure");
        check(!f.finishRelief(WITH_OVERLAY - 1) && !f.finishRelief(WITH_OVERLAY + 1), "overlay size");
        check(f.finishRelief(WITH_OVERLAY), "recovered overlay");
        check(b.draw(f, v, true, true, 0) == 1 && t.pieces == 1 && t.draws == 0
                && t.batch[0] == 8 && t.batch[1] == 8 && t.batch[2] == 72
                && t.batch[6] == 65 && t.batch[7] == 79 && t.batch[8] == 432, "independent window");
        hit(b, 65, 79, 8 | 8 << 8);
        hit(b, 71, 79, -1);
        hit(b, 960, 540, -1);

        // One stray effect forces the whole overlay to keep its native arrangement.
        f.relief[USED] = 0x7f000000;
        f.relief[9] = 1;
        f.serial++;
        f.continuous = true;
        check(b.draw(f, v, true, true, 0) == 1 && t.batch[0] == 0 && t.batch[2] == 256
                && t.batch[6] == 320 && t.batch[7] == 60 && t.batch[8] == 1280, "uncut effect");
        hit(b, 320, 60, 0);
        ground(b, v, 128, 92, 1);
        check(b.draw(f, v, true, true, HALF) == 2 && !t.fresh && t.pieces == 1, "overlay reuse");
        ground(b, v, 128, 92, .5);
        t.refuse = t.failUpload = true;
        try {
            b.draw(f, v, true, true, 2 * HALF);
            throw new AssertionError("overlay fallback upload should fail");
        } catch (IllegalStateException failure) {
            check(failure == FAULT, "overlay retry");
        }
        hit(b, 320, 60, 0);
        ground(b, v, 128, 92, .5);
        t.failUpload = false;
        check(b.draw(f, v, true, true, 2 * HALF) == 2 && t.draws == 1 && t.texture == 1, "2D retry");
        hit(b, v.left, v.top, 0);

        publish(f, v, 3, PlayerFrame.DUNGEON, true);
        t.refuse = false;
        f.data[17] = 1;
        f.data[19] = 3;
        window(f, 0, 8, 8, 128, 240, 56);
        for (int i = 0; i < 2; ++i) {
            int p = window(f, i + 1, 9, 16 + 64 * i, 80, 40, 40);
            f.data[p + 1] = f.data[p + 32] = i;
            f.data[p + 8] = f.data[p + 4];
            f.data[p + 9] = 80;
            f.data[p + 10] = f.data[p + 11] = 40;
            int src = f.data[p + 27] + i * PlayerFrame.FACE;
            f.data[p + 34] = src;
            f.data[src] = 0xffaabbcc;
        }
        f.finish(3, 3, 0, 1920, 1080);
        Arrays.fill(f.relief, USED, WITH_OVERLAY, 0);
        f.relief[9] = 2;
        f.relief[USED + 128 * 256 + 8] = 0x40000000;
        check(f.finishRelief(WITH_OVERLAY) && f.relief[USED + 80 * 256 + 16] == 0xffaabbcc
                && f.relief[USED + 80 * 256 + 80] == 0, "only A contributes a portrait");
        check(b.draw(f, v, true, true, 0) == 1 && t.pieces == 1 && t.batch[6] == 360
                && t.batch[7] == 514 && t.batch[8] == 1200, "grouped dialogue");
        f.recycle();
        Arrays.fill(f.relief, 0);
        hit(b, 400, 514, 16 | 80 << 8);
        hit(b, 360, 754, 8 | 128 << 8);
        hit(b, 960, 540, -1);
    }

    private static void bounds() {
        PlayerFrame f = new PlayerFrame();
        PlayerProjection p = new PlayerProjection();
        f.relief = new int[PlayerFrame.RELIEF_CAPACITY];
        f.relief[0] = 0x524c4631;
        f.relief[1] = 32768 - 42;
        f.relief[2] = 42;
        f.relief[7] = 1;
        f.relief[9] = 2;
        check(PlayerFrame.validRelief(f.relief, f.relief.length), "maximum packet");
        f.relief[9] = 3;
        check(!PlayerFrame.validRelief(f.relief, f.relief.length), "unknown overlay type");
        f.relief[9] = 0;
        check(!PlayerFrame.validRelief(f.relief, f.relief.length), "unexpected suffix");
        int[] plane = new int[PlayerFrame.PANEL];
        plane[plane.length - 1] = 0x01000000;
        check(p.composeRelief(f.data, plane, 0, 1537, 1024) == 1
                && p.commands[6] == 128 && p.commands[7] == 32 && p.commands[8] == 1280
                && p.hit(1407, 991) == (255 | 191 << 8) && p.hit(1408, 991) == -1, "centered overlay");
        check(p.composeRelief(f.data, plane, 1, 1537, 1024) == 0 && p.hit(1407, 991) == -1, "short plane");
    }

    private static void recover(boolean interrupt) {
        PlayerLayout v = new PlayerLayout(1920, 1080, false);
        PlayerFrame f = new PlayerFrame();
        PlayerReliefCheck t = new PlayerReliefCheck();
        PlayerBlitter b = new PlayerBlitter(t);
        publish(f, v, 1, PlayerFrame.DUNGEON, false);
        check(b.draw(f, v, true, true, 0) == 1 && t.texture == 1, "prime stale texture");
        publish(f, v, 2, PlayerFrame.DUNGEON, true);
        check(b.draw(f, v, true, true, 0) == 1 && t.phase == 0 && t.passes == 1, "start relief");
        t.refuse = true;
        if (interrupt) {
            t.failUpload = true;
            try {
                b.draw(f, v, true, true, HALF);
                throw new AssertionError("missing upload failure");
            } catch (IllegalStateException failure) {
                check(failure == FAULT && !t.fresh && t.draws == 1, "interrupted fallback");
            }
            ground(b, v, 61, 43, 1);
            t = new PlayerReliefCheck();
            t.refuse = true;
            b.replaceTarget(t);
        }
        int before = t.uploads, drawn = t.draws;
        check(b.draw(f, v, true, true, HALF) == 2 && t.fresh == interrupt
                && t.phase == ONE / 2 && t.texture == 2 && t.blended, "late refusal");
        hit(b, v.left, v.top, 0);
        check(b.draw(f, v, true, true, HALF) == 0, "duplicate fallback");
        int attempts = t.calls;
        t.refuse = false;
        check(b.draw(f, v, true, true, 2 * HALF) == 2 && t.phase == ONE
                && t.calls == attempts && t.uploads == before + 1 && t.draws == drawn + 2, "reuse correct texture");
        publish(f, v, 3, PlayerFrame.DUNGEON, true);
        check(b.draw(f, v, true, true, 0) == 1 && t.calls == attempts + 1 && t.fresh, "retry next frame");
    }

    private static void independentMotion() {
        PlayerLayout view = new PlayerLayout(1920, 1080, false);
        PlayerFrame f = new PlayerFrame();
        PlayerReliefCheck t = new PlayerReliefCheck();
        PlayerBlitter b = new PlayerBlitter(t);
        publish(f, view, 1, PlayerFrame.DUNGEON, true);
        check(b.draw(f, view, true, true, 0) == 1, "first relief publication");
        publish(f, view, 2, PlayerFrame.DUNGEON, true);
        f.data[8] = 0;
        f.relief[5] = f.relief[6] = 0;
        int n = USED + 2 * PlayerFrame.RELIEF_WORDS;
        f.relief[2] = 2;
        int end = n - PlayerFrame.RELIEF_WORDS;
        f.relief[end + 2] = Float.floatToRawIntBits(-0.0f);
        check(f.finishRelief(n) && !f.interpolates(), "negative zero is still");
        f.relief[end + 3] = Float.floatToRawIntBits(2.0f);
        check(f.finishRelief(n) && f.interpolates() && !f.moving(), "independent body");
        check(f.phase(0) == 0 && f.phase(HALF) == ONE / 2 && f.phase(PlayerClock.STEP + 1) == ONE,
                "body-only timeline");
        check(b.draw(f, view, true, true, 0) == 1 && t.phase == 0, "body starts");
        check(b.draw(f, view, true, true, HALF) == 2 && t.phase == ONE / 2 && !t.fresh,
                "body-only motion draws a second phase without a second upload");
        check(!f.finishRelief(n - 1) && !f.interpolates(), "truncated motion");
        f.relief[2] = 0;
        f.relief[5] = 2;
        check(f.finishRelief(USED) && f.interpolates(), "independent camera");
        check(f.finishRelief(0) && !f.interpolates(), "no relief");
        f.recycle();
        check(!f.interpolates(), "reset motion");
    }

    private static void lighting() {
        check(PlayerReliefShaders.variant(0, 0, 0, 0) < 0, "inactive climate");
        for (int kind = 1; kind <= 5; ++kind)
            check(PlayerReliefShaders.variant(kind, -1, 0, 0) < 0, "special terrain");
        for (int count = 0; count <= 13; ++count) {
            for (int mask = 0; mask <= 3; ++mask) {
                int key = PlayerReliefShaders.variant(0, -1, (count << 24) | 0xffaa33,
                        (mask << 24) | 0x12f089);
                if (count > 12 || mask > 1) {
                    check(key < 0, "general lighting fallback");
                    continue;
                }
                String source = PlayerReliefShaders.specialize(key);
                check(source.startsWith("#version 300 es\n#define SKY_FIXED\n"), "shader prologue");
                check(source.contains("#define SKY_SWEEP") == (count > 0), "projected motion");
                check(source.contains("#define SKY_BURST") == (mask == 1), "one flash");
            }
        }
        check(PlayerReliefShaders.variant(0, 1, -1, -1) < 0, "unsigned bounds");
    }

    private static void shoreUploads() {
        int[] words = new int[USED];
        int at = 16 + 649 * 512 + 10;
        for (int kind = 0; kind <= 5; kind++) {
            words[12] = kind;
            words[at] = 0x1000;
            check(PlayerFrame.reliefRows(words) == 672, "dry or fading scene");
            words[at] |= 1;
            check(PlayerFrame.reliefRows(words) == (kind == 0 || kind == 4 ? 739 : 672),
                    "shoreline rows only in modular or painted dungeons");
        }
        check(PlayerFrame.RELIEF_QUADS == 16 + 739 * 512, "shoreline tail before geometry");
        check(16 + 672 * 512 + 424 * 320 / 4 <= PlayerFrame.RELIEF_QUADS, "last distance");
    }

    private static void lookAround() {
        PlayerLayout v = new PlayerLayout(1920, 1080, false);
        int right = PlayerCamera.stick(1f, 0, 0);
        check(PlayerCamera.stick(.1f, .1f, 0) == 0 && PlayerCamera.stick(.2f, 0, .25f) == 0,
                "radial and hardware dead zones");
        check(PlayerCamera.stick(Float.NaN, 0, 0) == 0 && PlayerCamera.stick(0, Float.POSITIVE_INFINITY, 0) == 0,
                "invalid stick");
        int diagonal = PlayerCamera.stick(1, -1, 0);
        check(Math.abs(PlayerCamera.strength(diagonal) - PlayerCamera.strength(right)) < 65536,
                "bounded diagonal");
        check(PlayerCamera.strength(PlayerCamera.stick(.5f, 0, 0)) < PlayerCamera.strength(right) / 5,
                "fine control");
        // Verify all terrain families on a stationary publication, even
        // with guest motion interpolation off. HUD coordinates stay fixed.
        PlayerFrame f = new PlayerFrame();
        for (int kind = 0; kind <= 5; kind++) {
            PlayerReliefCheck t = new PlayerReliefCheck();
            PlayerBlitter b = new PlayerBlitter(t);
            boolean ground = (kind & 1) != 0;
            publish(f, v, 2, ground ? PlayerFrame.GROUND : PlayerFrame.DUNGEON, true);
            int[] p = f.relief;
            p[3] = p[4] = 100;
            p[5] = p[6] = 0;
            p[12] = kind;
            p[13] = kind == 2 || kind == 3 ? 72 : 1;
            p[14] = 552;
            p[15] = 576;
            check(f.finishRelief(USED), "stationary look packet");
            int fingerprint = Arrays.hashCode(p);
            check(b.draw(f, v, true, false, 0, 0, 0) == 1, "initial look view");
            check(t.dx == 0 && t.dy == 0 && t.leanX == 0 && t.leanY == 0, "neutral camera");
            float previous = 0;
            for (int i = 1; i <= 45; i++) {
                int post = b.draw(f, v, true, false, 0, diagonal, i * 1000000000L / 60);
                check(post == 0 || (post == 2 && !t.fresh), "reused upload");
                check(t.dx <= previous && previous - t.dx < 3f && t.dx >= -17f, "smooth pan");
                previous = t.dx;
            }
            check(!b.cameraMoving() && t.dx < -11 && t.dy > 7 && t.leanX < 0 && t.leanY > 0,
                    "north-east hold");
            check(b.draw(f, v, true, false, 0, diagonal, 800000000L) == 0, "resting look");
            for (int y : new int[]{8, 41, 92, 161}) {
                for (int x : new int[]{8, 93, 128, 237}) {
                    double q = y + .5 - 92 + t.dy;
                    double w = 1 - .00135 * q * Math.sqrt(11) / 6;
                    int px = (int)Math.floor(6 * (160 + (x + .5 - 128 + t.dx) / w));
                    int py = (int)Math.floor(6 * (90 + (5. / 6) * q / w));
                    hit(b, px, py, x | (y << 8));
                }
            }
            if (!ground) hit(b, 32 + 5 * (63 - 8) + 2, 29, 63);
            check(b.draw(f, v, true, false, 0, 0, 816666667L) == 2 && t.dx < -9 && b.cameraMoving(),
                    "soft release");
            for (int i = 1; i <= 60; i++) b.draw(f, v, true, false, 0, 0, 816666667L + i * 16666667L);
            check(!b.cameraMoving() && t.dx == 0 && t.dy == 0 && t.leanX == 0 && t.leanY == 0,
                    "exact return to neutral");
            check(Arrays.hashCode(p) == fingerprint, "look mutated publication");
            check(b.draw(f, v, true, false, 0, right, 1900000000L) == 2, "resume pan");
            f.epoch++;
            check(b.draw(f, v, true, false, 0, 0, 1920000000L) == 1 && t.dx == 0, "new epoch");
            check(b.draw(f, v, false, false, 0, right, 1940000000L) == 1 && !b.cameraMoving(),
                    "native fallback");
            check(b.draw(f, v, false, false, 0, right, 1960000000L) == 0, "native rest");
        }
    }

    private static void lookTiming() {
        int[] words = new int[16];
        int right = PlayerCamera.stick(1, 0, 0);
        float base = 0;
        for (int hz : new int[]{60, 90, 120}) {
            PlayerCamera c = new PlayerCamera();
            c.advance(0, 0, 0);
            for (int i = 1; i <= hz / 10; i++) c.advance(0, right, i * 1000000000L / hz);
            c.project(words, ONE);
            if (hz == 60) base = c.panX;
            check(base < -13 && base > -16 && Math.abs(base - c.panX) < .001, "time-based response");
            check(!c.advance(0, 0, 90000000L), "stale VSYNC");
            c.advance(0, PlayerCamera.stick(-1, 0, 0), 116666667L);
            c.project(words, ONE);
            check(Math.abs(c.panX - base) < 4, "continuous reversal");
            c.advance(5, 0, 133333333L);
            words[12] = 5;
            words[14] = 432;
            words[15] = 336;
            c.project(words, ONE);
            check(c.panX == -16 && c.panY == -20, "unchanged edge at scene cut");
            for (int i = 1; i <= hz; i++)
                c.advance(5, PlayerCamera.stick(-1, -1, 0), 133333333L + i * 1000000000L / hz);
            c.project(words, ONE);
            check(c.panX == -16 && c.panY == -20, "no extra exposure beyond map");
            words[12] = words[14] = words[15] = 0;
        }
        PlayerCamera c = new PlayerCamera();
        c.advance(4, 0, 0);
        c.advance(4, right, 2000000000L);
        words[12] = 4;
        c.project(words, ONE);
        check(c.panX < 0 && c.panX > -1, "first look after an idle period");
        for (int j = 1; j <= 60; j++) c.advance(4, right, 2000000000L + j * 16666667L);
        words[5] = -26;
        c.project(words, 0);
        check(c.panX == 0, "protect the far corner above a deep cliff on a sprint");
        c.project(words, ONE);
        check(c.panX == -17 && c.panY == 0, "restore travel after the sprint");
    }

    public static void main(String[] args) {
        lookAround();
        lookTiming();
        shoreUploads();
        lighting();
        independentMotion();
        check(PlayerFrame.RELIEF_CAPACITY == WITH_OVERLAY + (32768 - 1) * 12, "packet capacity");
        int[][] sizes = {{640,360}, {645,365}, {853,480}, {1920,1080}, {1921,1081}, {4021,2251}};
        for (int[] size : sizes) geometry(size[0], size[1]);
        minimap();
        paintedViews();
        routes();
        overlays();
        bounds();
        recover(false);
        recover(true);
        System.out.println("PASS relief sizes=" + sizes.length + " hits=" + hits
                + " phases=ok routes=ok recycling=ok recovery=ok overlays=ok");
    }
}
