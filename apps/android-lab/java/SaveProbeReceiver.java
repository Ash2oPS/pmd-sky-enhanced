package org.skyfoundation.probe;

import android.content.BroadcastReceiver;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import java.io.File;
import java.io.IOException;
import java.util.concurrent.atomic.AtomicBoolean;

// Explicit diagnostic broadcast only. The manifest checks the caller's DUMP
// permission. No path, profile, data or result token comes from the sender.
public final class SaveProbeReceiver extends BroadcastReceiver {
    private static final int SUCCESS = 2101;
    private static final int INVALID = 2102;
    private static final int BUSY = 2103;
    private static final int TIMEOUT = 2104;
    private static final int FAILED = 2105;
    private static final long LIMIT_MS = 5000;
    private static final AtomicBoolean ACTIVE = new AtomicBoolean();

    private static native int probe(String privateRoot, long[] outputUs);

    @Override public void onReceive(Context context, Intent intent) {
        if (!isOrderedBroadcast()) return;
        if (intent == null || !new ComponentName(context, SaveProbeReceiver.class)
                .equals(intent.getComponent())) {
            setResult(INVALID, null, null);
            return;
        }
        if (!ACTIVE.compareAndSet(false, true)) {
            setResult(BUSY, null, null);
            return;
        }
        PendingResult result = goAsync();
        if (result == null) {
            ACTIVE.set(false);
            return;
        }
        new Job(context.getApplicationContext(), result).start();
    }

    private static final class Job implements Runnable {
        private final long startNs = SystemClock.elapsedRealtimeNanos();
        private final Context app;
        private final PendingResult result;
        private final Handler main = new Handler(Looper.getMainLooper());
        private final AtomicBoolean finished = new AtomicBoolean();
        private final Runnable timeout = () -> complete(TIMEOUT, null);

        Job(Context app, PendingResult result) {
            this.app = app;
            this.result = result;
        }

        void start() {
            try {
                if (main.postDelayed(timeout, LIMIT_MS)) {
                    new Thread(this, "SkySaveProbe").start();
                    return;
                }
            } catch (RuntimeException | OutOfMemoryError unavailable) {
                // Refuse the request without exposing exception messages.
            }
            ACTIVE.set(false);
            complete(FAILED, null);
        }

        // PendingResult is not thread-safe. Exactly one winner touches it.
        // Expiry does not release ACTIVE while an I/O call is still running.
        private void complete(int code, String details) {
            if (!finished.compareAndSet(false, true)) return;
            main.removeCallbacks(timeout);
            try {
                if (elapsedUs() >= LIMIT_MS * 1000) result.setResult(TIMEOUT, null, null);
                else result.setResult(code, details, null);
            } finally {
                result.finish();
            }
        }

        private long elapsedUs() {
            return (SystemClock.elapsedRealtimeNanos() - startNs) / 1000;
        }

        private void exercise() throws IOException {
            if (app == null || app.isDeviceProtectedStorage() ||
                    Looper.myLooper() == Looper.getMainLooper()) return;
            File base = app.getDataDir().getCanonicalFile();
            File root = app.getNoBackupFilesDir().getCanonicalFile();
            if (!root.isDirectory() || !root.equals(new File(base, "no_backup"))) return;
            System.loadLibrary("android_lab");
            // Reserve three seconds for native work and one for cleanup.
            if (finished.get() || elapsedUs() >= 1000000) {
                complete(TIMEOUT, null);
                return;
            }
            long[] us = new long[3];
            int code = probe(root.getPath(), us);
            long total = elapsedUs();
            if (code < 0 && code >= -99) {
                complete(2200 - code, null);
                return;
            }
            if (code != 1 || us[0] <= 0 || us[1] <= 0 || us[2] <= 0 ||
                    total < us[0] + us[1] + us[2]) return;
            complete(SUCCESS, "sky_saves_v1 initial_us=" + us[0] + " update_us=" + us[1]
                    + " restore_us=" + us[2] + " total_us=" + total);
        }

        @Override public void run() {
            try {
                exercise();
            } catch (IOException | RuntimeException | LinkageError | OutOfMemoryError unavailable) {
                // Sanitized failure, including any pending JNI exception.
            } finally {
                try {
                    complete(FAILED, null);
                } finally {
                    ACTIVE.set(false);
                }
            }
        }
    }
}
