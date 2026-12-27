package org.skyfoundation.player;

/** Verify routing and inverse hit geometry without a window or graphics driver. */
public final class PlayerRouteCheck implements PlayerTarget {
    private static final int RESIZE = 1, UPLOAD = 2, DRAW = 3;
    private static final IllegalStateException FAULT = new IllegalStateException("Injected failure");
    private static final long HALF = 8357557L;
    private final int[] batch = new int[256 * PlayerFrame.WORDS];
    private int width, height, rows, y, quads, submissions, uploads, phase, fault, resizes;
    private boolean blended;
    private static void require(boolean valid) {
        if (!valid) throw new AssertionError("Panel order or geometry");
    }
    private void fail(int at) {
        if (fault == at) {
            fault = 0;
            throw FAULT;
        }
    }

    @Override public void resize(int w, int h) {
        fail(RESIZE);
        width = w;
        height = h;
        resizes++;
    }
    @Override public void upload(int[] pixels, int w, int h) {
        require(w > 0 && h > 0 && pixels.length >= w*h);
        fail(UPLOAD);
        rows = h;
        ++uploads;
    }
    @Override public void draw(int[] q, int count, int t, boolean composite) {
        require(count > 0 && width > 0 && height > 0);
        for (int p = 0; p < count * 10; p += 10) {
            require(q[p + 1] + q[p + 3] <= rows && q[p + 2] * q[p + 9] == q[p + 3] * q[p + 8]);
        }
        fail(DRAW);
        System.arraycopy(q, 0, batch, 0, count * PlayerFrame.WORDS);
        blended = composite;
        y = q[1];
        phase = t;
        quads = count;
        ++submissions;
    }

    private void run() {
        PlayerBlitter draw = new PlayerBlitter(this);
        PlayerFrame f = new PlayerFrame();
        int[][] sizes = {{320,240}, {853,480}, {1240,1080}, {1920,1080}, {5120,2160}, {7680,2160}};
        for (int[] size : sizes) {
            PlayerLayout screen = new PlayerLayout(size[0], size[1], false);
            int x = screen.left, v = screen.top;
            for (int role : new int[]{PlayerFrame.GROUND, PlayerFrame.DUNGEON}) {
                f.data[43] = role;
                ++f.serial;
                require(draw.draw(f, screen, true, true, f.due) == 1);
                require(rows == 384 && y == 192 && quads == 1 && phase == PlayerFrame.ONE);
                require(draw.hit(x, v) == 0 && draw.hit(x + screen.width - 1, v + screen.height - 1)
                        == (191 << 8 | 255));
                require(draw.hit(x + screen.width, v) == -1 && draw.hit(x - 1, v) == -1);
                require(draw.draw(f, screen, true, true, f.due) == 0);
                // R3 on a held publication must not reuse a routed texture.
                require(draw.draw(f, screen, false, false, f.due) == 1);
                require(rows == 192 && y == 0 && draw.hit(x, v) == -1);
            }
            f.data[43] = 0;
            ++f.serial;
            require(draw.draw(f, screen, true, true, f.due) == 1);
            require(rows == 192 && y == 0 && quads == 1 && draw.hit(x, v) == -1);
            f.data[43] = 2;
            PlayerLayout single = new PlayerLayout(size[0], size[1], true);
            require(draw.draw(f, single, true, true, f.due) == 1);
            require(rows == 384 && y == 0 && (quads == 1 || quads == 2));
            if (quads == 1) require(draw.hit(single.left, single.top + single.height/2) == 0);
        }
        PlayerLayout view = new PlayerLayout(1920,1080,false);
        f.width = 1920;
        f.height = 1080;
        f.data[4] = 512;
        f.data[5] = 512;
        f.data[6] = 1;
        f.data[7] = 2;
        f.data[8] = 1;
        f.commands[2] = 384;
        f.commands[3] = 216;
        f.commands[4] = 5;
        f.commands[8] = 1920;
        f.commands[9] = 1080;
        f.continuous = true;
        require(draw.draw(f, view, true, true, 0) == 1 && phase == PlayerFrame.ONE);
        f.serial++;
        require(draw.draw(f, view, true, true, 0) == 1 && phase == 0);
        int start = uploads;
        require(draw.draw(f, view, true, true, 8357557) == 2 && phase == 32768);
        require(draw.draw(f, view, true, true, 16715114) == 2 && phase == PlayerFrame.ONE);
        require(uploads == start && submissions == start+2);
        System.out.println("PASS routes=12 sizes=6 submissions=" + submissions + " uploads=" + uploads);
    }
    // The mask at x=0 is binary. Only successfully projected translucent
    // windows use the second, straight-alpha copy at x=256.
    private static PlayerFrame publication(boolean lit, int menu) {
        PlayerFrame f = new PlayerFrame();
        int[] d = f.data;
        d[0] = PlayerFrame.VERSION;
        d[4] = d[5] = 512;
        d[6] = 4;
        d[7] = d[43] = PlayerFrame.DUNGEON;
        d[8] = 1;
        d[9] = 320; d[10] = 60; d[11] = 1280; d[12] = 960;
        d[44] = 67;
        d[60] = d[61] = d[62] = lit ? 1 : 0;
        int[] commands = {
            0, 0, 384, 216, 5, 0, 0, 0, 1920, 1080,
            0, 432, 8, 8, 755, 515, 750, 515, 40, 40,
            264, 240, 248, 8, 32, 27, 32, 27, 1240, 40,
            0, 240, 256, 192, 320, 60, 320, 60, 1280, 960
        };
        System.arraycopy(commands, 0, f.commands, 0, commands.length);
        java.util.Arrays.fill(f.atlas, 0, 216 * 512, 0xff857168);
        f.atlas[432 * 512] = lit ? 0xa6ffc442 : 0xff112233;
        f.atlas[432 * 512 + 1] = lit ? 0x8c1c1b40 : 0xff112233;
        if (menu != 0) {
            d[17] = menu <= 2 ? 1 : 0;
            d[41] = d[19] = 1;
            d[45] = menu % 2 == 0 ? 1 : 0;
            int p = PlayerFrame.HEADER;
            d[p + 2] = 1;
            d[p + 4] = d[p + 5] = 8;
            d[p + 6] = 72;
            d[p + 7] = 88;
            d[p + 16] = -1;
            d[p + 27] = p + PlayerFrame.WINDOW;
            f.atlas[248 * 512 + 8] = 0xff001122;
            if (d[45] != 0) f.atlas[248 * 512 + 264] = 0x87020304;
        }
        f.finish(1, 100, 0, 1920, 1080);
        f.continuous = true;
        return f;
    }

