package org.skyfoundation.player;

import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.channels.FileLock;
import java.nio.channels.OverlappingFileLockException;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.StandardOpenOption;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Future;
import java.util.concurrent.FutureTask;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.concurrent.atomic.AtomicBoolean;

/** Worker-side admission of a single, explicitly selected uncompressed image. */
final class CartridgeImport {
    private CartridgeImport() {}
    static final int SIZE = 128 * 1024 * 1024;
    private static final String PENDING = ".cartridge-pending";
    private static final String ACTIVE = "cartridge";
    private static final String IMAGE = "game.nds";
    private static final String TAG = "game.sha256";
    private static final LinkOption NO_LINK = LinkOption.NOFOLLOW_LINKS;
    private static final AtomicBoolean BUSY = new AtomicBoolean();

    enum Result { IMPORTED, CANCELLED, OCCUPIED, INVALID, IO_ERROR, BUSY }
    interface Progress { void update(int bytes, int total); }
    interface Validator { boolean accepts(File root); }

    // The UI can cancel without waiting on the provider or the filesystem.
    static final class Cancellation {
        private volatile boolean stopped;
        private boolean used, sealed;

        synchronized void cancel() {
            if (!sealed) stopped = true;
        }

        boolean cancelled() { return stopped; }
        private synchronized boolean begin() {
            if (used || stopped) return false;
            used = true;
            return true;
        }
        private synchronized boolean seal() {
            if (stopped) return false;
            sealed = true;
            return true;
        }
    }

    // A provider can ignore both interruption and close. Limit the number of
    // stranded readers. A pending read owns only the input and its small byte
    // array, never the staging files, lock, validator or commit capability.
    private static final class Source implements AutoCloseable {
        private static final ThreadPoolExecutor READERS = new ThreadPoolExecutor(
                2, 2, 15, TimeUnit.SECONDS, new ArrayBlockingQueue<>(1), task -> {
                    Thread worker = new Thread(task, "SkyImportRead");
                    worker.setDaemon(true);
                    return worker;
                });
        static { READERS.allowCoreThreadTimeOut(true); }
        private final InputStream input;
        private final Cancellation token;
        private boolean closed;
        Source(InputStream input, Cancellation token) {
            this.input = input;
            this.token = token;
        }

        int read(byte[] chunk, int wanted) throws IOException {
            Callable<Integer> operation = wanted == 0 ? input::read
                    : () -> input.read(chunk, 0, wanted);
            Future<Integer> read = READERS.submit(operation);
            try { return await(read); }
            finally { read.cancel(true); }
        }

        private int await(Future<Integer> work) throws IOException {
            try {
                while (true) {
                    try { return work.get(50, TimeUnit.MILLISECONDS); }
                    catch (TimeoutException pending) { /* Recheck cancellation. */ }
                    if (token.cancelled()) return -1;
                }
            } catch (ExecutionException failed) {
                throw new IOException();
            } catch (InterruptedException stopped) {
                Thread.currentThread().interrupt();
                throw new IOException();
            }
        }

        // Never queue a close behind a blocked provider read. A cancelled
        // operation abandons the wait, while the provider still gets close().
        @Override public void close() throws IOException { finish(); }
        private void finish() throws IOException {
            if (closed) return;
            closed = true;
            FutureTask<Integer> task = new FutureTask<>(() -> { input.close(); return 0; });
            Thread closer = new Thread(task, "SkyImportClose");
            closer.setDaemon(true);
            closer.start();
            await(task);
        }
    }

    private static native int validateNative(String root, boolean staged);

    private static boolean verify(File root, boolean staged) {
        System.loadLibrary("sky_player");
        return validateNative(root.getAbsolutePath(), staged) == 0;
    }

    /** Cheap structural check only. Both valid() and engine startup verify the contents. */
    static boolean installed(File filesDir) {
        try {
            Path root = filesDir.toPath();
            if (!Files.isDirectory(root, NO_LINK)) return false;
            Path dir = legacyAbsent(root) ? root.resolve(ACTIVE) : root;
            Path image = dir.resolve(IMAGE), tag = dir.resolve(TAG);
            if (!Files.isDirectory(dir, NO_LINK) || !Files.isRegularFile(image, NO_LINK)
                    || !Files.isRegularFile(tag, NO_LINK)) return false;
            long length = Files.size(tag);
            return length >= 64 && length <= 66 && Files.size(image) == SIZE;
        } catch (IOException | RuntimeException ignored) {
            return false;
        }
    }

    static boolean valid(File filesDir) {
        try { return installed(filesDir) && verify(filesDir, false); }
        catch (RuntimeException | LinkageError ignored) { return false; }
    }

    private static boolean legacyAbsent(Path root) {
        return Files.notExists(root.resolve(IMAGE), NO_LINK)
                && Files.notExists(root.resolve(TAG), NO_LINK);
    }

    private static boolean vacant(Path root) {
        return legacyAbsent(root) && Files.notExists(root.resolve(ACTIVE), NO_LINK);
    }

    static boolean canInstall(File filesDir) {
        return vacant(filesDir.toPath());
    }

