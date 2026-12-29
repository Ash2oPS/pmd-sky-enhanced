package org.skyfoundation.player;

/** Bound to one output and one render thread. Only successful submissions advance time. */
final class PlayerBlitter {
    private PlayerTarget target;
    private boolean needsUpload = true;
    private final int[] single = new int[20];
    // Keep the last posted hit mask intact until a replacement has actually been submitted.
    private PlayerProjection projection = new PlayerProjection(), pending = new PlayerProjection();
    private int projected, originX, originY, extentX, extentY;
    private boolean sideBySide, routed;
    private long epoch = -1, uploaded = -1;
    private PlayerLayout layout;
    private boolean expanded, adaptive, interpolating;
    private boolean relief, modal;
    private int scrollX, scrollY;
    private float panX, panY;
    private final PlayerCamera camera = new PlayerCamera();
    private final long[] readout = new long[8 * 4];
    private final long[] mapInk = new long[224 * 128 / 64];
    private boolean hasMap;
    private int lastPhase = -1;

    PlayerBlitter(PlayerTarget target) {
        this.target = target;
    }

    /** Same surface and render thread, new renderer. The last successful
     * publication is still a valid time reference, but no texture survives. */
    void replaceTarget(PlayerTarget replacement) {
        target = replacement;
        needsUpload = true;
        camera.reset();
    }

    boolean cameraMoving() { return relief && camera.moving(); }

    /** Returns 0 for an unchanged image, 1 for a new frame and 2 for a later phase. */
    int draw(PlayerFrame f, PlayerLayout view, boolean world, boolean smooth, long sample) {
        return draw(f, view, world, smooth, sample, 0, sample);
    }

    int draw(PlayerFrame f, PlayerLayout view, boolean world, boolean smooth,
            long sample, int stick, long vsync) {
        boolean wide = world && f.fits(view);
        boolean route = world && !wide && view.rows == 192 && f.routed();
        boolean sameMode = adaptive == world && interpolating == smooth;
        boolean fresh = !sameMode || routed != route || uploaded != f.serial
                || epoch != f.epoch || layout != view || expanded != wide;
        if (epoch != f.epoch || layout != view || !wide) camera.reset();
        boolean look = wide && (fresh || needsUpload || relief) && f.matchesRelief(f.reliefWords)
                && camera.advance(f.relief[12], stick, vsync);
        if (!needsUpload && !fresh && !look
                && (!smooth || !wide || !f.interpolates() || lastPhase == PlayerFrame.ONE)) return 0;
        if (needsUpload || view != layout) target.resize(view.surfaceWidth, view.surfaceHeight);
        int phase;
        boolean depth = false;
        if (wide) {
            boolean follows = !fresh || (sameMode && epoch == f.epoch
                    && (uploaded + 1 == f.serial || (f.paired && uploaded + 2 == f.serial))
                    && expanded && layout == view);
            phase = smooth && follows ? f.phase(sample) : PlayerFrame.ONE;
            if (!fresh && phase <= lastPhase) {
                if (!needsUpload && !look) return 0;
                phase = lastPhase;
            }
            depth = drawRelief(f, view, phase, fresh || needsUpload);
            if (!depth) {
                camera.reset();
                // A failed pass, including during interpolation, needs the
                // fallback texture belonging to this exact publication.
                boolean update = fresh || needsUpload || relief;
                int n = update ? pending.compose(f, view.surfaceWidth, view.surfaceHeight) : projected;
                if (update) target.upload(f.atlas, f.data[4], f.data[5]);
                if (n > 0) target.draw(update ? pending.commands : projection.commands, n, phase,
                        f.moveOverlay || f.data[45] == 1 || f.data[60] != 0);
                else target.draw(f.commands, f.data[6], phase, f.data[60] != 0);
                if (update) {
                    commit(n);
                    originX = f.data[9]; originY = f.data[10];
                    extentX = f.data[11]; extentY = f.data[12];
                }
            }
        } else {
            phase = PlayerFrame.ONE;
            target.upload(f.panels, 256, route ? 384 : view.rows);
            projected = 0;
            projection.clear();
            int s = Math.min(view.surfaceWidth / 512, view.surfaceHeight / 192);
            sideBySide = world && view.rows == 384 && s > 0 && s * 256 > view.width;
            if (sideBySide) {
                int left = (view.surfaceWidth - s * 512) / 2;
                int top = (view.surfaceHeight - s * 192) / 2;
                panel(0, left, top, s * 256, s * 192, 192);
                panel(1, left + 256 * s, top, s * 256, s * 192, 192);
                target.draw(single, 2, phase, false);
            } else {
                panel(0, view.left, view.top, view.width, view.height, view.rows);
                if (route) single[1] = 192;
                target.draw(single, 1, phase, false);
            }
        }
        boolean later = !fresh && (phase > lastPhase || (look && depth));
        needsUpload = false;
        adaptive = world;
        interpolating = smooth;
        routed = route;
        expanded = wide;
        relief = depth;
        layout = view;
        lastPhase = phase;
        epoch = f.epoch;
        uploaded = f.serial;
        return later ? 2 : 1;
    }

