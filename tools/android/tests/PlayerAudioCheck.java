package org.skyfoundation.player;

/** Host-only transfer checks. No platform, device, file or audible output. */
public final class PlayerAudioCheck {
    private PlayerAudioCheck() { }

    private static void verify(boolean ok) {
        if (!ok) throw new AssertionError("Unexpected queue state");
    }

    // Numbered pairs provide an independent oracle for ordering and channel alignment.
    private static final class Pairs implements PlayerPcmQueue.Output {
        final short[] block = new short[2048];
        final PlayerPcmQueue queue = new PlayerPcmQueue();
        int first, next, available, calls;
        long accepted, expired, flushed;

        @Override public int write(short[] samples, int shorts) {
            calls++;
            verify(shorts == 2 * (next - first));
            for (int i = first; i < next; i++) {
                int at = 2 * (i - first);
                verify(samples[at] == (short) i && samples[at + 1] == (short) ~i);
            }
            return 2 * Math.min(next - first, available);
        }

        void push(int frames, int room) {
            for (int i = 0; i < frames; i++) {
                block[i * 2] = (short) next;
                block[i * 2 + 1] = (short) ~next;
                next++;
            }
            available = room;
            int previous = calls;
            int transferred = Math.min(room, next - first);
            verify(queue.submit(block, frames, this) == 2 * transferred);
            verify(calls - previous == (next == first ? 0 : 1));
            accepted += transferred;
            first += transferred;
            if (next - first > 2048) {
                expired += next - first - 2048;
                first = next - 2048;
            }
            check();
        }

        void pause() {
            flushed += next - first;
            first = next;
            queue.clear();
            check();
        }

        private void check() {
            verify(queue.offered() == next && queue.pending() == next - first);
            verify(queue.writes() == calls && queue.accepted() == accepted);
            verify(queue.dropped() == expired && queue.cleared() == flushed);
            verify(queue.pending() <= queue.peak() && queue.peak() <= 2048);
            verify(queue.offered() == queue.accepted() + queue.dropped()
                    + queue.cleared() + queue.pending());
        }
    }

    private static void roomReturns() {
        Pairs p = new Pairs();
        p.push(548, 0);
        p.push(547, 0);
        p.push(548, 0);
        verify(p.queue.pending() == 1643 && p.queue.zero() == 3);
        p.push(548, 2048);
        verify(p.queue.pending() == 143 && p.queue.dropped() == 0);
        verify(p.queue.partial() == 1 && p.queue.accepted() == 2048);
        p.push(0, 2048);
        verify(p.queue.accepted() == 2191 && p.queue.pending() == 0);
    }

    private static void actualOverflow() {
        Pairs p = new Pairs();
        p.push(548, 0);
        p.push(547, 0);
        p.push(548, 0);
        p.push(548, 0);
        verify(p.queue.pending() == 2048 && p.queue.dropped() == 143);
        p.push(1024, 1024);
        verify(p.queue.dropped() == 143);
        p.push(0, 2048);
        p.push(0, 0);
    }

    private static void mixedWritesAndPauses() {
        Pairs p = new Pairs();
        int seed = 41;
        for (int i = 0; i < 20000; i++) {
            seed = 1664525 * seed + 1013904223;
            p.push(547 + (seed & 1), seed >>> 22);
            if (i % 173 == 0) p.pause();
        }
        p.push(0, 2048);
        verify(p.queue.partial() > 0 && p.queue.zero() > 0 && p.queue.cleared() > 0);
    }

    private static void terminalErrors() {
        PlayerPcmQueue q = new PlayerPcmQueue();
        short[] block = new short[2048];
        verify(q.submit(block, 548, (s, n) -> -6) == -6);
        verify(q.pending() == 0 && q.cleared() == 548);
        for (int mode = 0; mode < 3; mode++) {
            final int failure = mode;
            try {
                q.submit(block, 548, (s, n) -> {
                    if (failure == 0) return 1;
                    if (failure == 1) return n + 2;
                    throw new IllegalStateException("Output unavailable");
                });
                throw new AssertionError("Invalid transfer accepted");
            } catch (IllegalStateException expected) {
                verify(q.pending() == 0 && q.offered() == q.cleared());
            }
        }
        for (int frames : new int[]{-1, 1025, Integer.MAX_VALUE}) {
            try {
                q.submit(block, frames, (s, n) -> n);
                throw new AssertionError("Invalid block accepted");
            } catch (IllegalArgumentException expected) {
                verify(q.writes() == 4);
            }
        }
    }

    private static final class ClockedSink implements PlayerPcmQueue.Output {
        int buffered, underruns;
        boolean playing;

        void consume(int frames) {
            if (!playing) return;
            if (buffered < frames) underruns++;
            buffered = Math.max(0, buffered - frames);
        }

        @Override public int write(short[] samples, int shorts) {
            int take = Math.min(2048 - buffered, shorts / 2);
            buffered += take;
            if (buffered == 2048) playing = true;
            return 2 * take;
        }
    }

    private static void nominalDay(int displayHz) {
        // Presentation callbacks sample elapsed time. Only whole guest steps submit audio.
        final long rate = 32768, bus = 33513982, cycles = 560190;
        PlayerPcmQueue q = new PlayerPcmQueue();
        ClockedSink sink = new ClockedSink();
        short[] block = new short[2048];
        long steps = 0, previous = 0, phase = 0;
        for (long tick = 1; tick <= 86400L * displayHz; tick++) {
            long due = tick * bus / (cycles * displayHz);
            if (due == steps) continue;
            verify(due == steps + 1);
            steps++;
            long head = tick * rate / displayHz;
            sink.consume((int) (head - previous));
            previous = head;
            phase += cycles * rate;
            int frames = (int) (phase / bus);
            phase %= bus;
            verify(frames == 547 || frames == 548);
            q.submit(block, frames, sink);
        }
        verify(steps == 5168974L && q.offered() == 2831154711L);
        verify(q.writes() == steps && q.accepted() + q.pending() == q.offered());
        verify(q.dropped() == 0 && sink.underruns == 0);
    }

    public static void main(String[] args) {
        roomReturns();
        actualOverflow();
        mixedWritesAndPauses();
        terminalErrors();
        nominalDay(60);
        nominalDay(120);
        System.out.println("PASS delayed=1643 dropped_after_recovery=0 excess=143 "
                + "mixed=20000 days=2 outputs=0");
    }
}