    private void interrupt(PlayerBlitter draw, int stage, PlayerFrame f, PlayerLayout view, long time) {
        fault = stage;
        int prior = submissions;
        try {
            draw.draw(f, view, true, true, time);
            throw new AssertionError("Expected failed submission");
        } catch (IllegalStateException injected) {
            require(injected == FAULT && fault == 0 && submissions == prior);
        }
    }

    private void compare(PlayerRouteCheck expected, int t, boolean blend, int menu) {
        require(phase == t && phase == expected.phase && blended == blend && blended == expected.blended);
        require(width == expected.width && height == expected.height && rows == expected.rows);
        require(quads == expected.quads && quads == 4);
        for (int i = 0; i < quads * PlayerFrame.WORDS; i++) require(batch[i] == expected.batch[i]);
        int src = menu == 2 ? 264 : menu == 1 ? 8 : 0;
        require(batch[30] == src);
    }

    private static void recover(boolean lit, int menu, int stage) {
        PlayerFrame f = publication(lit, menu);
        PlayerLayout view = new PlayerLayout(f.width, f.height, false);
        PlayerRouteCheck reference = new PlayerRouteCheck();
        PlayerBlitter clean = new PlayerBlitter(reference);
        PlayerRouteCheck original = new PlayerRouteCheck();
        PlayerBlitter draw = new PlayerBlitter(original);
        require(draw.draw(f, view, true, true, 0) == 1 && clean.draw(f, view, true, true, 0) == 1);
        f.serial++;
        if (stage == DRAW) {
            require(draw.draw(f, view, true, true, HALF / 2) == 1);
            require(clean.draw(f, view, true, true, HALF / 2) == 1);
            require(original.phase == 16383);
        }
        original.interrupt(draw, stage, f, view, HALF);
        int expected = stage == DRAW ? 2 : 1;
        require(clean.draw(f, view, true, true, HALF) == expected);
        PlayerRouteCheck recovery = new PlayerRouteCheck();
        draw.replaceTarget(recovery);
        require(draw.draw(f, view, true, true, HALF) == expected);
        boolean blend = lit || menu == 2;
        recovery.compare(reference, 32768, blend, menu);
        int x = recovery.batch[36], y = recovery.batch[37];
        int hit = menu == 1 || menu == 2 ? (8 << 8) | 8 : 0;
        require(draw.hit(x, y) == hit && clean.hit(x, y) == hit);
        require(draw.draw(f, view, true, true, HALF) == 0);
        require(draw.draw(f, view, true, true, HALF / 2) == 0);
        require(draw.draw(f, view, true, true, HALF + HALF / 2) == 2);
        require(clean.draw(f, view, true, true, HALF + HALF / 2) == 2);
        recovery.compare(reference, 49152, blend, menu);
        require(draw.draw(f, view, true, true, 2 * HALF) == 2);
        require(clean.draw(f, view, true, true, 2 * HALF) == 2);
        recovery.compare(reference, PlayerFrame.ONE, blend, menu);
        require(recovery.uploads == 1 && recovery.resizes == 1 && recovery.submissions == 3);
        // The next publication must still follow the just completed motion.
        f.serial++;
        require(draw.draw(f, view, true, true, 0) == 1 && clean.draw(f, view, true, true, 0) == 1);
        recovery.compare(reference, 0, blend, menu);
        require(recovery.uploads == 2 && recovery.resizes == 1);
    }

