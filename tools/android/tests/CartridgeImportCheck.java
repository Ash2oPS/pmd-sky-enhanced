package org.skyfoundation.player;

import java.io.ByteArrayInputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.FileVisitResult;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.file.SimpleFileVisitor;
import java.nio.file.attribute.BasicFileAttributes;
import java.util.Arrays;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;
import org.skyfoundation.player.CartridgeImport.Cancellation;
import org.skyfoundation.player.CartridgeImport.Result;

/** PC-only, no activity or slot. Private input is opt-in. */
public final class CartridgeImportCheck {
    private CartridgeImportCheck() {}

    private static void require(boolean value) {
        if (!value) throw new AssertionError("import invariant failed");
    }

    private static final int SIZE = CartridgeImport.SIZE;
    private static final class Zeros extends InputStream {
        int left, closes;
        Zeros(int size) { left = size; }
        @Override public int read() {
            if (left == 0) return -1;
            left--;
            return 0;
        }
        @Override public int read(byte[] b, int off, int len) {
            require(len > 0 && len <= 65536);
            if (left == 0) return -1;
            int n = Math.min(Math.min(len, 30203), left);
            Arrays.fill(b, off, off+n, (byte) 0);
            left -= n;
            return n;
        }
        @Override public void close() { closes++; }
    }

    private static void noPublication(Path root) {
        require(Files.notExists(root.resolve(".cartridge-pending")));
        require(Files.notExists(root.resolve("cartridge")));
        require(!CartridgeImport.installed(root.toFile()));
    }

    private static void reject(Path root, InputStream input, Result expected) {
        Result actual = CartridgeImport.install(root.toFile(), input, new Cancellation(), null);
        require(actual == expected);
        noPublication(root);
    }

    private static void boundary(Path root) throws IOException {
        Cancellation pre = new Cancellation();
        pre.cancel();
        Zeros unopened = new Zeros(SIZE);
        require(CartridgeImport.install(root.toFile(), unopened, pre, null) == Result.CANCELLED);
        require(unopened.closes == 1 && unopened.left == SIZE);
        noPublication(root);
        for (int n : new int[]{0, 13, SIZE-1, SIZE, SIZE+1}) {
            Zeros input = new Zeros(n);
            reject(root, input, Result.INVALID);
            require(input.closes == 1 && input.left == 0);
        }
        reject(root, new InputStream() {
            @Override public int read() throws IOException { throw new IOException(); }
        }, Result.IO_ERROR);
        reject(root, new InputStream() {
            @Override public int read() { return -1; }
            @Override public int read(byte[] b, int off, int n) { return 0; }
        }, Result.INVALID);
        reject(root, new ByteArrayInputStream(new byte[2]) {
            @Override public void close() throws IOException { throw new IOException(); }
        }, Result.IO_ERROR);
        Cancellation mid = new Cancellation();
        Zeros interrupted = new Zeros(SIZE);
        require(CartridgeImport.install(root.toFile(), interrupted, mid, (bytes, total) -> {
            require(bytes < total && total == SIZE);
            mid.cancel();
        }) == Result.CANCELLED);
        require(interrupted.left > 0);
        noPublication(root);
        Cancellation late = new Cancellation();
        require(CartridgeImport.install(root.toFile(), new Zeros(SIZE), late, null, dir -> {
            require(!CartridgeImport.installed(dir));
            late.cancel();
            return true;
        }) == Result.CANCELLED);
        noPublication(root);
        require(CartridgeImport.install(root.toFile(), new Zeros(SIZE), new Cancellation(), null,
                dir -> { throw new IllegalStateException(); }) == Result.IO_ERROR);
        noPublication(root);
        Path legacy = root.resolve("game.sha256");
        Files.write(legacy, new byte[]{9});
        require(CartridgeImport.install(root.toFile(), new Zeros(0), new Cancellation(), null)
                == Result.OCCUPIED);
        require(Files.readAllBytes(legacy)[0] == 9);
        Files.delete(legacy);
    }

    private static void blockedProvider(Path root) throws Exception {
        CountDownLatch reading = new CountDownLatch(1);
        CountDownLatch closed = new CountDownLatch(1);
        CountDownLatch release = new CountDownLatch(1);
        CountDownLatch returned = new CountDownLatch(1);
        Cancellation token = new Cancellation();
        AtomicReference<Result> result = new AtomicReference<>();
        InputStream input = new InputStream() {
            @Override public int read() {
                reading.countDown();
                try {
                    // This provider deliberately ignores close and interruption.
                    while (true) {
                        try {
                            if (!release.await(5, TimeUnit.SECONDS)) throw new AssertionError("timeout");
                            return -1;
                        } catch (InterruptedException ignored) { /* deliberately ignored */ }
                    }
                } finally { returned.countDown(); }
            }
            @Override public void close() { closed.countDown(); }
        };
        Thread worker = new Thread(() -> result.set(CartridgeImport.install(
                root.toFile(), input, token, null)));
        worker.start();
        require(reading.await(5, TimeUnit.SECONDS));
        require(!CartridgeImport.recover(root.toFile()));
        require(CartridgeImport.install(root.toFile(), new Zeros(0), new Cancellation(), null)
                == Result.BUSY);
        token.cancel();
        try {
            worker.join(2000);
            require(!worker.isAlive() && result.get() == Result.CANCELLED);
            require(closed.await(2, TimeUnit.SECONDS));
            noPublication(root);
            reject(root, new Zeros(0), Result.INVALID);
        } finally { release.countDown(); }
        require(returned.await(2, TimeUnit.SECONDS));
        noPublication(root);
    }

