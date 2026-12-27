package org.skyfoundation.player;

import android.opengl.GLES30;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileReader;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.security.MessageDigest;
import java.util.Arrays;

/**
 * Isolated app_process integration test. No UI, audio output, network or live
 * profile. Supply an empty QA slot under the debug application's cache only.
 */
public final class PlayerEngineCheck {
    private static void require(boolean valid, String message) {
        if (!valid) throw new AssertionError(message);
    }

    private static final int LIMIT = 150000;
    private static final long SECOND = 1000000000L;
    private final MessageDigest video, audio;
    private final ByteBuffer buffer = ByteBuffer.allocate(2 * PlayerFrame.PANEL * 4)
            .order(ByteOrder.LITTLE_ENDIAN);
    private final int[] keys, x, y;
    private final long[] costs, draws;
    private final PlayerFeed feed = new PlayerFeed();
    private final short[] sound = new short[2048];
    private final int count;
    private long pairs, moving, windows, lists, exact, colored, unknown;
    private int frames, swaps, subframes, dungeon, shaded, mapped, anchored, sprinting;
    private long outlines, shadows, contact;
    private long epoch = 1;

    private PlayerEngineCheck(int steps, File trace) throws Exception {
        require(steps > 0 && steps <= LIMIT, "invalid length");
        count = steps;
        video = MessageDigest.getInstance("SHA-256");
        audio = MessageDigest.getInstance("SHA-256");
        costs = new long[count];
        draws = new long[3 * count];
        keys = new int[count + 1];
        x = new int[count + 1];
        y = new int[count + 1];
        Arrays.fill(x, -1);
        Arrays.fill(y, -1);
        try (BufferedReader input = new BufferedReader(new FileReader(trace))) {
            for (String line; (line = input.readLine()) != null;) {
                if (line.trim().isEmpty()) continue;
                String[] parts = line.trim().split(",");
                require(parts.length == 3 || parts.length == 5, "invalid input");
                int first = Integer.parseInt(parts[0]), last = Integer.parseInt(parts[1]);
                require(first >= 1 && last >= first && last <= LIMIT, "invalid range");
                for (int i = first; i <= Math.min(last, count); i++) {
                    keys[i] |= Integer.parseInt(parts[2]);
                    if (parts.length == 5) {
                        x[i] = Integer.parseInt(parts[3]);
                        y[i] = Integer.parseInt(parts[4]);
                    }
                }
            }
        }
        feed.reset(epoch);
    }

    private static void timing(String label, long[] ns, int used) {
        if (used == 0) return;
        Arrays.sort(ns, 0, used);
        int under = 0;
        while (under < used && ns[under] <= 8333334L) under++;
        System.out.println(label + "_us n=" + used + " p50=" + ns[(used - 1) / 2] / 1000
                + " p95=" + ns[(used * 95 - 1) / 100] / 1000
                + " p99=" + ns[(used * 99 - 1) / 100] / 1000
                + " max=" + ns[used - 1] / 1000 + " over120=" + (used - under));
    }

    private static String hex(byte[] hash) {
        StringBuilder text = new StringBuilder(64);
        for (byte b : hash) {
            text.append(Character.forDigit((b & 255) >>> 4, 16));
            text.append(Character.forDigit(b & 15, 16));
        }
        return text.toString();
    }

    private void inspect(PlayerFrame f, int n) {
        pairs += n;
        buffer.asShortBuffer().put(sound, 0, n * 2);
        audio.update(buffer.array(), 0, n * 4);
        if (frames % 60 == 0) {
            buffer.asIntBuffer().put(f.panels);
            video.update(buffer.array(), 0, f.panels.length * 4);
        }
        if (f.moving()) moving++;
        if (f.data[7] == PlayerFrame.DUNGEON) {
            dungeon++;
            if (f.data[13] != 0) mapped++;
            if (f.data[44] != 0) anchored++;
            if (f.data[47] != 0) sprinting++;
            if (f.data[63] > 0) shaded++;
            outlines += f.data[61];
            shadows += f.data[62];
            contact += f.data[63];
            require(f.data[60] == (f.data[61] + f.data[62] > 0 ? 1 : 0), "lighting alpha");
        }
        windows += f.data[19];
        for (int j = 0; j < f.data[19]; j++) {
            int at = PlayerFrame.HEADER + j * PlayerFrame.WINDOW;
            if (f.data[at + 23] > 0) {
                lists++;
                if (f.data[at + 3] == 1) exact++;
            }
            int base = f.data[at + 27];
            for (int i = 0; i < f.data[at + 28]; i++) {
                if (f.data[base + 6 + i * PlayerFrame.GLYPH] != 0) colored++;
                else unknown++;
            }
        }
    }

