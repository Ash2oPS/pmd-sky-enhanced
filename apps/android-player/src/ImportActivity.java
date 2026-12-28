package org.skyfoundation.player;

import android.app.Activity;
import android.content.ClipData;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.res.AssetFileDescriptor;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.os.Handler;
import android.os.Looper;
import android.view.KeyEvent;
import android.window.OnBackInvokedDispatcher;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.lang.ref.WeakReference;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;

/** Only the document picker can supply a cartridge. Never accept incoming data URIs. */
public final class ImportActivity extends Activity {
    static final int PICK = 48;
    static final int CHECKING = -1, READY = 0, BUSY = 1, INVALID = 2, IO_ERROR = 3, OCCUPIED = 4;
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static final ThreadPoolExecutor JOBS = new ThreadPoolExecutor(
            1, 1, 15, TimeUnit.SECONDS, new ArrayBlockingQueue<>(1), r -> {
                Thread worker = new Thread(r, "SkyImport");
                worker.setDaemon(true);
                return worker;
            });
    static { JOBS.allowCoreThreadTimeOut(true); }

    int state = CHECKING, percent;
    private int restored = READY;
    boolean picking, resumed;
    private boolean leaving, verified;
    private ImportView screen;
    private Job pending;

    @SuppressWarnings("deprecation") // Legacy overload supports API 26.
    static String version(Context context) {
        try {
            String name = context.getPackageManager().getPackageInfo(context.getPackageName(), 0).versionName;
            return name == null ? "" : "v" + name;
        } catch (PackageManager.NameNotFoundException missing) { return ""; }
    }

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        screen = new ImportView(this);
        setContentView(screen);
        PlayerActivity.fullscreen(getWindow(), false);
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::back);
        }
        picking = saved != null && saved.getBoolean("picking");
        if (saved != null) {
            int previous = saved.getInt("error", READY);
            if (previous == INVALID || previous == IO_ERROR) restored = previous;
        }
        if (picking) show(READY);
        else start(null);
    }

    @Override protected void onSaveInstanceState(Bundle out) {
        out.putBoolean("picking", picking);
        out.putInt("error", state == CHECKING ? restored : state);
        super.onSaveInstanceState(out);
    }

    @Override public void onResume() {
        super.onResume();
        resumed = true;
        launchIfReady();
    }

    @Override public void onPause() {
        resumed = false;
        super.onPause();
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused && !isFinishing()) PlayerActivity.fullscreen(getWindow(), false);
    }

    @Override public void onDestroy() {
        screen.animate().cancel();
        if (pending != null) {
            JOBS.remove(pending);
            pending.cancel();
            pending = null;
        }
        super.onDestroy();
    }

    void choose() {
        if (leaving || !resumed || pending != null || picking || verified) return;
        if (state == OCCUPIED) {
            start(null);
            return;
        }
        Intent picker = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType("*/*")
                .putExtra(Intent.EXTRA_LOCAL_ONLY, true)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        picking = true;
        try { startActivityForResult(picker, PICK); }
        catch (RuntimeException unavailable) {
            picking = false;
            show(IO_ERROR);
        }
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request != PICK || !picking || leaving || isFinishing()) return;
        picking = false;
        if (result != RESULT_OK) {
            show(READY);
            return;
        }
        Uri uri = data == null ? null : data.getData();
        ClipData clip = data == null ? null : data.getClipData();
        if (clip != null) {
            Uri single = clip.getItemCount() == 1 ? clip.getItemAt(0).getUri() : null;
            if (single == null || (uri != null && !single.equals(uri))) {
                show(INVALID);
                return;
            }
            uri = single;
        }
        if (uri == null || !ContentResolver.SCHEME_CONTENT.equals(uri.getScheme())) {
            show(INVALID);
            return;
        }
        start(uri);
    }

    private void start(Uri uri) {
        percent = 0;
        show(uri == null ? CHECKING : BUSY);
        pending = new Job(this, uri);
        try { JOBS.execute(pending); }
        catch (RejectedExecutionException busy) {
            pending = null;
            show(IO_ERROR);
        }
    }

    private void show(int next) {
        boolean entering = state == CHECKING && next != CHECKING;
        state = next;
        screen.setContentDescription(next == BUSY ? "Annuler la copie"
                : next >= INVALID ? "Réessayer" : "Choisir un fichier de jeu");
        screen.invalidate();
        if (entering) {
            screen.setAlpha(0f);
            screen.animate().alpha(1f).setDuration(125).start();
        }
    }

    private void done(Job job, CartridgeImport.Result result) {
        if (job != pending || isFinishing() || leaving) return;
        pending = null;
        switch (result) {
            case IMPORTED:
                verified = true;
                launchIfReady();
                break;
            case CANCELLED:
                show(job.uri == null ? restored : READY);
                restored = READY;
                break;
            case INVALID: show(INVALID); break;
            case OCCUPIED: show(OCCUPIED); break;
            default: show(IO_ERROR);
        }
    }

    private void launchIfReady() {
        if (!verified || !resumed || leaving || isFinishing()) return;
        leaving = true;
        if (state == CHECKING) launch();
        else screen.animate().alpha(0f).setDuration(125).withEndAction(this::launch).start();
    }

    private void launch() {
        if (isDestroyed() || isFinishing()) return;
        if (!resumed) {
            leaving = false;
            return;
        }
        Intent player = new Intent(this, PlayerActivity.class);
        String profile = getIntent().getStringExtra("audio_profile");
        if ("original".equals(profile) || "enhanced".equals(profile) || "enhanced+".equals(profile)) {
            player.putExtra("audio_profile", profile);
        }
        startActivity(player);
        finish();
    }

    void back() {
        if (leaving || isFinishing()) return;
        if (pending != null && state == BUSY) {
            pending.cancel();
            return;
        }
        leaving = true;
        screen.animate().alpha(0f).setDuration(125).withEndAction(this::finish).start();
    }

    @SuppressWarnings("deprecation")
    @Override public void onBackPressed() { back(); }

    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        int code = event.getKeyCode();
        boolean confirm = code == KeyEvent.KEYCODE_BUTTON_A || code == KeyEvent.KEYCODE_DPAD_CENTER
                || code == KeyEvent.KEYCODE_ENTER;
        boolean cancel = code == KeyEvent.KEYCODE_BUTTON_B || code == KeyEvent.KEYCODE_ESCAPE;
        if (!confirm && !cancel) return super.dispatchKeyEvent(event);
        if (event.getAction() == KeyEvent.ACTION_DOWN && event.getRepeatCount() == 0
                && !event.isCanceled() && resumed) {
            if (confirm) choose();
            else back();
        }
        return true;
    }

    // The provider, disk and native validation never run on the UI thread.
    // No activity, document name or persisted URI grant outlives this request.
    private static final class Job implements Runnable {
        private final WeakReference<ImportActivity> owner;
        private final Context app;
        private final Uri uri;
        private final CancellationSignal opening = new CancellationSignal();
        private final CartridgeImport.Cancellation token = new CartridgeImport.Cancellation();

        Job(ImportActivity host, Uri choice) {
            owner = new WeakReference<>(host);
            app = host.getApplicationContext();
            uri = choice;
        }

        void cancel() {
            if (token.cancelled()) return;
            token.cancel();
            // The provider's cancellation callback can cross a process boundary.
            Thread thread = new Thread(opening::cancel, "SkyCancelOpen");
            thread.setDaemon(true);
            thread.start();
        }

        private void progress(int copied, int size) {
            final int value = (int) (copied * 100L / size);
            MAIN.post(() -> {
                ImportActivity a = owner.get();
                if (a == null || a.pending != this || token.cancelled()) return;
                a.percent = value;
                a.screen.invalidate();
            });
        }

        private CartridgeImport.Result work() throws IOException {
            File root = app.getFilesDir();
            if (token.cancelled()) return CartridgeImport.Result.CANCELLED;
            if (uri == null) {
                if (!CartridgeImport.recover(root)) return CartridgeImport.Result.IO_ERROR;
                if (CartridgeImport.canInstall(root)) return CartridgeImport.Result.CANCELLED;
                return CartridgeImport.valid(root)
                        ? CartridgeImport.Result.IMPORTED : CartridgeImport.Result.OCCUPIED;
            }
            AssetFileDescriptor descriptor =
                    app.getContentResolver().openAssetFileDescriptor(uri, "r", opening);
            if (descriptor == null) return CartridgeImport.Result.IO_ERROR;
            InputStream source;
            try { source = descriptor.createInputStream(); }
            catch (RuntimeException | IOException error) {
                descriptor.close();
                throw error;
            }
            // The stream owns its descriptor. The service closes it even on refusal.
            return CartridgeImport.install(root, source, token, this::progress);
        }

        @Override public void run() {
            CartridgeImport.Result result;
            try { result = work(); }
            catch (IOException | RuntimeException | LinkageError failure) {
                result = token.cancelled() ? CartridgeImport.Result.CANCELLED
                        : CartridgeImport.Result.IO_ERROR;
            }
            final CartridgeImport.Result outcome = result;
            MAIN.post(() -> {
                ImportActivity a = owner.get();
                if (a != null) a.done(this, outcome);
            });
        }
    }
}
