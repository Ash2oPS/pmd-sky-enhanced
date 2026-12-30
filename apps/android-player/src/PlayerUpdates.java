package org.skyfoundation.player;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import java.io.File;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONException;

/** One serial worker per process. Downloads survive an Activity change, but
 * only the initiating menu can open a system confirmation while focused. */
final class PlayerUpdates {
    static final int CHECK = 1, DOWNLOAD = 2, PAUSE = 3, INSTALL = 4;
    enum Phase { CHECKING, CURRENT, OFFLINE, AVAILABLE, DOWNLOADING, PAUSED,
        INTERRUPTED, VERIFYING, READY, FAILED }
    private static PlayerUpdates shared;
    private static final ExecutorService worker = Executors.newSingleThreadExecutor();
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Context app;
    private final String current, repository;
    private PlayerActivity owner;
    private PlayerRelease release;
    private volatile boolean paused;
    private int percent, session = -1;
    private Phase phase = Phase.CURRENT;

    @SuppressWarnings("deprecation")
    private PlayerUpdates(Context app) {
        this.app = app;
        String display = ImportActivity.version(app);
        this.current = display.isEmpty() ? "" : display.substring(1);
        String repo = null;
        try {
            android.os.Bundle meta = app.getPackageManager().getApplicationInfo(
                    app.getPackageName(), PackageManager.GET_META_DATA).metaData;
            if (meta != null) repo = meta.getString("sky.releases");
        } catch (PackageManager.NameNotFoundException missing) { /* Test or unsupported build. */ }
        repository = repo != null && repo.matches("[A-Za-z0-9-]+/[A-Za-z0-9_-][A-Za-z0-9_.-]*")
                ? repo : null;
    }

    static PlayerUpdates attach(PlayerActivity activity) {
        if (shared == null || shared.app != activity.getApplicationContext())
            shared = new PlayerUpdates(activity.getApplicationContext());
        shared.owner = activity;
        if (shared.repository != null && shared.phase != Phase.DOWNLOADING
                && shared.phase != Phase.VERIFYING && shared.phase != Phase.CHECKING)
            shared.check();
        return shared;
    }

    void detach(PlayerActivity activity) {
        if (owner == activity) owner = null;
    }

    private void state(Phase value, int done) {
        phase = value;
        percent = done;
        if (owner != null) owner.updateChanged();
    }

    String snapshot() {
        return current + "\n" + (release == null ? "\n\n"
                : release.version + "\n" + release.first + "\n" + release.second);
    }
    int status() { return phase.ordinal() * 101 + percent; }

    void command(int action, int expected) {
        if (expected / 101 != phase.ordinal()) return;
        if (action == CHECK && phase != Phase.CHECKING && phase != Phase.DOWNLOADING
                && phase != Phase.VERIFYING) check();
        else if (action == DOWNLOAD && release != null && (phase == Phase.AVAILABLE
                || phase == Phase.INTERRUPTED || phase == Phase.FAILED || phase == Phase.PAUSED)) {
            paused = false;
            state(Phase.DOWNLOADING, percent);
            PlayerRelease selected = release;
            worker.execute(() -> transfer(selected));
        } else if (action == PAUSE && phase == Phase.DOWNLOADING) paused = true;
        else if (action == INSTALL && phase == Phase.READY && owner != null && owner.updateOpen()) {
            try {
                if (!app.getPackageManager().canRequestPackageInstalls()) {
                    owner.startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                            Uri.parse("package:" + app.getPackageName())));
                    return;
                }
                PlayerActivity source = owner;
                PlayerRelease selected = release;
                state(Phase.VERIFYING, 100);
                worker.execute(() -> prepare(source, selected));
            } catch (RuntimeException denied) { state(Phase.READY, 100); }
        }
    }

    private File cache(PlayerRelease item) {
        return new File(app.getCacheDir(), "sky-" + item.sha256 + ".apk");
    }

    private void check() {
        if (repository == null) { state(Phase.OFFLINE, 0); return; }
        state(Phase.CHECKING, 0);
        worker.execute(() -> {
            try {
                PlayerRelease found = PlayerRelease.latest(repository, current);
                File apk = found == null ? null : cache(found);
                File[] stale = app.getCacheDir().listFiles((folder, name) ->
                        name.matches("sky-[0-9a-f]{64}\\.apk"));
                if (stale != null) {
                    for (File old : stale) if (!old.equals(apk)) old.delete();
                }
                long size = apk == null ? 0 : apk.length();
                Phase next = found == null ? Phase.CURRENT : size == 0 ? Phase.AVAILABLE
                        : size == found.size && UpdateReceiver.verified(app, found, apk)
                            ? Phase.READY : Phase.INTERRUPTED;
                int done = found == null ? 0 : (int)(Math.min(found.size, size) * 100 / found.size);
                main.post(() -> {
                    release = found;
                    state(next, done);
                });
            } catch (JSONException | IOException | RuntimeException unavailable) {
                main.post(() -> state(release == null ? Phase.OFFLINE : Phase.INTERRUPTED, 0));
            }
        });
    }

    private void transfer(PlayerRelease selected) {
        File apk = cache(selected);
        try {
            if (!selected.download(apk, value -> {
                if (paused) return false;
                progress(value);
                return true;
            })) {
                main.post(() -> state(Phase.PAUSED, percent));
                return;
            }
            main.post(() -> state(Phase.VERIFYING, 100));
            if (!UpdateReceiver.verified(app, selected, apk)) {
                apk.delete();
                main.post(() -> state(Phase.FAILED, 0));
                return;
            }
            main.post(() -> state(Phase.READY, 100));
        } catch (IOException | RuntimeException interrupted) {
            main.post(() -> state(paused ? Phase.PAUSED : Phase.INTERRUPTED, percent));
        }
    }

    private long lastReport;

    private void progress(int value) {
        long now = android.os.SystemClock.elapsedRealtime();
        if (now - lastReport < 250) return;
        lastReport = now;
        main.post(() -> {
            if (phase == Phase.DOWNLOADING && percent != value) state(phase, value);
        });
    }

    private void prepare(PlayerActivity source, PlayerRelease selected) {
        try {
            File file = cache(selected);
            if (!UpdateReceiver.verified(app, selected, file)) {
                file.delete();
                main.post(() -> state(Phase.FAILED, 0));
                return;
            }
            int id = UpdateReceiver.stage(app, file);
            main.post(() -> {
                if (owner != source || !source.updateOpen()) {
                    abandon(id);
                    state(Phase.READY, 100);
                    return;
                }
                session = id;
                worker.execute(() -> {
                    try { UpdateReceiver.submit(app, id); }
                    catch (IOException | RuntimeException failure) {
                        main.post(() -> result(id, null));
                    }
                });
            });
        } catch (IOException | RuntimeException failure) {
            main.post(() -> state(Phase.FAILED, 0));
        }
    }

    private void abandon(int id) {
        worker.execute(() -> {
            try { app.getPackageManager().getPackageInstaller().abandonSession(id); }
            catch (RuntimeException finished) { /* Already removed by Android. */ }
        });
    }

    static void result(int id, Intent prompt) {
        PlayerUpdates u = shared;
        if (u == null || id < 0 || u.session != id) return;
        if (prompt != null && u.owner != null && u.owner.updateOpen()) {
            try {
                u.owner.startActivity(prompt);
                return;
            } catch (RuntimeException unavailable) { /* A retry remains possible. */ }
        }
        u.session = -1;
        u.abandon(id);
        u.state(Phase.READY, 100);
    }
}