    /** Optional, deliberately separate from performance measurements. */
    private static final class Motion {
        private final int width, height, first, last;
        private ByteBuffer previous, current;
        private int samples, changes, phases, uniquePhases;
        private boolean ready;

        Motion(int w, int h, int start, int end) {
            require(start >= 1 && end > start, "motion interval");
            width = w;
            height = h;
            first = start;
            last = end;
            previous = ByteBuffer.allocateDirect(w * h * 4);
            current = ByteBuffer.allocateDirect(w * h * 4);
        }

        void observe(int step, int post) {
            if (step < first - 1 || step >= last) return;
            current.clear();
            GLES30.glReadPixels(0, 0, width, height, GLES30.GL_RGBA,
                    GLES30.GL_UNSIGNED_BYTE, current);
            require(GLES30.glGetError() == GLES30.GL_NO_ERROR, "pixel readback");
            current.rewind();
            if (ready && step >= first) {
                boolean changed = !current.equals(previous);
                samples++;
                if (changed) changes++;
                if (post == 2) {
                    phases++;
                    if (changed) uniquePhases++;
                }
            }
            ready = true;
            ByteBuffer swap = previous;
            previous = current;
            current = swap;
        }

        void report() {
            require(samples != 0, "no motion samples in range");
            System.out.println("motion steps=" + (last - first) + " submissions=" + samples
                    + " changes=" + changes + " phases=" + phases + " new_phases=" + uniquePhases);
        }
    }