    private static void boundaries() {
        PlayerFrame f = publication(true, 2);
        PlayerLayout view = new PlayerLayout(f.width, f.height, false);
        // A renderer constructed without a predecessor starts at the end.
        // This was exactly the discontinuity caused by recreating the blitter.
        PlayerRouteCheck cold = new PlayerRouteCheck();
        PlayerBlitter reset = new PlayerBlitter(cold);
        require(reset.draw(f, view, true, true, HALF) == 1 && cold.phase == PlayerFrame.ONE);
        require(reset.draw(f, view, true, true, HALF + HALF / 2) == 0);
        PlayerRouteCheck original = new PlayerRouteCheck();
        PlayerBlitter draw = new PlayerBlitter(original);
        original.interrupt(draw, RESIZE, f, view, HALF);
        PlayerRouteCheck canvas = new PlayerRouteCheck();
        draw.replaceTarget(canvas);
        require(draw.draw(f, view, true, true, HALF) == 1 && canvas.phase == PlayerFrame.ONE);
        // Recreate through a failed second target before any progress was committed.
        f.serial += 2;
        f.paired = true;
        canvas.interrupt(draw, DRAW, f, view, HALF);
        PlayerRouteCheck retry = new PlayerRouteCheck();
        draw.replaceTarget(retry);
        retry.interrupt(draw, DRAW, f, view, HALF);
        require(draw.draw(f, view, true, true, HALF) == 1 && retry.phase == 16383);
        require(retry.resizes == 2 && retry.uploads == 2);
        require(draw.draw(f, view, true, true, 2 * HALF) == 2 && retry.phase == 32768);
        f.paired = false;
        f.delayed = true;
        f.serial++;
        retry.interrupt(draw, DRAW, f, view, PlayerClock.STEP + HALF);
        draw.replaceTarget(canvas);
        require(draw.draw(f, view, true, true, PlayerClock.STEP + HALF) == 1 && canvas.phase == 32768);
        f.delayed = false;
        f.serial++;
        f.epoch++;
        canvas.interrupt(draw, DRAW, f, view, HALF);
        draw.replaceTarget(retry);
        require(draw.draw(f, view, true, true, HALF) == 1 && retry.phase == PlayerFrame.ONE);
        f.serial++;
        f.width = 1921;
        view = new PlayerLayout(f.width, f.height, false);
        retry.interrupt(draw, RESIZE, f, view, HALF);
        draw.replaceTarget(canvas);
        require(draw.draw(f, view, true, true, HALF) == 1 && canvas.phase == PlayerFrame.ONE);
        require(canvas.width == f.width);
        f.serial++;
        require(draw.draw(f, view, true, true, HALF) == 1 && canvas.phase == 32768);
        canvas.interrupt(draw, DRAW, f, view, 2 * HALF);
        draw.replaceTarget(retry);
        require(draw.draw(f, view, true, false, HALF) == 1 && retry.phase == PlayerFrame.ONE);
        f.serial++;
        require(draw.draw(f, view, true, true, HALF) == 1 && retry.phase == PlayerFrame.ONE);
        f.serial++;
        retry.interrupt(draw, UPLOAD, f, view, HALF);
        draw.replaceTarget(canvas);
        require(draw.draw(f, view, false, false, HALF) == 1 && canvas.rows == 192 && !canvas.blended);
        require(draw.draw(f, view, true, true, HALF) == 1 && canvas.phase == PlayerFrame.ONE);
        f.serial += 2;
        canvas.interrupt(draw, DRAW, f, view, HALF);
        draw.replaceTarget(retry);
        require(draw.draw(f, view, true, true, HALF) == 1 && retry.phase == PlayerFrame.ONE);
    }

    private static void staleRetry() {
        PlayerFrame f = publication(true, 0);
        PlayerLayout view = new PlayerLayout(f.width, f.height, false);
        PlayerRouteCheck original = new PlayerRouteCheck();
        PlayerBlitter draw = new PlayerBlitter(original);
        require(draw.draw(f, view, true, true, 0) == 1);
        f.serial++;
        long split = PlayerClock.STEP / 2;
        require(draw.draw(f, view, true, true, split) == 1 && original.phase == 32767);
        original.interrupt(draw, DRAW, f, view, split + 1);
        PlayerRouteCheck canvas = new PlayerRouteCheck();
        draw.replaceTarget(canvas);
        // Even a stale retry has to repopulate the new target without rewinding.
        require(draw.draw(f, view, true, true, split - 1) == 1 && canvas.phase == 32767);
        require(draw.draw(f, view, true, true, split + 1) == 2 && canvas.phase == 32768);
        require(canvas.uploads == 1 && canvas.submissions == 2);
    }

    public static void main(String[] args) {
        new PlayerRouteCheck().run();
        for (boolean lit : new boolean[] {false, true}) {
            for (int menu = 0; menu <= 4; menu++) {
                recover(lit, menu, UPLOAD);
                recover(lit, menu, DRAW);
            }
        }
        boundaries();
        staleRetry();
        System.out.println("PASS recovery_cases=20 menu_routes=5 lighting=2 boundaries=ok");
    }
}