    // Never descend into unknown directories or follow a link, including
    // during restart recovery. Only these two unpublished files are ours.
    private static void discard(Path stage) throws IOException {
        if (Files.notExists(stage, NO_LINK)) return;
        if (!Files.isDirectory(stage, NO_LINK)) throw new IOException();
        try (DirectoryStream<Path> entries = Files.newDirectoryStream(stage)) {
            for (Path entry : entries) {
                String name = entry.getFileName().toString();
                if (!(IMAGE.equals(name) || TAG.equals(name))
                        || !Files.isRegularFile(entry, NO_LINK)) throw new IOException();
            }
        }
        Files.deleteIfExists(stage.resolve(IMAGE));
        Files.deleteIfExists(stage.resolve(TAG));
        Files.delete(stage);
    }

    private static FileChannel lockFile(Path root) throws IOException {
        if (!Files.isDirectory(root, NO_LINK)) throw new IOException();
        return FileChannel.open(root.resolve(".cartridge.lock"), StandardOpenOption.CREATE,
                StandardOpenOption.WRITE, NO_LINK);
    }

    static boolean recover(File filesDir) {
        if (!BUSY.compareAndSet(false, true)) return false;
        try {
            Path root = filesDir.toPath(), stage = root.resolve(PENDING);
            if (Files.notExists(stage, NO_LINK)) return true;
            try (FileChannel mutex = lockFile(root); FileLock guard = mutex.tryLock()) {
                if (guard == null) return false;
                discard(stage);
                return true;
            }
        } catch (IOException | RuntimeException ignored) {
            return false;
        } finally { BUSY.set(false); }
    }

    /** Takes ownership of input even on rejection. No URI or file name is retained. */
    static Result install(File filesDir, InputStream input, Cancellation token, Progress progress) {
        return install(filesDir, input, token, progress, root -> verify(root, true));
    }

    static Result install(File filesDir, InputStream input, Cancellation token, Progress progress,
            Validator validator) {
        if (input == null) return Result.IO_ERROR;
        boolean owns = false, published = false;
        try (Source source = new Source(input, token)) {
            if (!token.begin()) return Result.CANCELLED;
            owns = BUSY.compareAndSet(false, true);
            if (!owns) return Result.BUSY;
            Path root = filesDir.toPath(), stage = root.resolve(PENDING);
            try (FileChannel mutex = lockFile(root); FileLock guard = mutex.tryLock()) {
                if (guard == null) return Result.BUSY;
                discard(stage);
                if (!vacant(root)) return Result.OCCUPIED;
                Files.createDirectory(stage);
                try {
                    boolean exact = copy(source, stage, token, progress);
                    source.finish();
                    if (token.cancelled()) return Result.CANCELLED;
                    if (!exact) return Result.INVALID;
                    boolean valid = validator.accepts(filesDir);
                    if (token.cancelled()) return Result.CANCELLED;
                    if (!valid) return Result.INVALID;
                    if (!vacant(root)) return Result.OCCUPIED;
                    // Single irreversible boundary. All imports/recovery
                    // share this lock. Never fall back to two file moves.
                    if (!token.seal()) return Result.CANCELLED;
                    Files.move(stage, root.resolve(ACTIVE), StandardCopyOption.ATOMIC_MOVE);
                    published = true;
                    return Result.IMPORTED;
                } finally {
                    if (!published) discard(stage);
                }
            }
        } catch (OverlappingFileLockException ignored) {
            return Result.BUSY;
        } catch (IOException | RuntimeException | NoSuchAlgorithmException | LinkageError ignored) {
            if (published) return Result.IMPORTED;
            return token != null && token.cancelled() ? Result.CANCELLED : Result.IO_ERROR;
        } finally {
            if (owns) BUSY.set(false);
        }
    }

    private static void write(FileChannel out, ByteBuffer bytes) throws IOException {
        while (bytes.hasRemaining()) if (out.write(bytes) <= 0) throw new IOException();
    }

    private static boolean copy(Source input, Path stage, Cancellation token, Progress progress)
            throws IOException, NoSuchAlgorithmException {
        MessageDigest sha = MessageDigest.getInstance("SHA-256");
        byte[] chunk = new byte[65536];
        ByteBuffer data = ByteBuffer.wrap(chunk);
        int total = 0, next = 1024 * 1024;
        try (FileChannel output = FileChannel.open(stage.resolve(IMAGE),
                StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE)) {
            while (total < SIZE) {
                if (token.cancelled()) return false;
                int wanted = Math.min(chunk.length, SIZE - total);
                int count = input.read(chunk, wanted);
                if (count <= 0 || count > wanted || token.cancelled()) return false;
                sha.update(chunk, 0, count);
                data.clear();
                data.limit(count);
                write(output, data);
                total += count;
                if (total >= next) {
                    next += 1024 * 1024;
                    if (progress != null) progress.update(total, SIZE);
                }
            }
            if (token.cancelled() || input.read(chunk, 0) != -1 || token.cancelled()) return false;
            output.force(true);
        }
        if (token.cancelled()) return false;
        ByteBuffer hex = ByteBuffer.allocate(64);
        String digits = "0123456789abcdef";
        for (byte value : sha.digest()) {
            hex.put((byte) digits.charAt((value & 255) >>> 4));
            hex.put((byte) digits.charAt(value & 15));
        }
        hex.flip();
        try (FileChannel tag = FileChannel.open(stage.resolve(TAG),
                StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE)) {
            write(tag, hex);
            tag.force(true);
        }
        return true;
    }
}