    private void verify(long id, int hz, PlayerLayout view, PlayerBlitter renderer, Motion motion) {
        require(hz == 60 || hz == 90 || hz == 120, "invalid rate");
        long paused = 0;
        int ticks = 0;
        long host = System.nanoTime();
        require(PlayerActivity.poll(id, 0) == 16715114 * 4, "early first step");
        PlayerFrame f = feed.writer();
        require(PlayerActivity.frame(id, 0, -1, -1, 0, 0, 0, f.panels, sound,
                f.atlas, f.commands, f.map, f.data) < 0, "frame without credit");
        while (frames < count) {
            long active = (++ticks * SECOND + hz - 1) / hz;
            long now = paused + active;
            int plan = PlayerActivity.poll(id, now);
            require(plan >= 0 && (plan & 3) <= 1, "invalid plan");
            if ((plan & 3) > 0) {
                frames++;
                f = feed.writer();
                if (frames == 1) {
                    require(PlayerActivity.frame(id, 0, -1, -1, 0, 0, 0, f.panels, sound,
                            f.atlas, f.commands, f.map, new int[1]) < 0, "accepted short destination");
                }
                int w = view.surfaceWidth, h = view.surfaceHeight;
                long start = System.nanoTime();
                int n = PlayerActivity.frame(id, keys[frames], x[frames], y[frames], w, h,
                        PlayerFrame.EXTEND | PlayerFrame.READ_WINDOWS | PlayerFrame.LOWER_MAP,
                        f.panels, sound,
                        f.atlas, f.commands, f.map, f.data);
                require(n >= 0 && n <= sound.length / 2, "native step");
                f.finish(epoch, frames, 0, w, h);
                require(feed.publish(f), "generation");
                costs[frames - 1] = System.nanoTime() - start;
                require(f.due <= now && now - f.due < 16715114L && f.data[3] == 0, "clock");
                inspect(f, n);
            }
            long cycles = active / SECOND * 33513982L + active % SECOND * 33513982L / SECOND;
            require(frames == cycles / 560190L, "speed");
            PlayerFrame shown = feed.acquire(now, true);
            if (shown != null) {
                try {
                    long start = System.nanoTime();
                    int post = renderer.draw(shown, view, true, hz > 60, now);
                    if (post > 0) {
                        GLES30.glFinish();
                        require(GLES30.glGetError() == GLES30.GL_NO_ERROR, "GPU");
                        draws[swaps++] = System.nanoTime() - start;
                        if (post == 2) subframes++;
                        if (motion != null) motion.observe(frames, post);
                    }
                } finally {
                    feed.release(shown);
                }
            }
            if (paused == 0 && frames >= count / 2) {
                require(PlayerActivity.flush(id, now) == 0, "pause");
                paused = 9 * SECOND;
                feed.reset(++epoch);
                int parked = PlayerActivity.poll(id, now + paused);
                require(parked > 0 && (parked & 3) == 0
                        && parked == PlayerActivity.poll(id, now + paused), "pause changed debt");
            }
        }
        long end = System.nanoTime();
        require(PlayerActivity.flush(id, paused + (ticks * SECOND + hz - 1) / hz) == 0, "flush");
        System.out.println("steps=" + frames + " hz=" + hz + " ticks=" + ticks + " swaps=" + swaps
                + " subframes=" + subframes + " moving=" + moving + " pairs=" + pairs
                + " windows=" + windows + " lists=" + lists + " exact=" + exact
                + " color_known=" + colored + " color_unknown=" + unknown
                + " elapsed_ms=" + (end - host) / 1000000);
        System.out.println("dungeon=" + dungeon + " mapped=" + mapped + " anchored=" + anchored
                + " sprinting=" + sprinting + " shaded=" + shaded + " outlines=" + outlines
                + " shadows=" + shadows + " contact=" + contact);
        timing("engine", costs, frames);
        timing("gpu", draws, swaps);
        System.out.println("checks=" + frames / 60 + " pixels=" + hex(video.digest())
                + " audio=" + hex(audio.digest()));
    }

    public static void main(String[] args) throws Exception {
        require(args.length == 7 || args.length == 9,
                "expected QA directory, library, replay, count, Hz, width, height, [from, until)");
        File dir = new File(args[0]).getCanonicalFile();
        require(dir.getPath().matches("/data/user/[0-9]+/org[.]skyfoundation[.]player/cache/sky-render-[a-z0-9]+/[a-z0-9]+"),
                "must use an isolated QA directory");
        File lib = new File(dir.getParentFile(), args[1]).getCanonicalFile();
        File trace = new File(dir.getParentFile(), args[2]).getCanonicalFile();
        require(lib.getParentFile().equals(dir.getParentFile())
                && trace.getParentFile().equals(dir.getParentFile()), "non-local QA input");
        int w = Integer.parseInt(args[5]), h = Integer.parseInt(args[6]);
        require(w >= 256 && h >= 192 && w <= 8192 && h <= 4096
                && (long) w * h <= 16777216, "surface outside QA limits");
        System.load(lib.getPath());
        PlayerEngineCheck bench = new PlayerEngineCheck(Integer.parseInt(args[3]), trace);
        long handle = PlayerActivity.open(dir.getPath(), PlayerAudio.Profile.id(
                PlayerAudio.Profile.select(null, null)));
        require(handle > 0, "could not open test session");
        try (PlayerGl gpu = PlayerGl.pbuffer(w, h)) {
            Motion motion = args.length == 9
                    ? new Motion(w, h, Integer.parseInt(args[7]), Integer.parseInt(args[8])) : null;
            bench.verify(handle, Integer.parseInt(args[4]), new PlayerLayout(w, h, false),
                    new PlayerBlitter(gpu), motion);
            if (motion != null) motion.report();
        } finally {
            PlayerActivity.close(handle);
        }
        require(PlayerActivity.poll(handle, 0) < 0, "stale handle accepted");
        System.out.println("PASS windows=0 speakers=0");
    }
}
