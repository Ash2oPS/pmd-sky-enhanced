package org.skyfoundation.player;

/** Integer host deadlines. A late host may run slowly, never skip guest steps. */
final class PlayerClock {
    private static final long PERIOD_NUMERATOR = 560190L * 1000000000L;
    private static final long RATE = 33513982L;
    private static final long STEP = PERIOD_NUMERATOR / RATE;
    private long deadline, remainder;

    PlayerClock(long now) { deadline = now; }

    long remaining(long now) { return deadline - now; }

    void next(long now) {
        deadline += STEP;
        remainder += PERIOD_NUMERATOR % RATE;
        if (remainder >= RATE) {
            deadline++;
            remainder -= RATE;
        }
        // A stall cannot create an unlimited burst of work on resumption.
        if (now - deadline > STEP * 2) deadline = now;
    }
}