    private static void restart(Path root) throws IOException {
        Path stage = root.resolve(".cartridge-pending");
        for (int files=0; files<=2; files++) {
            Files.createDirectory(stage);
            if (files>0) Files.write(stage.resolve("game.nds"), new byte[]{1});
            if (files>1) Files.write(stage.resolve("game.sha256"), new byte[]{2});
            require(CartridgeImport.recover(root.toFile()));
            noPublication(root);
        }
        Files.createDirectory(stage);
        Path unexpected = Files.write(stage.resolve("foreign"), new byte[]{3});
        require(!CartridgeImport.recover(root.toFile()) && Files.exists(unexpected));
        Files.delete(unexpected);
        require(CartridgeImport.recover(root.toFile()));
    }

    private static void blockedClose(Path root) throws Exception {
        CountDownLatch closing = new CountDownLatch(1);
        CountDownLatch release = new CountDownLatch(1);
        Cancellation token = new Cancellation();
        AtomicReference<Result> result = new AtomicReference<>();
        InputStream input = new ByteArrayInputStream(new byte[0]) {
            @Override public void close() throws IOException {
                closing.countDown();
                try {
                    if (!release.await(5, TimeUnit.SECONDS)) throw new IOException();
                } catch (InterruptedException stopped) { throw new IOException(stopped); }
            }
        };
        Thread worker = new Thread(() -> result.set(CartridgeImport.install(
                root.toFile(), input, token, null)));
        worker.start();
        try {
            require(closing.await(2, TimeUnit.SECONDS));
            token.cancel();
            worker.join(2000);
            require(!worker.isAlive() && result.get() == Result.CANCELLED);
            noPublication(root);
        } finally { release.countDown(); }
    }

    private static void privateCheck(Path root, Path image) throws IOException {
        Path source = Paths.get("private/game.nds").toAbsolutePath().normalize();
        require(image.toAbsolutePath().normalize().equals(source) && !Files.isSymbolicLink(source));
        require(CartridgeImport.valid(source.getParent().toFile()));
        int[] previous = new int[1];
        Cancellation token = new Cancellation();
        Result actual = CartridgeImport.install(root.toFile(), Files.newInputStream(source), token,
                (bytes, total) -> {
                    require(bytes > previous[0] && bytes <= total && total == SIZE);
                    previous[0] = bytes;
                });
        require(actual == Result.IMPORTED && previous[0] == SIZE);
        token.cancel();
        require(!token.cancelled());
        File directory = root.toFile();
        require(CartridgeImport.valid(directory));
        require(CartridgeImport.install(directory, new Zeros(0), new Cancellation(), null)
                == Result.OCCUPIED);
        require(CartridgeImport.valid(directory));
        // A partial legacy pair blocks fallback, even when the child is valid.
        Path bad = Files.write(root.resolve("game.nds"), new byte[]{4});
        require(!CartridgeImport.installed(directory) && !CartridgeImport.valid(directory));
        Files.delete(bad);
        Path tag = root.resolve("cartridge/game.sha256");
        byte[] wrong = Files.readAllBytes(tag);
        wrong[0] = (byte) (wrong[0] == '1' ? '2' : '1');
        Files.write(tag, wrong);
        require(CartridgeImport.installed(directory) && !CartridgeImport.valid(directory));
        require(CartridgeImport.install(directory, new Zeros(0), new Cancellation(), null)
                == Result.OCCUPIED);
        require(Arrays.equals(wrong, Files.readAllBytes(tag)));
    }

    public static void main(String[] args) throws Exception {
        require(args.length <= 1);
        Path root = Files.createTempDirectory(Paths.get("target").toAbsolutePath(), "import-é-");
        try {
            Path sentinel = Files.write(root.resolve("untouched"), new byte[]{7});
            boundary(root);
            blockedProvider(root);
            blockedClose(root);
            restart(root);
            if (args.length == 1) privateCheck(root, Paths.get(args[0]));
            require(Files.readAllBytes(sentinel)[0] == 7);
            require(Files.notExists(root.resolve("profiles")) && Files.notExists(root.resolve("saves")));
        } finally {
            // Only our freshly allocated temporary directory. Never follow links.
            Files.walkFileTree(root, new SimpleFileVisitor<Path>() {
                @Override public FileVisitResult visitFile(Path file, BasicFileAttributes attrs)
                        throws IOException {
                    Files.delete(file);
                    return FileVisitResult.CONTINUE;
                }
                @Override public FileVisitResult postVisitDirectory(Path directory, IOException e)
                        throws IOException {
                    if (e != null) throw e;
                    Files.delete(directory);
                    return FileVisitResult.CONTINUE;
                }
            });
        }
        System.out.println("import_checks=ok private_eu=" + (args.length == 1) + " slots=0");
    }
}
