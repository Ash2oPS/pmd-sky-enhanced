package org.skyfoundation.player;

import java.nio.IntBuffer;

/** One procedural, repeating RGBA tile, independent of the simulation's random stream. */
final class PlayerLightNoise {
    static final int SIDE = 256;
    private static final long MASK = 0xffffffffL;
    private static final long FACTOR = 0x4385df649fccf645L;
    private static final long UPPER = 0x2360ed051fc65da4L;
    private static final long ADD = 0x61e02763258abe65L;

    private PlayerLightNoise() {}

    // Upper half of the unsigned product with the fixed multiplier, on Java 8.
    private static long carry(long x) {
        long a = x & MASK, b = x >>> 32, c = FACTOR & MASK, d = FACTOR >>> 32;
        long cross = b * c + ((a * c) >>> 32);
        return b * d + (cross >>> 32) + (((cross & MASK) + a * d) >>> 32);
    }

    /** PCG XSL RR 128/64, initialized at the lighting studies' seed (4137).
     * Reuse the upload buffer once per EGL context. No image resource or frame-time RNG. */
    static void fill(IntBuffer dst) {
        long hi = 0xd6f3bf6e09bb987aL, lo = 0x4185edffa160e19cL;
        dst.clear();
        for (int i = 0; i < SIDE * SIDE / 2; i++) {
            long next = lo * FACTOR + ADD;
            hi = lo * UPPER + hi * FACTOR + carry(lo) + 0x1c141838f64fd836L
                    + (Long.compareUnsigned(next, ADD) < 0 ? 1 : 0);
            lo = next;
            long pair = Long.rotateRight(hi ^ lo, (int) (hi >>> 58));
            dst.put((int) pair).put((int) (pair >>> 32));
        }
        dst.flip();
    }
}
