package org.skyfoundation.player;

/** Bound to one output and one render thread. Retains only the last texture on the GPU. */
final class PlayerBlitter {
    private final PlayerTarget gl;
    private final int[] single = new int[20];
    private final PlayerProjection projection = new PlayerProjection();
    private int projected, originX, originY, extentX, extentY;
    private boolean sideBySide, routed;
    private long epoch = -1, uploaded = -1;
    private PlayerLayout layout;
    private boolean expanded;
    private int lastPhase = -1;

    PlayerBlitter(PlayerTarget gl) {
        this.gl = gl;
    }

    /** Returns 0 for an unchanged image, 1 for a new frame and 2 for a later phase. */
    int draw(PlayerFrame f, PlayerLayout view, boolean world, boolean smooth, long sample) {
        boolean wide = world && f.fits(view);
        boolean route = world && !wide && view.rows == 192 && f.routed();
        boolean fresh = routed != route || uploaded != f.serial || epoch != f.epoch || layout != view || expanded != wide;
        if (!fresh && (!smooth || !wide || !f.moving() || lastPhase == PlayerFrame.ONE)) return 0;
        if (view != layout) gl.resize(view.surfaceWidth, view.surfaceHeight);
        int phase;
        if (wide) {
            boolean follows = !fresh || (epoch == f.epoch
                    && (uploaded + 1 == f.serial || (f.paired && uploaded + 2 == f.serial))
                    && expanded && layout == view);
            phase = smooth && follows ? f.phase(sample) : PlayerFrame.ONE;
            if (!fresh && phase <= lastPhase) return 0;
            if (fresh) {
                projected = projection.compose(f, view.surfaceWidth, view.surfaceHeight);
                originX = f.data[9]; originY = f.data[10];
                extentX = f.data[11]; extentY = f.data[12];
                gl.upload(f.atlas, f.data[4], f.data[5]);
            }
            if (projected > 0) gl.draw(projection.commands, projected, phase, f.data[45] == 1);
            else gl.draw(f.commands, f.data[6], phase, false);
        } else {
            phase = PlayerFrame.ONE;
            gl.upload(f.panels, 256, route ? 384 : view.rows);
            projected = 0;
            projection.clear();
            int s = Math.min(view.surfaceWidth / 512, view.surfaceHeight / 192);
            sideBySide = world && view.rows == 384 && s > 0 && s * 256 > view.width;
            if (sideBySide) {
                int left = (view.surfaceWidth - s * 512) / 2;
                int top = (view.surfaceHeight - s * 192) / 2;
                panel(0, left, top, s * 256, s * 192, 192);
                panel(1, left + 256 * s, top, s * 256, s * 192, 192);
                gl.draw(single, 2, phase, false);
            } else {
                panel(0, view.left, view.top, view.width, view.height, view.rows);
                if (route) single[1] = 192;
                gl.draw(single, 1, phase, false);
            }
        }
        routed = route;
        expanded = wide;
        layout = view;
        lastPhase = phase;
        epoch = f.epoch;
        uploaded = f.serial;
        return fresh ? 1 : 2;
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
        if (projected > 0) return projection.hit(x, y);
        return original(x, y, originX, originY, extentX, extentY);
    }

    private static int original(int x, int y, int left, int top, int w, int h) {
        if (x < left || y < top || x >= left + w || y >= top + h) return -1;
        return ((y - top) * 192 / h << 8) | ((x - left) * 256 / w);
    }
}
