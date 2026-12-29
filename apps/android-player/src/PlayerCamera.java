package org.skyfoundation.player;

/** A spring-loaded look around the native framing. The render thread owns
 * the filter. Only the two packed stick axes cross the input thread. */
final class PlayerCamera {
    private static final float UNIT = 32767f;
    private static final float REACH_X = 17f, REACH_Y = 11f;
    private static final double REST = 0.00055;
    private double x, y, vx, vy;
    private long previous = Long.MIN_VALUE;
    private int kind = -1;
    private boolean moving;
    float panX, panY, leanX, leanY;

    /** Radial dead zone and a gentle start, with full travel just before
     * the physical stop. Quantization also removes insignificant jitter. */
    static int stick(float x, float y, float flat) {
        if (!Float.isFinite(x) || !Float.isFinite(y)) return 0;
        float radius = (float) Math.sqrt(x * x + y * y);
        float dead = Float.isFinite(flat) ? Math.min(.45f, Math.max(.16f, flat)) : .16f;
        if (radius <= dead || !Float.isFinite(radius)) return 0;
        float t = Math.min(1f, (radius - dead) / (.96f - dead));
        float scale = UNIT * t * (.45f + .55f * t) / radius;
        return (Math.round(x * scale) & 65535) | (Math.round(y * scale) << 16);
    }

    static int strength(int stick) {
        int x = (short) stick, y = stick >> 16;
        return x * x + y * y;
    }

    void reset() {
        kind = -1;
        previous = Long.MIN_VALUE;
        moving = false;
        x = y = vx = vy = 0;
        panX = panY = leanX = leanY = 0;
    }

    boolean moving() { return moving; }

    /** Exact critically damped step in display time. A stationary guest
     * frame can be redrawn without uploading it or advancing simulation. */
    boolean advance(int mode, int stick, long now) {
        if (mode != kind) {
            reset();
            kind = mode;
        }
        if (previous != Long.MIN_VALUE && now <= previous) return false;
        // A sleeping presentation loop did not spend the idle interval
        // accelerating towards a stick movement which just arrived.
        double dt = previous == Long.MIN_VALUE || now - previous > 100000000L
                ? 1. / 120. : Math.min(.05, (now - previous) * 1e-9);
        previous = now;
        double tx = (short) stick / UNIT, ty = (stick >> 16) / UNIT;
        if (!moving && x == tx && y == ty) return false;
        double rate = stick == 0 ? 26. : 34.;
        double decay = Math.exp(-rate * dt);
        double dx = x - tx, dy = y - ty;
        double ax = (vx + rate * dx) * dt, ay = (vy + rate * dy) * dt;
        x = tx + (dx + ax) * decay;
        y = ty + (dy + ay) * decay;
        vx = (vx - rate * ax) * decay;
        vy = (vy - rate * ay) * decay;
        moving = Math.abs(x - tx) + Math.abs(y - ty) > REST
                || Math.abs(vx) + Math.abs(vy) > rate * REST;
        if (!moving) {
            x = tx;
            y = ty;
            vx = vy = 0;
        }
        return true;
    }

    // Ease to the edge of a known painting. Retain the native automatic
    // framing and reserve atlas space for the outstanding part of a sprint.
    private static float travel(float offset, float scroll, float base, float min, float max, float guard) {
        float low = Math.min(base, Math.max(min, -guard - scroll));
        float high = Math.max(base, Math.min(max, guard - scroll));
        return Math.max(low, Math.min(high, base + offset));
    }

    private static float edge(float distance) {
        float t = Math.max(0f, Math.min(1f, distance / 32f));
        return t * t * (3f - 2f * t);
    }

    void project(int[] words, int phase) {
        float remaining = 1f - phase / 65536f;
        float sx = remaining * words[5], sy = remaining * words[6];
        float px = PlayerFrame.panX(words, remaining);
        float py = PlayerFrame.panY(words, remaining);
        float u = (float) x, v = (float) y;
        float horizontal = -REACH_X * u, vertical = -REACH_Y * v;
        if ((words[12] & 1) != 0) {
            float left = words[3] - sx, top = words[4] - sy;
            horizontal *= edge(u < 0 ? left : words[14] - 256 - left);
            vertical *= edge(v < 0 ? top : words[15] - 192 - top);
        }
        // A painted cliff can fall forty units below the floor. At that
        // depth the top corners already use the full sprint allowance.
        float guard = words[12] == 1 || words[12] == 4 ? 26f : 29f;
        panX = travel(horizontal, sx, px, -19f, 19f, guard);
        panY = travel(vertical, sy, py, -21f, 11f, guard);
        // Off-axis projection only. No rotation of the floor, map or
        // controls. Elevated objects show a little more of the far side.
        leanX = -.052f * u;
        leanY = -.046f * v;
    }
}
