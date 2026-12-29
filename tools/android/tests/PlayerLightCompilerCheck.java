package org.skyfoundation.player;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

/** Host test for the hand-off protocol. Does not require a display or an Android device. */
public final class PlayerLightCompilerCheck {
    private static void check(boolean ok) {
        if (!ok) throw new AssertionError("Unexpected light compiler state");
    }

    private static final class Driver implements PlayerLightCompiler.Backend {
        final Thread owner = Thread.currentThread();
        final CountDownLatch entered = new CountDownLatch(1);
        final CountDownLatch release = new CountDownLatch(1);
        final List<Integer> attempts = new ArrayList<>(), loaded = new ArrayList<>();
        final boolean available;
        Thread worker;
        int closed;

        Driver(boolean available) { this.available = available; }

        @Override public boolean open() {
            check(worker == null && Thread.currentThread() != owner);
            worker = Thread.currentThread();
            return available;
        }

        @Override public int compile(int profile) {
            check(Thread.currentThread() == worker);
            attempts.add(profile);
            entered.countDown();
            try {
                check(release.await(5, TimeUnit.SECONDS));
            } catch (InterruptedException error) {
                throw new AssertionError(error);
            }
            return profile == 17 ? -1 : profile == 18 ? -2 : 1000 + profile;
        }

        @Override public int load(int size) {
            check(Thread.currentThread() == owner);
            loaded.add(size);
            return size == 1019 ? PlayerLightCompiler.UNAVAILABLE : size;
        }

        @Override public void close() {
            check(Thread.currentThread() == worker);
            ++closed;
        }
    }

    private static int await(PlayerLightCompiler compiler, int profile) throws InterruptedException {
        long limit = System.nanoTime() + TimeUnit.SECONDS.toNanos(5);
        int program;
        while ((program = compiler.take(profile)) == 0) {
            check(System.nanoTime() < limit);
            Thread.sleep(1);
        }
        return program;
    }

    private static void changingScene() throws InterruptedException {
        Driver driver = new Driver(true);
        try (PlayerLightCompiler compiler = new PlayerLightCompiler(driver)) {
            check(compiler.take(0) == -1 && compiler.take(PlayerLightShaders.COUNT + 1) == -1);
            check(compiler.take(3) == 0);
            check(driver.entered.await(5, TimeUnit.SECONDS));
            for (int i = 0; i < 100; ++i) check(compiler.take(3) == 0);
            check(compiler.take(8) == 0);
            check(compiler.take(24) == 0);
            driver.release.countDown();
            check(await(compiler, 24) == 1024);
            check(await(compiler, 17) == -1);
            for (int i = 0; i < 100; ++i) check(compiler.take(17) == -1);
            check(await(compiler, 14) == 1014);
        }
        check(driver.closed == 1 && !driver.worker.isAlive());
        check(driver.attempts.equals(Arrays.asList(3, 24, 17, 14)));
        check(driver.loaded.equals(Arrays.asList(1024, 1014)));
    }

    private static void unclaimed() throws InterruptedException {
        Driver driver = new Driver(true);
        driver.release.countDown();
        try (PlayerLightCompiler compiler = new PlayerLightCompiler(driver)) {
            check(compiler.take(6) == 0);
            check(driver.entered.await(5, TimeUnit.SECONDS));
            // The worker waits indefinitely only after it has published the result.
            long limit = System.nanoTime() + TimeUnit.SECONDS.toNanos(5);
            while (driver.worker.getState() != Thread.State.WAITING) {
                check(System.nanoTime() < limit);
                Thread.sleep(1);
            }
            check(await(compiler, 12) == 1012);
        }
        check(driver.attempts.equals(Arrays.asList(6, 12)));
        check(driver.loaded.equals(Arrays.asList(1012)));
        check(driver.closed == 1 && !driver.worker.isAlive());
    }

    private static void retirement() throws InterruptedException {
        Driver driver = new Driver(true);
        PlayerLightCompiler compiler = new PlayerLightCompiler(driver);
        check(compiler.take(9) == 0);
        check(driver.entered.await(5, TimeUnit.SECONDS));
        Thread.currentThread().interrupt();
        driver.release.countDown();
        compiler.close();
        check(Thread.interrupted());
        compiler.close();
        check(compiler.take(9) == -2);
        check(driver.closed == 1 && !driver.worker.isAlive());
        check(driver.loaded.isEmpty());
    }

    public static void main(String[] args) throws InterruptedException {
        Driver refused = new Driver(false);
        try (PlayerLightCompiler compiler = new PlayerLightCompiler(refused)) {
            check(await(compiler, 7) == -2);
        }
        check(refused.closed == 1 && refused.attempts.isEmpty() && refused.loaded.isEmpty());
        for (int id : new int[] {18, 19}) {
            Driver driver = new Driver(true);
            driver.release.countDown();
            try (PlayerLightCompiler compiler = new PlayerLightCompiler(driver)) {
                check(await(compiler, id) == PlayerLightCompiler.UNAVAILABLE);
                check(compiler.take(2) == PlayerLightCompiler.UNAVAILABLE);
            }
            check(driver.closed == 1 && driver.attempts.size() == 1);
            check(driver.loaded.size() == (id == 18 ? 0 : 1));
        }
        changingScene();
        unclaimed();
        retirement();
        System.out.println("PASS light compiler replacement, fallback, transfer and retirement");
    }
}
