package org.skyfoundation.player;

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicReference;

/** JVM and Android checks. No Activity, ROM, storage, JNI, audio or clock changes. */
public final class PlayerFeedCheck {
    private static void check(boolean ok) {
        if (!ok) throw new AssertionError();
    }

    private static PlayerFrame make(PlayerFeed feed, long serial, long epoch, int moving) {
        PlayerFrame f = feed.writer();
        long t = serial * 16715113L;
        f.data[0] = 1;
        f.data[1] = (int) t;
        f.data[2] = (int) (t >>> 32);
        f.data[4] = 512;
        f.data[5] = 464;
        f.data[6] = 6;
        f.data[7] = PlayerFrame.GROUND;
        f.data[8] = moving;
        f.data[19] = 0;
        f.panels[0] = (int) serial;
        f.atlas[101] = (int) ~serial;
        f.finish(epoch, serial, -931244313L, 1920, 1080);
        check(f.due == -931244313L + t);
        return f;
    }

    private static void sequence(PlayerFeed feed) {
        feed.reset(1);
        check(feed.acquire(0, true) == null);
        PlayerFrame a = make(feed, 0x98765, 1, 1);
        check(feed.publish(a) && !a.continuous && a.phase(a.due) == PlayerFrame.ONE);
        PlayerFrame b = make(feed, a.serial + 1, 1, 1);
        check(feed.publish(b) && b.continuous);
        check(b.phase(b.due - 1) == 0 && b.phase(b.due + 16715114) == PlayerFrame.ONE);
        check(b.phase(b.due + 8357557) == 32768);
        for (long age = 0; age < 16715114; age += 73) {
            double q = age * (33513982.0 / 560190000000000.0) * 65536.0;
            check(b.phase(b.due + age) == (int) q);
        }
        check(b.fits(new PlayerLayout(1920, 1080, false)));
        check(!b.fits(new PlayerLayout(1921, 1080, false)));
        check(feed.acquire(b.due - 1, true) == a);
        check(feed.acquire(b.due, true) == b);
        for (int i = 1; i < 100; i++) {
            PlayerFrame c = make(feed, b.serial + i, 1, 0);
            check(feed.publish(c) && c.phase(c.due) == PlayerFrame.ONE);
            check(c != a && c != b);
        }
        check(a.panels[0] == 0x98765 && b.panels[0] == 0x98766);
        feed.reset(2);
        check(!feed.publish(make(feed, 1, 1, 0)));
        check(feed.acquire(0, false) == null);
        feed.release(a);
        feed.release(b);
        boolean caught = false;
        try {
            feed.release(a);
        } catch (IllegalStateException expected) {
            caught = true;
        }
        check(caught);
        check(feed.publish(make(feed, 3, 2, 1)));
        check(feed.publish(make(feed, 5, 2, 1)));
        PlayerFrame f = feed.acquire(0, false);
        check(!f.continuous);
        feed.release(f);
        PlayerFrame invalid = feed.writer();
        invalid.data[0] = 1;
        invalid.data[19] = 1;
        invalid.data[64 + 27] = 104;
        invalid.data[64 + 28] = Integer.MAX_VALUE;
        try {
            invalid.finish(2, 6, 0, 1920, 1080);
            throw new AssertionError("Invalid text bounds accepted");
        } catch (IllegalStateException expected) {
            invalid.data[19] = 0;
        }
    }

    private static void parallel(PlayerFeed feed) throws InterruptedException {
        final int count = 100000;
        feed.reset(5);
        CountDownLatch start = new CountDownLatch(2);
        AtomicReference<Throwable> error = new AtomicReference<>();
        Runnable consumer = () -> {
            try {
                start.countDown();
                long last = 0;
                while (last < count) {
                    PlayerFrame f = feed.acquire(Long.MAX_VALUE / 2, true);
                    if (f == null) {
                        Thread.yield();
                        continue;
                    }
                    try {
                        check(f.epoch == 5 && f.serial >= last);
                        last = f.serial;
                        if ((last & 127) == 1) Thread.yield();
                        check(f.panels[0] == last && f.atlas[101] == (int) ~last);
                    } finally {
                        feed.release(f);
                    }
                }
            } catch (Throwable problem) {
                error.compareAndSet(null, problem);
            }
        };
        Thread a = new Thread(consumer), b = new Thread(consumer);
        a.start();
        b.start();
        start.await();
        for (int step = 1; step <= count; step++) {
            check(feed.publish(make(feed, step, 5, step % 2)));
        }
        a.join();
        b.join();
        if (error.get() != null) throw new AssertionError(error.get());
    }

    public static void main(String[] args) throws InterruptedException {
        PlayerFeed feed = new PlayerFeed();
        sequence(feed);
        parallel(feed);
        System.out.println("PASS publications=100000 consumers=2 phase_checks=228975");
    }
}