    private boolean drawRelief(PlayerFrame f, PlayerLayout view, int phase, boolean update) {
        // After a refusal finish this publication in 2D unless a new renderer takes over.
        if ((!update && !relief) || !f.matchesRelief(f.reliefWords)) return false;
        int mode = f.relief[9], n = projected;
        if (update) {
            n = mode == 0 ? 0 : pending.composeRelief(f.data, f.relief,
                    f.reliefWords - PlayerFrame.PANEL, view.surfaceWidth, view.surfaceHeight, f.moveOverlay);
            if (mode != 0 && n == 0) return false;
        }
        int[] commands = update ? pending.commands : projection.commands;
        camera.project(f.relief, phase);
        if (!target.relief(f.relief, f.reliefWords, phase, update, commands, n, camera)) return false;
        panX = camera.panX;
        panY = camera.panY;
        if (update) {
            commit(n);
            modal = mode == 2;
            rememberReadout(f.relief);
        }
        return true;
    }

    private void commit(int count) {
        projected = count;
        if (count == 0) return;
        PlayerProjection previous = projection;
        projection = pending;
        pending = previous;
    }

    private void panel(int index, int x, int y, int w, int h, int rows) {
        int p = 10 * index;
        single[p + 1] = 192 * index;
        single[p + 2] = 256;
        single[p + 3] = rows;
        single[p + 4] = single[p + 6] = x;
        single[p + 5] = single[p + 7] = y;
        single[p + 8] = w;
        single[p + 9] = h;
    }

    /** Called under the same surface fence as draw. Ignore the extra world margins. */
    int hit(int x, int y) {
        if (layout == null) return -1;
        if (!expanded) {
            if (routed) return original(x, y, single[6], single[7], single[8], single[9]);
            if (layout.rows != 384) return -1;
            return sideBySide ? original(x, y, single[16], single[17], single[18], single[19])
                    : layout.hit(x, y);
        }
        if (projected > 0) {
            int window = projection.hit(x, y);
            if (!relief || modal || window >= 0) return window;
        }
        if (relief) return reliefHit(x, y);
        return original(x, y, originX, originY, extentX, extentY);
    }

    private void rememberReadout(int[] packet) {
        scrollX = packet[5];
        scrollY = packet[6];
        hasMap = packet[8] != 0;
        if ((packet[12] & 1) != 0) {
            java.util.Arrays.fill(readout, 0);
            return;
        }
        if (hasMap) {
            java.util.Arrays.fill(mapInk, 0);
            for (int y = 0; y < 128; ++y) {
                int row = 16 + (320 + 128 + y) * 512 + 224;
                for (int x = 0; x < 224; ++x) {
                    if (packet[row + x] >= 0) continue;
                    int i = y * 224 + x;
                    mapInk[i / 64] |= 1L << (i % 64);
                }
            }
        }
        for (int i = 0; i < readout.length; ++i) {
            long bits = 0;
            int row = 16 + (640 + i / 4) * 512 + (i % 4) * 64;
            for (int j = 0; j < 64; ++j) {
                if (packet[row + j] < 0) bits |= 1L << j;
            }
            readout[i] = bits;
        }
    }

    // Invert the shader at ground level. Letterboxing uses GL's bottom
    // origin, including the odd remaining pixel. Never retain a frame here.
    private int reliefHit(int x, int y) {
        int w = layout.surfaceWidth, h = layout.surfaceHeight;
        int k = Math.min(w / 16, h / 9);
        if (k == 0) return -1;
        double u = (x - (w - 16 * k) / 2 + .5) / (16 * k);
        double v = (y - (h - 9 * k + 1) / 2 + .5) / (9 * k);
        if (u < 0 || u >= 1 || v < 0 || v >= 1) return -1;
        int hx = (int)Math.floor((1920 * u - 32) / 5) + 8;
        int hy = (int)Math.floor((1080 * v - 27) / 5);
        if (hx >= 8 && hx < 256 && hy >= 0 && hy < 8
                && (readout[4 * hy + hx / 64] & (1L << (hx % 64))) != 0) return hx | hy << 8;
        if (hasMap) {
            int mx = (int)Math.floor((1920 * u - 360) / 5);
            int my = (int)Math.floor((1080 * v - 100) / 5);
            if (mx >= 0 && mx < 224 && my >= 0 && my < 128) {
                int i = my * 224 + mx;
                if ((mapInk[i / 64] & (1L << (i % 64))) != 0) return (mx + 8) | ((my + 8) << 8);
            }
        }
        double dy = 180 * v - 90, f = .00135 * Math.sqrt(11) / 6;
        double q = dy / (5. / 6 + dy * f);
        double t = 1 - lastPhase / 65536.;
        double px = 128 + (320 * u - 160) * (1 - f * q) - t * scrollX - panX;
        double py = 92 + q - t * scrollY - panY;
        if (px < 0 || px >= 256 || py < 0 || py >= 192) return -1;
        return (int)px | ((int)py << 8);
    }

    private static int original(int x, int y, int left, int top, int w, int h) {
        if (x < left || y < top || x >= left + w || y >= top + h) return -1;
        return ((y - top) * 192 / h << 8) | ((x - left) * 256 / w);
    }
}
