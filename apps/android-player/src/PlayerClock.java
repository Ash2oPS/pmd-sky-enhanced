package org.skyfoundation.player;

/** Only Rust schedules game steps. This class converts completed timestamps into display weights. */
final class PlayerClock {
    private static final long RATE = 33513982L;
    private static final long PERIOD_NUMERATOR = 560190L * 1000000000L;
    private static final long STEP = PERIOD_NUMERATOR / RATE;

    private PlayerClock() { }

    static boolean adjacent(long before, long next) {
        long distance = next - before;
        return distance == STEP || distance == STEP + 1;
    }

    static int phase(long age) {
        if (age <= 0) return 0;
        if (age > STEP) return PlayerFrame.ONE;
        // Reduce both factors by 64 so the product fits a signed long.
        return (int) (age * RATE * (PlayerFrame.ONE / 64) / (PERIOD_NUMERATOR / 64));
    }
}
